// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! 6-Platform Zero-GPL Hardware Video Codec Layer.
//!
//! Provides unified traits, zero-copy GPU surface handoff metadata, bitstream
//! adapters (`avcC`/Annex-B, `hvcC`, `av1C`), platform-specific backend
//! adapters, and a deterministic `select_best_backend()` factory with automatic
//! Zero-GPL software fallback.

pub mod android_mc;
pub mod apple_vt;
pub mod bitstream;
pub mod encoder_router;
pub mod linux_vaapi;
pub mod software_fallback;
pub mod web_codecs;
pub mod win_mf;

use capstudio_api::RationalTime;
use serde::{Deserialize, Serialize};

use crate::error::{ContainerError, ContainerResult};

/// Maximum supported video dimension (16K) for hardware and software codec sessions.
pub const MAX_CODEC_DIMENSION: u32 = 16_384;

/// Supported Zero-GPL video compression standards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VideoCodecKind {
    /// H.264 / AVC (ISO/IEC 14496-10).
    H264,
    /// H.265 / HEVC (ISO/IEC 23008-2).
    Hevc,
    /// AV1 (AOMedia Video 1).
    Av1,
}

/// Target hardware or software acceleration backend across all 6 CapStudio platforms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HardwareBackendKind {
    /// macOS / iOS Apple VideoToolbox (`CVPixelBuffer` / `IOSurface`).
    AppleVideoToolbox,
    /// Android NDK `AMediaCodec` (`AHardwareBuffer`).
    AndroidMediaCodec,
    /// Windows Media Foundation (`DXGI` shared texture handle).
    WindowsMediaFoundation,
    /// Linux VA-API (`DMA-BUF` file descriptor).
    LinuxVaApi,
    /// Web / WASM `WebCodecs` (`VideoFrame`).
    WebCodecs,
    /// Portable Zero-GPL CPU staging fallback available on every platform.
    SoftwareFallback,
}

/// CPU pixel layout for [`SurfaceHandleMeta::CpuStaging`] frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CpuPixelFormat {
    /// 8-bit packed RGBA (`4 * width * height` bytes).
    Rgba8,
    /// 8-bit planar YUV 4:2:0 (`Y`, `U`, `V` planes).
    Yuv420p,
}

/// Platform-native GPU surface or CPU staging handoff metadata for a decoded frame.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SurfaceHandleMeta {
    /// Apple VideoToolbox `CVPixelBuffer` backed by an `IOSurface`.
    CvPixelBuffer {
        /// Surface width in pixels.
        width: u32,
        /// Surface height in pixels.
        height: u32,
        /// CoreVideo pixel format FourCC (e.g. `kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange`).
        pixel_format_fourcc: u32,
        /// Whether the buffer is `IOSurface`-backed for zero-copy Metal import.
        io_surface_backed: bool,
    },
    /// Android `AHardwareBuffer` for zero-copy Vulkan / GLES texture import.
    AHardwareBuffer {
        /// Surface width in pixels.
        width: u32,
        /// Surface height in pixels.
        height: u32,
        /// Android `AHardwareBuffer_Format` constant.
        ahb_format: u32,
        /// Android `AHardwareBuffer_UsageFlags` bitmask.
        usage_flags: u64,
    },
    /// Windows DXGI shared D3D11/D3D12 texture handle.
    DxgiSharedHandle {
        /// Surface width in pixels.
        width: u32,
        /// Surface height in pixels.
        height: u32,
        /// `DXGI_FORMAT` enum value (e.g. `103` for `DXGI_FORMAT_NV12`).
        dxgi_format: u32,
        /// Adapter LUID identifying the owning GPU.
        adapter_luid: u64,
    },
    /// Linux VA-API `DMA-BUF` export metadata for zero-copy Vulkan/wgpu import.
    DmaBufFd {
        /// Surface width in pixels.
        width: u32,
        /// Surface height in pixels.
        height: u32,
        /// DRM FourCC code (e.g. `NV12` = `0x3231564E`).
        drm_fourcc: u32,
        /// DRM format modifier (linear or tiled).
        modifier: u64,
    },
    /// Browser `WebCodecs` `VideoFrame` descriptor for zero-copy WebGPU import.
    WebVideoFrame {
        /// Coded width in pixels.
        width: u32,
        /// Coded height in pixels.
        height: u32,
        /// `VideoPixelFormat` string (e.g. `"NV12"`, `"I420"`, `"RGBA"`).
        coded_format: String,
        /// Frame timestamp in microseconds.
        timestamp_us: i64,
    },
    /// Portable CPU staging buffer when hardware zero-copy is unavailable.
    CpuStaging {
        /// Surface width in pixels.
        width: u32,
        /// Surface height in pixels.
        height: u32,
        /// Pixel memory layout.
        pixel_format: CpuPixelFormat,
    },
}

/// Planar 8-bit YUV 4:2:0 pixel planes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Yuv420pPlanes {
    /// Luma plane (`width * height` bytes).
    pub y: Vec<u8>,
    /// Blue-difference chroma plane (`(width / 2) * (height / 2)` bytes).
    pub u: Vec<u8>,
    /// Red-difference chroma plane (`(width / 2) * (height / 2)` bytes).
    pub v: Vec<u8>,
}

/// Encoded video bitstream packet carrying exact [`RationalTime`] timestamps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodedVideoPacket {
    /// Exact presentation timestamp.
    pub pts: RationalTime,
    /// Exact decoding timestamp.
    pub dts: RationalTime,
    /// Whether this packet is a random-access keyframe (IDR / sequence header).
    pub keyframe: bool,
    /// Video codec standard of `payload`.
    pub codec: VideoCodecKind,
    /// Raw encoded bitstream bytes.
    pub payload: Vec<u8>,
}

impl EncodedVideoPacket {
    /// Validates packet invariants before submission to a decoder or muxer.
    pub fn validate(&self) -> ContainerResult<()> {
        if self.payload.is_empty() {
            return Err(ContainerError::InvalidArgument(
                "encoded video packet payload cannot be empty".to_string(),
            ));
        }
        Ok(())
    }
}

/// Decoded video frame carrying GPU surface metadata and optional CPU pixel planes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedVideoFrame {
    /// Frame width in pixels (non-zero, even).
    pub width: u32,
    /// Frame height in pixels (non-zero, even).
    pub height: u32,
    /// Exact presentation timestamp.
    pub pts: RationalTime,
    /// Zero-copy GPU surface or CPU staging descriptor.
    pub surface: SurfaceHandleMeta,
    /// Optional packed RGBA8 CPU pixel buffer (`4 * width * height` bytes).
    pub rgba8: Option<Vec<u8>>,
    /// Optional planar YUV 4:2:0 CPU pixel planes.
    pub yuv420p: Option<Yuv420pPlanes>,
}

impl DecodedVideoFrame {
    /// Validates dimensions and any populated CPU pixel buffers.
    pub fn validate(&self) -> ContainerResult<()> {
        validate_dimensions(self.width, self.height)?;
        let pixel_count = (self.width as usize)
            .checked_mul(self.height as usize)
            .ok_or_else(|| ContainerError::InvalidArgument("frame pixel count overflow".into()))?;
        if let Some(ref rgba) = self.rgba8 {
            let expected = pixel_count
                .checked_mul(4)
                .ok_or_else(|| ContainerError::InvalidArgument("RGBA buffer size overflow".into()))?;
            if rgba.len() != expected {
                return Err(ContainerError::InvalidArgument(format!(
                    "RGBA8 buffer size mismatch: expected {expected} bytes for {}x{}, got {}",
                    self.width,
                    self.height,
                    rgba.len()
                )));
            }
        }
        if let Some(ref yuv) = self.yuv420p {
            let chroma_expected = (self.width as usize / 2) * (self.height as usize / 2);
            if yuv.y.len() != pixel_count
                || yuv.u.len() != chroma_expected
                || yuv.v.len() != chroma_expected
            {
                return Err(ContainerError::InvalidArgument(format!(
                    "YUV420p plane mismatch for {}x{}: Y={}, U={}, V={}",
                    self.width,
                    self.height,
                    yuv.y.len(),
                    yuv.u.len(),
                    yuv.v.len()
                )));
            }
        }
        Ok(())
    }
}

/// Capability report advertised by a hardware or software video codec backend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HardwareCodecCapabilities {
    /// Backend identifier.
    pub backend: HardwareBackendKind,
    /// Codecs supported for decoding.
    pub supported_decode_codecs: Vec<VideoCodecKind>,
    /// Codecs supported for encoding.
    pub supported_encode_codecs: Vec<VideoCodecKind>,
    /// Whether this backend supports zero-copy GPU texture handoff.
    pub zero_copy_gpu_handoff: bool,
    /// Maximum supported frame width in pixels.
    pub max_width: u32,
    /// Maximum supported frame height in pixels.
    pub max_height: u32,
    /// Whether the backend is currently usable on the running host.
    pub hardware_available: bool,
}

/// Configuration for creating a [`HardwareVideoDecoder`] session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoDecoderConfig {
    /// Target video codec.
    pub codec: VideoCodecKind,
    /// Expected coded frame width (non-zero, even).
    pub width: u32,
    /// Expected coded frame height (non-zero, even).
    pub height: u32,
    /// Optional container extradata (`avcC`, `hvcC`, or `av1C`).
    pub extradata: Vec<u8>,
}

impl VideoDecoderConfig {
    /// Validates decoder configuration dimensions.
    pub fn validate(&self) -> ContainerResult<()> {
        validate_dimensions(self.width, self.height)
    }
}

/// Configuration for creating a [`HardwareVideoEncoder`] session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoEncoderConfig {
    /// Target video codec.
    pub codec: VideoCodecKind,
    /// Coded frame width (non-zero, even).
    pub width: u32,
    /// Coded frame height (non-zero, even).
    pub height: u32,
    /// Frame rate numerator (e.g. `30_000` for 29.97 fps).
    pub fps_num: u32,
    /// Frame rate denominator (e.g. `1_001` for 29.97 fps).
    pub fps_den: u32,
    /// Target bitrate in bits per second.
    pub bitrate_bps: u64,
    /// Keyframe cadence in frames (must be `>= 1`).
    pub keyframe_interval: u32,
}

impl VideoEncoderConfig {
    /// Validates encoder configuration dimensions, frame rate, and bitrate.
    pub fn validate(&self) -> ContainerResult<()> {
        validate_dimensions(self.width, self.height)?;
        if self.fps_num == 0 || self.fps_den == 0 {
            return Err(ContainerError::InvalidArgument(
                "encoder fps_num and fps_den must be > 0".to_string(),
            ));
        }
        if self.bitrate_bps == 0 {
            return Err(ContainerError::InvalidArgument(
                "encoder bitrate_bps must be > 0".to_string(),
            ));
        }
        if self.keyframe_interval == 0 {
            return Err(ContainerError::InvalidArgument(
                "encoder keyframe_interval must be >= 1".to_string(),
            ));
        }
        Ok(())
    }
}

/// Unified 6-platform hardware/software video decoder trait.
pub trait HardwareVideoDecoder: Send {
    /// Returns the concrete backend backing this decoder instance.
    fn backend_kind(&self) -> HardwareBackendKind;

    /// Returns static and runtime capabilities for this backend.
    fn capabilities(&self) -> HardwareCodecCapabilities;

    /// Submits one encoded video packet and returns any immediately decoded frames.
    fn submit_packet(&mut self, packet: &EncodedVideoPacket) -> ContainerResult<Vec<DecodedVideoFrame>>;

    /// Flushes any delayed/reordered decoded frames from the codec pipeline.
    fn flush(&mut self) -> ContainerResult<Vec<DecodedVideoFrame>>;
}

/// Unified 6-platform hardware/software video encoder trait.
pub trait HardwareVideoEncoder: Send {
    /// Returns the concrete backend backing this encoder instance.
    fn backend_kind(&self) -> HardwareBackendKind;

    /// Returns static and runtime capabilities for this backend.
    fn capabilities(&self) -> HardwareCodecCapabilities;

    /// Encodes one decoded frame and returns any immediately produced bitstream packets.
    fn encode_frame(&mut self, frame: &DecodedVideoFrame) -> ContainerResult<Vec<EncodedVideoPacket>>;

    /// Flushes any buffered encoded packets from the codec pipeline.
    fn flush(&mut self) -> ContainerResult<Vec<EncodedVideoPacket>>;
}

/// Probes capability metadata for all 6 CapStudio codec backends in deterministic order.
#[must_use]
pub fn probe_all_backends() -> Vec<HardwareCodecCapabilities> {
    vec![
        apple_vt::probe_capabilities(),
        android_mc::probe_capabilities(),
        win_mf::probe_capabilities(),
        linux_vaapi::probe_capabilities(),
        web_codecs::probe_capabilities(),
        software_fallback::probe_capabilities(),
    ]
}

/// Deterministically selects the best available hardware codec backend for the current host,
/// falling back cleanly to [`HardwareBackendKind::SoftwareFallback`] when unavailable.
#[must_use]
pub fn select_best_backend() -> HardwareBackendKind {
    if apple_vt::is_available() {
        return HardwareBackendKind::AppleVideoToolbox;
    }
    if android_mc::is_available() {
        return HardwareBackendKind::AndroidMediaCodec;
    }
    if win_mf::is_available() {
        return HardwareBackendKind::WindowsMediaFoundation;
    }
    if linux_vaapi::is_available() {
        return HardwareBackendKind::LinuxVaApi;
    }
    if web_codecs::is_available() {
        return HardwareBackendKind::WebCodecs;
    }
    HardwareBackendKind::SoftwareFallback
}

/// Creates a decoder using [`select_best_backend`], falling back to Zero-GPL software decode
/// if hardware initialization fails at runtime.
pub fn create_video_decoder(
    config: VideoDecoderConfig,
) -> ContainerResult<Box<dyn HardwareVideoDecoder>> {
    config.validate()?;
    let preferred = select_best_backend();
    match create_video_decoder_for_backend(preferred, config.clone()) {
        Ok(decoder) => Ok(decoder),
        Err(_) if preferred != HardwareBackendKind::SoftwareFallback => {
            create_video_decoder_for_backend(HardwareBackendKind::SoftwareFallback, config)
        }
        Err(err) => Err(err),
    }
}

/// Creates an encoder using [`select_best_backend`], falling back to Zero-GPL software encode
/// if hardware initialization fails at runtime.
pub fn create_video_encoder(
    config: VideoEncoderConfig,
) -> ContainerResult<Box<dyn HardwareVideoEncoder>> {
    config.validate()?;
    let preferred = select_best_backend();
    match create_video_encoder_for_backend(preferred, config.clone()) {
        Ok(encoder) => Ok(encoder),
        Err(_) if preferred != HardwareBackendKind::SoftwareFallback => {
            create_video_encoder_for_backend(HardwareBackendKind::SoftwareFallback, config)
        }
        Err(err) => Err(err),
    }
}

/// Creates a decoder explicitly bound to `backend`.
pub fn create_video_decoder_for_backend(
    backend: HardwareBackendKind,
    config: VideoDecoderConfig,
) -> ContainerResult<Box<dyn HardwareVideoDecoder>> {
    config.validate()?;
    match backend {
        HardwareBackendKind::AppleVideoToolbox => {
            Ok(Box::new(apple_vt::AppleVtDecoder::new(config)?))
        }
        HardwareBackendKind::AndroidMediaCodec => {
            Ok(Box::new(android_mc::AndroidMcDecoder::new(config)?))
        }
        HardwareBackendKind::WindowsMediaFoundation => {
            Ok(Box::new(win_mf::WinMfDecoder::new(config)?))
        }
        HardwareBackendKind::LinuxVaApi => {
            Ok(Box::new(linux_vaapi::LinuxVaApiDecoder::new(config)?))
        }
        HardwareBackendKind::WebCodecs => {
            Ok(Box::new(web_codecs::WebCodecsDecoder::new(config)?))
        }
        HardwareBackendKind::SoftwareFallback => {
            Ok(Box::new(software_fallback::SoftwareFallbackDecoder::new(config)?))
        }
    }
}

/// Creates an encoder explicitly bound to `backend`.
pub fn create_video_encoder_for_backend(
    backend: HardwareBackendKind,
    config: VideoEncoderConfig,
) -> ContainerResult<Box<dyn HardwareVideoEncoder>> {
    config.validate()?;
    match backend {
        HardwareBackendKind::AppleVideoToolbox => {
            Ok(Box::new(apple_vt::AppleVtEncoder::new(config)?))
        }
        HardwareBackendKind::AndroidMediaCodec => {
            Ok(Box::new(android_mc::AndroidMcEncoder::new(config)?))
        }
        HardwareBackendKind::WindowsMediaFoundation => {
            Ok(Box::new(win_mf::WinMfEncoder::new(config)?))
        }
        HardwareBackendKind::LinuxVaApi => {
            Ok(Box::new(linux_vaapi::LinuxVaApiEncoder::new(config)?))
        }
        HardwareBackendKind::WebCodecs => {
            Ok(Box::new(web_codecs::WebCodecsEncoder::new(config)?))
        }
        HardwareBackendKind::SoftwareFallback => {
            Ok(Box::new(software_fallback::SoftwareFallbackEncoder::new(config)?))
        }
    }
}

pub(crate) fn validate_dimensions(width: u32, height: u32) -> ContainerResult<()> {
    if width == 0
        || height == 0
        || !width.is_multiple_of(2)
        || !height.is_multiple_of(2)
        || width > MAX_CODEC_DIMENSION
        || height > MAX_CODEC_DIMENSION
    {
        return Err(ContainerError::InvalidArgument(format!(
            "video dimensions must be even and in 2..={MAX_CODEC_DIMENSION}, got {width}x{height}"
        )));
    }
    Ok(())
}
