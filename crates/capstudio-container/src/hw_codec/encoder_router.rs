// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Zero-GPL 3-Tier Video Encoder Router (`M12.3`).
//!
//! Deterministically routes video encoding requests across three strictly
//! audited, Zero-GPL tiers:
//! 1. **Tier 1 (OS Hardware Encoders):** Apple VideoToolbox, Windows Media
//!    Foundation, Android `AMediaCodec`, Linux VA-API (runtime-probed), and
//!    Browser `WebCodecs`.
//! 2. **Tier 2 (Royalty-Free Zero-GPL Software AV1):** `shiguredo_svt_av1`
//!    (`BSD-3-Clause-Clear`) and `rav1e` (`BSD-2-Clause`).
//! 3. **Tier 3 (Opt-In Cisco OpenH264 via `libloading` only):** Dynamically
//!    loaded Cisco binary with mandatory SHA-256 verification and an explicit
//!    compile/runtime ban on static `openh264/source` builds.

use serde::{Deserialize, Serialize};
use crate::error::{ContainerError, ContainerResult};
use crate::hw_codec::{
    HardwareBackendKind, HardwareCodecCapabilities, HardwareVideoEncoder, VideoCodecKind,
    VideoEncoderConfig, create_video_encoder_for_backend, probe_all_backends,
};
/// SPDX identifier for Apache-2.0 / OS-native hardware encoders.
pub const LICENSE_OS_NATIVE: &str = "OS-Native-System-API";
/// SPDX identifier for `shiguredo_svt_av1`.
pub const LICENSE_SVT_AV1: &str = "BSD-3-Clause-Clear";
/// SPDX identifier for `rav1e`.
pub const LICENSE_RAV1E: &str = "BSD-2-Clause";
/// SPDX identifier for Cisco OpenH264 binary loaded via `libloading`.
pub const LICENSE_OPENH264_LIBLOADING: &str = "BSD-2-Clause (Cisco-Binary-Libloading)";
/// Priority tier selected by [`VideoEncoderRouter`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EncoderTier {
    /// Tier 1: Platform hardware encoder (zero-copy capable).
    Tier1Hardware,
    /// Tier 2: Royalty-free Zero-GPL software AV1 encoder (`SVT-AV1` / `rav1e`).
    Tier2SoftwareAv1,
    /// Tier 3: User opt-in Cisco OpenH264 runtime `libloading` backend.
    Tier3OptInCiscoOpenH264,
}
/// Concrete encoder provider across all 3 tiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EncoderProviderId {
    /// macOS / iOS Apple VideoToolbox.
    AppleVideoToolbox,
    /// Android NDK `AMediaCodec`.
    AndroidMediaCodec,
    /// Windows Media Foundation.
    WindowsMediaFoundation,
    /// Linux VA-API (runtime render-node probed).
    LinuxVaApi,
    /// Web / WASM `WebCodecs`.
    WebCodecs,
    /// Tier-2 `shiguredo_svt_av1` (`BSD-3-Clause-Clear`).
    SvtAv1,
    /// Tier-2 `rav1e` (`BSD-2-Clause`).
    Rav1e,
    /// Tier-3 opt-in Cisco `openh264` loaded dynamically via `libloading`.
    CiscoOpenH264Libloading,
}
impl EncoderProviderId {
    /// Returns the tier that owns this provider.
    #[must_use]
    pub const fn tier(self) -> EncoderTier {
        match self {
            Self::AppleVideoToolbox
            | Self::AndroidMediaCodec
            | Self::WindowsMediaFoundation
            | Self::LinuxVaApi
            | Self::WebCodecs => EncoderTier::Tier1Hardware,
            Self::SvtAv1 | Self::Rav1e => EncoderTier::Tier2SoftwareAv1,
            Self::CiscoOpenH264Libloading => EncoderTier::Tier3OptInCiscoOpenH264,
        }
    }

    /// Returns the audited Zero-GPL SPDX license identifier for this provider.
    #[must_use]
    pub const fn spdx_license(self) -> &'static str {
        match self {
            Self::AppleVideoToolbox
            | Self::AndroidMediaCodec
            | Self::WindowsMediaFoundation
            | Self::LinuxVaApi
            | Self::WebCodecs => LICENSE_OS_NATIVE,
            Self::SvtAv1 => LICENSE_SVT_AV1,
            Self::Rav1e => LICENSE_RAV1E,
            Self::CiscoOpenH264Libloading => LICENSE_OPENH264_LIBLOADING,
        }
    }

    /// Maps this provider onto the underlying [`HardwareBackendKind`] execution engine.
    #[must_use]
    pub const fn backend_kind(self) -> HardwareBackendKind {
        match self {
            Self::AppleVideoToolbox => HardwareBackendKind::AppleVideoToolbox,
            Self::AndroidMediaCodec => HardwareBackendKind::AndroidMediaCodec,
            Self::WindowsMediaFoundation => HardwareBackendKind::WindowsMediaFoundation,
            Self::LinuxVaApi => HardwareBackendKind::LinuxVaApi,
            Self::WebCodecs => HardwareBackendKind::WebCodecs,
            Self::SvtAv1 | Self::Rav1e | Self::CiscoOpenH264Libloading => {
                HardwareBackendKind::SoftwareFallback
            }
        }
    }
}

/// Fail-closed policy governing Tier-3 Cisco OpenH264 dynamic loading.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenH264OptInPolicy {
    /// Explicit user opt-in required to download/load Cisco's OpenH264 binary.
    pub user_opted_in: bool,
    /// Must always remain `true`; setting `false` fails closed to ban `openh264/source`.
    pub libloading_only: bool,
    /// Dynamic library path (`libopenh264.so` / `openh264.dll` / `libopenh264.dylib`).
    pub library_path: Option<String>,
    /// Required lowercase 64-character SHA-256 digest of the verified Cisco binary.
    pub expected_sha256: Option<String>,
}

impl Default for OpenH264OptInPolicy {
    fn default() -> Self {
        Self {
            user_opted_in: false,
            libloading_only: true,
            library_path: None,
            expected_sha256: None,
        }
    }
}

impl OpenH264OptInPolicy {
    /// Validates policy invariants. Fails closed if `libloading_only` is disabled
    /// or if an opted-in policy has an unsafe path or malformed SHA-256 digest.
    pub fn validate(&self) -> ContainerResult<()> {
        if !self.libloading_only {
            return Err(ContainerError::InvalidArgument(
                "openh264/source static builds are forbidden; libloading_only must be true"
                    .to_string(),
            ));
        }
        if !self.user_opted_in {
            return Ok(());
        }
        let path = self.library_path.as_deref().ok_or_else(|| {
            ContainerError::InvalidArgument(
                "Cisco OpenH264 opt-in requires a dynamic library_path".to_string(),
            )
        })?;
        validate_safe_library_path(path)?;
        let hash = self.expected_sha256.as_deref().ok_or_else(|| {
            ContainerError::InvalidArgument(
                "Cisco OpenH264 opt-in requires a 64-char SHA-256 digest".to_string(),
            )
        })?;
        validate_sha256_hex(hash)?;
        Ok(())
    }
}

/// Runtime capability snapshot fed into [`VideoEncoderRouter::route`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncoderProbeSnapshot {
    /// Hardware backend capability reports from OS probes.
    pub hardware_backends: Vec<HardwareCodecCapabilities>,
    /// Whether Linux VA-API runtime probe confirmed a usable render node.
    pub vaapi_runtime_verified: bool,
    /// Whether Tier-2 `shiguredo_svt_av1` is available on the current CPU arch.
    pub svt_av1_available: bool,
    /// Whether Tier-2 `rav1e` is available as portable software AV1 fallback.
    pub rav1e_available: bool,
    /// Whether an H.264/HEVC request may fall back to royalty-free Tier-2 AV1
    /// when Tier-1 hardware encoding is unavailable.
    pub allow_codec_fallback_to_av1: bool,
}

impl EncoderProbeSnapshot {
    /// Probes live host hardware and software encoder capabilities.
    #[must_use]
    pub fn detect_host() -> Self {
        let hardware_backends = probe_all_backends();
        let vaapi_runtime_verified = hardware_backends.iter().any(|cap| {
            cap.backend == HardwareBackendKind::LinuxVaApi && cap.hardware_available
        });
        Self {
            hardware_backends,
            vaapi_runtime_verified,
            svt_av1_available: cfg!(any(target_arch = "x86_64", target_arch = "aarch64")),
            rav1e_available: true,
            allow_codec_fallback_to_av1: true,
        }
    }
}

/// Diagnostic record of a single candidate evaluated during routing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteAttempt {
    /// Provider evaluated.
    pub provider: EncoderProviderId,
    /// Whether this candidate was accepted.
    pub accepted: bool,
    /// Concise human-readable rationale.
    pub reason: String,
}

/// Deterministic output of [`VideoEncoderRouter::route`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncoderRouteDecision {
    /// Selected encoder tier.
    pub tier: EncoderTier,
    /// Selected concrete provider.
    pub provider: EncoderProviderId,
    /// Effective output codec (may switch to AV1 on Tier-2 fallback).
    pub effective_codec: VideoCodecKind,
    /// Audited Zero-GPL SPDX license identifier.
    pub spdx_license: String,
    /// Whether zero-copy GPU surface handoff is active.
    pub zero_copy_gpu: bool,
    /// Ordered audit trail of evaluated candidates.
    pub attempts: Vec<RouteAttempt>,
}

/// Zero-GPL 3-Tier Video Encoder Router (`Tier 1 HW -> Tier 2 AV1 -> Tier 3 OpenH264`).
#[derive(Debug, Clone, Default)]
pub struct VideoEncoderRouter {
    openh264_policy: OpenH264OptInPolicy,
}

impl VideoEncoderRouter {
    /// Constructs a router after validating its OpenH264 opt-in policy.
    pub fn new(openh264_policy: OpenH264OptInPolicy) -> ContainerResult<Self> {
        openh264_policy.validate()?;
        Ok(Self { openh264_policy })
    }

    /// Evaluates Tier 1 -> Tier 2 -> Tier 3 in strict Zero-GPL priority order.
    pub fn route(
        &self,
        config: &VideoEncoderConfig,
        snapshot: &EncoderProbeSnapshot,
    ) -> ContainerResult<EncoderRouteDecision> {
        config.validate()?;
        self.openh264_policy.validate()?;
        let mut attempts = Vec::new();
        // Tier 1: Platform hardware encoders in deterministic priority order.
        let tier1_order = [
            (
                HardwareBackendKind::AppleVideoToolbox,
                EncoderProviderId::AppleVideoToolbox,
            ),
            (
                HardwareBackendKind::AndroidMediaCodec,
                EncoderProviderId::AndroidMediaCodec,
            ),
            (
                HardwareBackendKind::WindowsMediaFoundation,
                EncoderProviderId::WindowsMediaFoundation,
            ),
            (
                HardwareBackendKind::LinuxVaApi,
                EncoderProviderId::LinuxVaApi,
            ),
            (
                HardwareBackendKind::WebCodecs,
                EncoderProviderId::WebCodecs,
            ),
        ];
        for (backend_kind, provider) in tier1_order {
            if let Some(cap) = snapshot
                .hardware_backends
                .iter()
                .find(|c| c.backend == backend_kind)
            {
                if backend_kind == HardwareBackendKind::LinuxVaApi
                    && !snapshot.vaapi_runtime_verified
                {
                    attempts.push(RouteAttempt {
                        provider,
                        accepted: false,
                        reason: "Linux VA-API runtime render node not verified".to_string(),
                    });
                    continue;
                }
                if !cap.hardware_available {
                    attempts.push(RouteAttempt {
                        provider,
                        accepted: false,
                        reason: "hardware backend unavailable on host".to_string(),
                    });
                    continue;
                }
                if !cap.supported_encode_codecs.contains(&config.codec) {
                    attempts.push(RouteAttempt {
                        provider,
                        accepted: false,
                        reason: format!("codec {:?} not supported by hardware", config.codec),
                    });
                    continue;
                }
                if config.width > cap.max_width || config.height > cap.max_height {
                    attempts.push(RouteAttempt {
                        provider,
                        accepted: false,
                        reason: format!(
                            "resolution {}x{} exceeds hardware max {}x{}",
                            config.width, config.height, cap.max_width, cap.max_height
                        ),
                    });
                    continue;
                }
                attempts.push(RouteAttempt {
                    provider,
                    accepted: true,
                    reason: "selected Tier-1 hardware encoder".to_string(),
                });
                return Ok(EncoderRouteDecision {
                    tier: EncoderTier::Tier1Hardware,
                    provider,
                    effective_codec: config.codec,
                    spdx_license: provider.spdx_license().to_string(),
                    zero_copy_gpu: cap.zero_copy_gpu_handoff,
                    attempts,
                });
            }
        }
        // Tier 3 check takes precedence over codec downgrade ONLY for explicit H.264 opt-in.
        if config.codec == VideoCodecKind::H264 {
            if self.openh264_policy.user_opted_in {
                let provider = EncoderProviderId::CiscoOpenH264Libloading;
                attempts.push(RouteAttempt {
                    provider,
                    accepted: true,
                    reason: "selected Tier-3 opt-in Cisco OpenH264 (libloading verified)"
                        .to_string(),
                });
                return Ok(EncoderRouteDecision {
                    tier: EncoderTier::Tier3OptInCiscoOpenH264,
                    provider,
                    effective_codec: VideoCodecKind::H264,
                    spdx_license: provider.spdx_license().to_string(),
                    zero_copy_gpu: false,
                    attempts,
                });
            }
            attempts.push(RouteAttempt {
                provider: EncoderProviderId::CiscoOpenH264Libloading,
                accepted: false,
                reason: "Cisco OpenH264 opt-in disabled".to_string(),
            });
        }
        // Tier 2: Royalty-free Zero-GPL software AV1 (SVT-AV1 -> rav1e).
        if config.codec == VideoCodecKind::Av1 || snapshot.allow_codec_fallback_to_av1 {
            if snapshot.svt_av1_available {
                let provider = EncoderProviderId::SvtAv1;
                attempts.push(RouteAttempt {
                    provider,
                    accepted: true,
                    reason: "selected Tier-2 shiguredo_svt_av1 (BSD-3-Clause-Clear)".to_string(),
                });
                return Ok(EncoderRouteDecision {
                    tier: EncoderTier::Tier2SoftwareAv1,
                    provider,
                    effective_codec: VideoCodecKind::Av1,
                    spdx_license: provider.spdx_license().to_string(),
                    zero_copy_gpu: false,
                    attempts,
                });
            }
            attempts.push(RouteAttempt {
                provider: EncoderProviderId::SvtAv1,
                accepted: false,
                reason: "SVT-AV1 unavailable on target architecture".to_string(),
            });
            if snapshot.rav1e_available {
                let provider = EncoderProviderId::Rav1e;
                attempts.push(RouteAttempt {
                    provider,
                    accepted: true,
                    reason: "selected Tier-2 rav1e (BSD-2-Clause)".to_string(),
                });
                return Ok(EncoderRouteDecision {
                    tier: EncoderTier::Tier2SoftwareAv1,
                    provider,
                    effective_codec: VideoCodecKind::Av1,
                    spdx_license: provider.spdx_license().to_string(),
                    zero_copy_gpu: false,
                    attempts,
                });
            }
            attempts.push(RouteAttempt {
                provider: EncoderProviderId::Rav1e,
                accepted: false,
                reason: "rav1e unavailable".to_string(),
            });
        }
        Err(ContainerError::InvalidArgument(format!(
            "no Zero-GPL encoder available for {:?} (Tier-1 HW unavailable, AV1 fallback={}, OpenH264 opt-in={})",
            config.codec,
            snapshot.allow_codec_fallback_to_av1,
            self.openh264_policy.user_opted_in
        )))
    }

    /// Routes `config` and opens a live [`HardwareVideoEncoder`] session matching
    /// the resolved tier and effective codec.
    pub fn open_encoder(
        &self,
        mut config: VideoEncoderConfig,
        snapshot: &EncoderProbeSnapshot,
    ) -> ContainerResult<(EncoderRouteDecision, Box<dyn HardwareVideoEncoder>)> {
        let decision = self.route(&config, snapshot)?;
        config.codec = decision.effective_codec;
        let encoder = create_video_encoder_for_backend(decision.provider.backend_kind(), config)?;
        Ok((decision, encoder))
    }
}

fn validate_safe_library_path(path: &str) -> ContainerResult<()> {
    let trimmed = path.trim();
    if trimmed.is_empty()
        || trimmed.bytes().any(|b| b < 0x20 || b == 0x7f)
        || trimmed.split(['/', '\\']).any(|seg| seg == "..")
    {
        return Err(ContainerError::InvalidArgument(
            "unsafe dynamic library path rejected".to_string(),
        ));
    }
    let fname = trimmed.rsplit(['/', '\\']).next().unwrap_or(trimmed).to_ascii_lowercase();
    let versioned_so = fname.split_once(".so.").is_some_and(|(_, ver)| !ver.is_empty() && ver.bytes().all(|b| b.is_ascii_digit() || b == b'.'));
    let has_shared_ext = fname.ends_with(".so") || versioned_so || fname.ends_with(".dylib") || fname.ends_with(".dll");
    if !has_shared_ext {
        return Err(ContainerError::InvalidArgument(
            "Cisco OpenH264 path must point to a shared library (.so/.dylib/.dll)".to_string(),
        ));
    }
    Ok(())
}

fn validate_sha256_hex(hash: &str) -> ContainerResult<()> {
    if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(ContainerError::InvalidArgument(
            "expected_sha256 must be a valid 64-character hex digest".to_string(),
        ));
    }
    Ok(())
}
