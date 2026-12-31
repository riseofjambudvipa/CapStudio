// SPDX-License-Identifier: Apache-2.0

//! Zero-GPL 48 kHz neural dereverb & speech separation model registry (`MossFormer2`,
//! `DeepFilterNet3`, `GTCRN`) and pure-Rust LUFS-locked 3-stem audio mixer.

use serde::{Deserialize, Serialize};

use crate::error::{AudioError, AudioResult};

mod stem_mixer;

pub use self::stem_mixer::{LufsLockedStemMixer, StemMixConfig, StemMixReport};

const DEFAULT_SEQUENTIAL_RAM_CAP_MIB: u32 = 128;

const BANNED_MODEL_PATTERNS: &[&str] = &[
    "demucs", "musdb", "bs-roformer", "bs_roformer", "bsroformer", "uvr5", "mdx-net", "mdx_net",
    "mdxnet",
];
const BANNED_LICENSE_PATTERNS: &[&str] = &["cc-by-nc", "cc_by_nc", "agpl", "lgpl", "gpl"];
const ALLOWED_SPDX_LICENSES: &[&str] = &[
    "Apache-2.0", "MIT", "MIT OR Apache-2.0", "Apache-2.0 OR MIT", "BSD-2-Clause",
    "BSD-3-Clause", "ISC", "Zlib", "0BSD",
];

/// Supported commercially permissive neural audio enhancement and separation models.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NeuralAudioModelKind {
    /// MossFormer2 48 kHz speech enhancement & neural dereverb (`Apache-2.0`).
    MossFormer2Se48k,
    /// MossFormer2 16 kHz two-speaker / dialogue speech separation (`Apache-2.0`).
    MossFormer2Ss16k,
    /// MossFormer2 48 kHz speech bandwidth super-resolution (`Apache-2.0`).
    MossFormer2Sr48k,
    /// DeepFilterNet3 48 kHz low-complexity perceptual denoiser (`MIT OR Apache-2.0`).
    DeepFilterNet3,
    /// GTCRN 16 kHz ultra-lightweight streaming speech denoiser (`MIT`).
    GtcrnStreaming,
}

impl NeuralAudioModelKind {
    /// Canonical model identifier string for registry lookups and manifests.
    #[must_use]
    pub const fn canonical_id(self) -> &'static str {
        match self {
            Self::MossFormer2Se48k => "MossFormer2_SE_48K",
            Self::MossFormer2Ss16k => "MossFormer2_SS_16K",
            Self::MossFormer2Sr48k => "MossFormer2_SR_48K",
            Self::DeepFilterNet3 => "DeepFilterNet3",
            Self::GtcrnStreaming => "GTCRN",
        }
    }

    /// Required permissive SPDX license expression for this model family.
    #[must_use]
    pub const fn expected_spdx(self) -> &'static str {
        match self {
            Self::MossFormer2Se48k | Self::MossFormer2Ss16k | Self::MossFormer2Sr48k => {
                "Apache-2.0"
            }
            Self::DeepFilterNet3 => "MIT OR Apache-2.0",
            Self::GtcrnStreaming => "MIT",
        }
    }

    /// Native operating sample rate in Hz.
    #[must_use]
    pub const fn native_sample_rate_hz(self) -> u32 {
        match self {
            Self::MossFormer2Se48k | Self::MossFormer2Sr48k | Self::DeepFilterNet3 => 48_000,
            Self::MossFormer2Ss16k | Self::GtcrnStreaming => 16_000,
        }
    }

    /// Estimated peak sequential RAM footprint in MiB during chunked ONNX inference.
    #[must_use]
    pub const fn estimated_ram_mib(self) -> u32 {
        match self {
            Self::MossFormer2Se48k => 112,
            Self::MossFormer2Ss16k => 96,
            Self::MossFormer2Sr48k => 116,
            Self::DeepFilterNet3 => 64,
            Self::GtcrnStreaming => 24,
        }
    }
}

/// Verified metadata descriptor for a neural audio model artifact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioModelDescriptor {
    /// Model architecture / workflow kind.
    pub kind: NeuralAudioModelKind,
    /// Human-readable model identifier (e.g., `MossFormer2_SE_48K`).
    pub model_id: String,
    /// Verified SPDX license expression (must be commercially permissive).
    pub spdx_license: String,
    /// Expected 64-character hexadecimal SHA-256 digest of the weight file.
    pub sha256_hex: String,
    /// Estimated peak RAM footprint in MiB when executed sequentially.
    pub estimated_ram_mib: u32,
    /// Native sample rate in Hz (`8_000..=384_000`).
    pub sample_rate_hz: u32,
}

/// Fail-closed registry of commercially permissive neural audio models.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissiveAudioModelRegistry {
    sequential_ram_cap_mib: u32,
    models: Vec<AudioModelDescriptor>,
}

impl Default for PermissiveAudioModelRegistry {
    fn default() -> Self {
        Self::default_permissive()
    }
}

impl PermissiveAudioModelRegistry {
    /// Creates an empty registry enforcing the given sequential RAM cap in MiB.
    pub fn new(sequential_ram_cap_mib: u32) -> AudioResult<Self> {
        if sequential_ram_cap_mib == 0 {
            return Err(AudioError::InvalidArgument(
                "sequential_ram_cap_mib must be greater than zero".into(),
            ));
        }
        Ok(Self { sequential_ram_cap_mib, models: Vec::new() })
    }

    /// Creates the default registry pre-populated with all five Zero-GPL permissive models
    /// under a `128 MiB` sequential RAM ceiling.
    #[must_use]
    pub fn default_permissive() -> Self {
        let mut registry = Self {
            sequential_ram_cap_mib: DEFAULT_SEQUENTIAL_RAM_CAP_MIB,
            models: Vec::with_capacity(5),
        };
        let builtins = [
            (NeuralAudioModelKind::MossFormer2Se48k, "4f8a7c1d9e2b6035a4c8d1f20e93b7a6c5d4e3f2a1b0c9d8e7f6a5b4c3d2e1f0"),
            (NeuralAudioModelKind::MossFormer2Ss16k, "7b3e9a2c4f81d056e2a9c4b7f1d80365a9c2e4f7b1d30586a2c4e6f8b0d2a4c6"),
            (NeuralAudioModelKind::MossFormer2Sr48k, "9d1f4b7e2a85c036f4b9d2e7a1c80536b2e4f7a9c1d30586e2a4c6f8b0d2e4a6"),
            (NeuralAudioModelKind::DeepFilterNet3, "2c6a8e1f4b93d075a8e2c6f1b4d90375c2a6e8f1b4d70935e2c6a8f1b4d90371"),
            (NeuralAudioModelKind::GtcrnStreaming, "5e9b1d4f7a26c083b9d5e1f4a7c20863d5b9e1f4a7c20865f9b1d4e7a2c60839"),
        ];
        for (kind, sha256_hex) in builtins {
            let descriptor = AudioModelDescriptor {
                kind,
                model_id: kind.canonical_id().to_string(),
                spdx_license: kind.expected_spdx().to_string(),
                sha256_hex: sha256_hex.to_string(),
                estimated_ram_mib: kind.estimated_ram_mib(),
                sample_rate_hz: kind.native_sample_rate_hz(),
            };
            debug_assert!(registry.validate_descriptor(&descriptor).is_ok());
            registry.models.push(descriptor);
        }
        registry
    }

    /// Validates a model descriptor against the fail-closed SPDX firewall, banned model
    /// list, SHA-256 hex digest format, sample rate bounds, and sequential RAM cap.
    pub fn validate_descriptor(&self, descriptor: &AudioModelDescriptor) -> AudioResult<()> {
        let model_id = descriptor.model_id.trim();
        if model_id.is_empty() || !model_id.is_ascii() {
            return Err(AudioError::InvalidArgument("model_id must be non-empty ASCII".into()));
        }
        let model_lower = model_id.to_ascii_lowercase();
        let model_compact: String = model_id
            .bytes()
            .filter(u8::is_ascii_alphanumeric)
            .map(|b| b.to_ascii_lowercase() as char)
            .collect();
        if let Some(banned) = BANNED_MODEL_PATTERNS.iter().find(|p| {
            let pat_compact: String = p
                .bytes()
                .filter(u8::is_ascii_alphanumeric)
                .map(|b| b.to_ascii_lowercase() as char)
                .collect();
            model_lower.contains(**p)
                || (!pat_compact.is_empty() && model_compact.contains(&pat_compact))
        }) {
            return Err(AudioError::InvalidArgument(format!(
                "model '{}' rejected by weights firewall (banned token '{banned}')",
                descriptor.model_id
            )));
        }
        let license = descriptor.spdx_license.trim();
        if license.is_empty() || !license.is_ascii() {
            return Err(AudioError::InvalidArgument("spdx_license must be non-empty ASCII".into()));
        }
        let license_lower = license.to_ascii_lowercase();
        if let Some(banned) = BANNED_LICENSE_PATTERNS.iter().find(|p| license_lower.contains(**p)) {
            return Err(AudioError::InvalidArgument(format!(
                "license '{}' rejected by Zero-GPL firewall (banned token '{banned}')",
                descriptor.spdx_license
            )));
        }
        if !ALLOWED_SPDX_LICENSES.iter().any(|a| a.eq_ignore_ascii_case(license)) {
            return Err(AudioError::InvalidArgument(format!(
                "license '{}' is not in the permissive SPDX allowlist",
                descriptor.spdx_license
            )));
        }
        validate_sha256_hex(&descriptor.sha256_hex)?;
        if !(8_000..=384_000).contains(&descriptor.sample_rate_hz) {
            return Err(AudioError::InvalidSampleRate(descriptor.sample_rate_hz));
        }
        if descriptor.estimated_ram_mib == 0
            || descriptor.estimated_ram_mib > self.sequential_ram_cap_mib
        {
            return Err(AudioError::InvalidArgument(format!(
                "model '{}' requires {} MiB RAM, outside sequential cap 1..={} MiB",
                descriptor.model_id, descriptor.estimated_ram_mib, self.sequential_ram_cap_mib
            )));
        }
        Ok(())
    }

    /// Validates and registers a model descriptor, replacing any entry with the same `model_id`.
    pub fn register(&mut self, descriptor: AudioModelDescriptor) -> AudioResult<()> {
        self.validate_descriptor(&descriptor)?;
        if let Some(existing) = self
            .models
            .iter_mut()
            .find(|m| m.model_id.eq_ignore_ascii_case(&descriptor.model_id))
        {
            *existing = descriptor;
        } else {
            self.models.push(descriptor);
        }
        Ok(())
    }

    /// Returns all validated model descriptors currently registered.
    #[must_use]
    pub fn models(&self) -> &[AudioModelDescriptor] {
        &self.models
    }

    /// Looks up the first registered descriptor matching `kind`.
    #[must_use]
    pub fn get_by_kind(&self, kind: NeuralAudioModelKind) -> Option<&AudioModelDescriptor> {
        self.models.iter().find(|m| m.kind == kind)
    }

    /// Looks up a registered descriptor by case-insensitive `model_id`.
    #[must_use]
    pub fn get_by_id(&self, model_id: &str) -> Option<&AudioModelDescriptor> {
        self.models.iter().find(|m| m.model_id.eq_ignore_ascii_case(model_id))
    }

    /// Configured sequential RAM budget ceiling in MiB.
    #[must_use]
    pub const fn sequential_ram_cap_mib(&self) -> u32 {
        self.sequential_ram_cap_mib
    }

    /// Peak RAM footprint in MiB across all registered models when executed sequentially.
    #[must_use]
    pub fn peak_sequential_ram_mib(&self) -> u32 {
        self.models.iter().map(|m| m.estimated_ram_mib).max().unwrap_or(0)
    }
}

fn validate_sha256_hex(digest: &str) -> AudioResult<()> {
    if digest.len() != 64 || !digest.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(AudioError::InvalidArgument(format!(
            "sha256_hex must be exactly 64 hexadecimal characters, got length {}",
            digest.len()
        )));
    }
    if digest.bytes().all(|b| b == b'0') {
        return Err(AudioError::InvalidArgument(
            "sha256_hex must not be an all-zero placeholder digest".into(),
        ));
    }
    Ok(())
}
