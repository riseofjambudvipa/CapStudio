// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! 6-platform 10-bit HDR hardware encoder profile negotiation (`M16.4`).

use serde::{Deserialize, Serialize};

use crate::error::{ContainerError, ContainerResult};
use crate::hdr_boxes::{ColrNclxBox, ContentLightLevelInfoBox, MasteringDisplayColorVolumeBox};
use crate::hw_codec::VideoCodecKind;
use crate::hw_codec::encoder_router::{LICENSE_OS_NATIVE, LICENSE_SVT_AV1};

/// SPDX license identifier for Linux Vulkan Video (`gpu-video`).
pub const LICENSE_GPU_VIDEO_MIT: &str = "MIT (gpu-video)";

/// Target platform across CapStudio's 6-platform matrix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HdrTargetPlatform {
    /// macOS desktop (Apple VideoToolbox).
    MacOs,
    /// iOS / iPadOS mobile (Apple VideoToolbox).
    Ios,
    /// Windows desktop (Media Foundation).
    Windows,
    /// Android mobile (NDK `AMediaCodec`).
    Android,
    /// Linux desktop (Vulkan Video `gpu-video` / VA-API).
    Linux,
    /// Browser / WASM (`WebCodecs`).
    Web,
}

/// Concrete encoder backend selected for 10-bit HDR (or SDR AgX fallback).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HdrEncoderBackend {
    /// Apple VideoToolbox (`HEVC Main10` / `P010`).
    AppleVideoToolbox,
    /// Windows Media Foundation (`HEVC Main10` / `P010`).
    WindowsMediaFoundation,
    /// Android `AMediaCodec` (`HEVCProfileMain10HDR10`).
    AndroidMediaCodec,
    /// Linux Vulkan Video via `gpu-video` (`MIT`).
    LinuxVulkanVideo,
    /// Linux VA-API (`VAProfileHEVCMain10`).
    LinuxVaApi,
    /// Browser `WebCodecs` (`av01.0.08M.10` or SDR AgX fallback).
    WebCodecs,
    /// Tier-2 royalty-free 10-bit software `shiguredo_svt_av1` (`BSD-3-Clause-Clear`).
    SvtAv110Bit,
}

/// Pixel memory layout negotiated for the active encoder session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HdrPixelFormat {
    /// 10-bit semi-planar YUV 4:2:0 (`P010` / `YUVP010` / VideoToolbox 10-bit BiPlanar).
    P010,
    /// 10-bit planar YUV 4:2:0 (`YUV420P10LE`) for Tier-2 SVT-AV1 software encode.
    Yuv420p10Le,
    /// 8-bit `NV12` SDR BT.709 surface used after AgX tone-mapping on unsupported browsers.
    Nv12Sdr8Bit,
}

/// HDR transfer function requested by the export pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HdrTransferFunction {
    /// SMPTE ST 2084 Perceptual Quantizer (ITU-T H.273 code `16`).
    PqSt2084,
    /// ARIB STD-B67 Hybrid Log-Gamma (ITU-T H.273 code `18`).
    HlgAribB67,
}

/// Hardware/software capability probe fed into [`Hdr10EncoderNegotiator`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HdrCapabilityProbe {
    /// Target platform being negotiated.
    pub platform: HdrTargetPlatform,
    /// Apple VideoToolbox 10-bit HEVC Main10 hardware encode availability.
    pub apple_vt_10bit: bool,
    /// Windows Media Foundation 10-bit HEVC Main10 hardware encode availability.
    pub win_mf_10bit: bool,
    /// Android `AMediaCodec` `HEVCProfileMain10HDR10` hardware encode availability.
    pub android_mc_hdr10: bool,
    /// Linux Vulkan Video (`gpu-video` MIT) 10-bit hardware encode availability.
    pub linux_vulkan_video_10bit: bool,
    /// Linux VA-API 10-bit hardware encode availability.
    pub linux_vaapi_10bit: bool,
    /// Browser `WebCodecs` 10-bit HDR probe result (`isConfigSupported`).
    pub webcodecs_10bit: bool,
    /// Tier-2 10-bit `shiguredo_svt_av1` software fallback availability.
    pub svt_av1_10bit_available: bool,
}

/// Caller request specifying desired HDR10 transfer and mastering metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hdr10NegotiationRequest {
    /// Desired HDR transfer function (PQ ST 2084 or HLG).
    pub transfer: HdrTransferFunction,
    /// Whether full-range signaling is requested in `colr`/`nclx`.
    pub full_range: bool,
    /// Mastering display colour volume metadata (`mdcv`).
    pub mdcv: MasteringDisplayColorVolumeBox,
    /// Content light level metadata (`clli`).
    pub clli: ContentLightLevelInfoBox,
}

impl Hdr10NegotiationRequest {
    /// Validates mastering and content light level metadata.
    pub fn validate(&self) -> ContainerResult<()> {
        self.mdcv.validate()?;
        self.clli.validate()
    }

    /// Builds the corresponding BT.2020 `colr`/`nclx` box for this request.
    #[must_use]
    pub const fn colr_box(&self) -> ColrNclxBox {
        match self.transfer {
            HdrTransferFunction::PqSt2084 => ColrNclxBox::bt2020_pq(self.full_range),
            HdrTransferFunction::HlgAribB67 => ColrNclxBox::bt2020_hlg(self.full_range),
        }
    }
}

/// Deterministic output of [`Hdr10EncoderNegotiator::negotiate`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hdr10NegotiatedProfile {
    /// Target platform for which this profile was negotiated.
    pub platform: HdrTargetPlatform,
    /// Selected hardware or Tier-2 software encoder backend.
    pub backend: HdrEncoderBackend,
    /// Effective output video codec standard.
    pub codec: VideoCodecKind,
    /// Concrete platform profile string (e.g. `"HEVC Main10"`, `"HEVCProfileMain10HDR10"`).
    pub profile_name: String,
    /// Negotiated pixel memory layout.
    pub pixel_format: HdrPixelFormat,
    /// Encoded bit depth (`10` for HDR10, `8` for WebCodecs AgX SDR fallback).
    pub bit_depth: u8,
    /// Whether zero-copy GPU texture handoff is active.
    pub zero_copy_gpu: bool,
    /// Audited Zero-GPL SPDX license identifier for the selected backend.
    pub spdx_license: String,
    /// `true` when WebCodecs lacks 10-bit support and falls back to AgX SDR BT.709.
    pub sdr_agx_fallback: bool,
    /// Final ISO BMFF `colr`/`nclx` box to write into the MP4 sample entry.
    pub colr_box: ColrNclxBox,
    /// Optional ISO BMFF `mdcv` box (`None` when downgraded to SDR AgX fallback).
    pub mdcv_box: Option<MasteringDisplayColorVolumeBox>,
    /// Optional ISO BMFF `clli` box (`None` when downgraded to SDR AgX fallback).
    pub clli_box: Option<ContentLightLevelInfoBox>,
}

/// 6-platform 10-bit HDR hardware encoder profile negotiator (`M16.4`).
#[derive(Debug, Clone, Copy, Default)]
pub struct Hdr10EncoderNegotiator;

impl Hdr10EncoderNegotiator {
    /// Negotiates the highest-priority Zero-GPL 10-bit HDR encoder profile for `probe`.
    pub fn negotiate(
        &self,
        request: &Hdr10NegotiationRequest,
        probe: &HdrCapabilityProbe,
    ) -> ContainerResult<Hdr10NegotiatedProfile> {
        request.validate()?;
        let hdr_colr = request.colr_box();
        hdr_colr.validate()?;

        let selected = match probe.platform {
            HdrTargetPlatform::MacOs | HdrTargetPlatform::Ios if probe.apple_vt_10bit => Some((
                HdrEncoderBackend::AppleVideoToolbox,
                VideoCodecKind::Hevc,
                "HEVC Main10",
                HdrPixelFormat::P010,
                true,
                LICENSE_OS_NATIVE,
            )),
            HdrTargetPlatform::Windows if probe.win_mf_10bit => Some((
                HdrEncoderBackend::WindowsMediaFoundation,
                VideoCodecKind::Hevc,
                "HEVC Main10",
                HdrPixelFormat::P010,
                true,
                LICENSE_OS_NATIVE,
            )),
            HdrTargetPlatform::Android if probe.android_mc_hdr10 => Some((
                HdrEncoderBackend::AndroidMediaCodec,
                VideoCodecKind::Hevc,
                "HEVCProfileMain10HDR10",
                HdrPixelFormat::P010,
                true,
                LICENSE_OS_NATIVE,
            )),
            HdrTargetPlatform::Linux if probe.linux_vulkan_video_10bit => Some((
                HdrEncoderBackend::LinuxVulkanVideo,
                VideoCodecKind::Hevc,
                "VulkanVideo HEVC Main10 (gpu-video)",
                HdrPixelFormat::P010,
                true,
                LICENSE_GPU_VIDEO_MIT,
            )),
            HdrTargetPlatform::Linux if probe.linux_vaapi_10bit => Some((
                HdrEncoderBackend::LinuxVaApi,
                VideoCodecKind::Hevc,
                "VAProfileHEVCMain10",
                HdrPixelFormat::P010,
                true,
                LICENSE_OS_NATIVE,
            )),
            HdrTargetPlatform::Web if probe.webcodecs_10bit => Some((
                HdrEncoderBackend::WebCodecs,
                VideoCodecKind::Av1,
                "WebCodecs AV1 Main10 (av01.0.08M.10)",
                HdrPixelFormat::P010,
                true,
                LICENSE_OS_NATIVE,
            )),
            HdrTargetPlatform::Web => {
                return Ok(Hdr10NegotiatedProfile {
                    platform: HdrTargetPlatform::Web,
                    backend: HdrEncoderBackend::WebCodecs,
                    codec: VideoCodecKind::Av1,
                    profile_name: "WebCodecs 8-bit SDR BT.709 (AgX Fallback)".into(),
                    pixel_format: HdrPixelFormat::Nv12Sdr8Bit,
                    bit_depth: 8,
                    zero_copy_gpu: true,
                    spdx_license: LICENSE_OS_NATIVE.into(),
                    sdr_agx_fallback: true,
                    colr_box: ColrNclxBox::bt709_sdr(request.full_range),
                    mdcv_box: None,
                    clli_box: None,
                });
            }
            _ if probe.svt_av1_10bit_available => Some((
                HdrEncoderBackend::SvtAv110Bit,
                VideoCodecKind::Av1,
                "SVT-AV1 Main10 (shiguredo_svt_av1)",
                HdrPixelFormat::Yuv420p10Le,
                false,
                LICENSE_SVT_AV1,
            )),
            _ => None,
        };

        let (backend, codec, profile_name, pixel_format, zero_copy_gpu, spdx_license) =
            selected.ok_or_else(|| {
                ContainerError::InvalidArgument(format!(
                    "no 10-bit HDR encoder available for {:?}",
                    probe.platform
                ))
            })?;
        Ok(Hdr10NegotiatedProfile {
            platform: probe.platform,
            backend,
            codec,
            profile_name: profile_name.into(),
            pixel_format,
            bit_depth: 10,
            zero_copy_gpu,
            spdx_license: spdx_license.into(),
            sdr_agx_fallback: false,
            colr_box: hdr_colr,
            mdcv_box: Some(request.mdcv),
            clli_box: Some(request.clli),
        })
    }
}
