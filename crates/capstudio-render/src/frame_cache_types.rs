// SPDX-License-Identifier: Apache-2.0

//! Types, pixel-format byte math, platform zero-copy decode handles, and scrubber velocity
//! state machine for the dual-tier `<128 MiB` NV12 frame-cache ring.

use serde::{Deserialize, Serialize};

use crate::error::{RenderError, RenderResult};

/// Hard VRAM/RAM ceiling for the combined NV12 frame-cache ring (`128 MiB`).
pub const FRAME_CACHE_HARD_CAP_BYTES: usize = 128 * 1024 * 1024;
/// Default active 4K NV12 playback ring capacity (`8` slots = `94.92 MiB`).
pub const PLAYBACK_4K_MAX_SLOTS: usize = 8;
/// Default 540p NV12 GOP I-frame scrub ring capacity (`32` slots = `23.73 MiB`).
pub const SCRUB_540P_MAX_SLOTS: usize = 32;
/// Exact byte size of one `3840x2160` NV12 biplanar frame (`12,441,600` bytes).
pub const UHD_4K_NV12_FRAME_BYTES: usize = 3_840 * 2_160 * 3 / 2;
/// Exact byte size of one `960x540` NV12 scrub-proxy frame (`777,600` bytes).
pub const PROXY_540P_NV12_FRAME_BYTES: usize = 960 * 540 * 3 / 2;
/// Combined dual-tier allocation target (`118.65 MiB`, leaving `9.35 MiB` headroom).
pub const COMBINED_DUAL_TIER_TARGET_BYTES: usize =
    PLAYBACK_4K_MAX_SLOTS * UHD_4K_NV12_FRAME_BYTES
        + SCRUB_540P_MAX_SLOTS * PROXY_540P_NV12_FRAME_BYTES;
/// Maximum supported NV12 frame width (`8K UHD`).
pub const MAX_CACHE_FRAME_WIDTH: u32 = 7_680;
/// Maximum supported NV12 frame height (`8K UHD`).
pub const MAX_CACHE_FRAME_HEIGHT: u32 = 4_320;
/// Scrubber speed multiplier above which B/P-frame decodes cancel in favor of 540p I-frames.
pub const SCRUB_FAST_VELOCITY_THRESHOLD: f32 = 2.0;

/// Biplanar YUV pixel formats permitted inside the `<128 MiB` frame-cache ring.
///
/// Packed RGBA8 is intentionally excluded (`31.64 MiB` per 4K frame vs `11.87 MiB` for NV12).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FrameCachePixelFormat {
    /// 8-bit 4:2:0 biplanar NV12 (`R8Unorm` Y plane + `Rg8Unorm` interleaved UV plane).
    Nv12Biplanar8,
    /// 10-bit HDR 4:2:0 biplanar P010 (`R16Unorm` Y plane + `Rg16Unorm` interleaved UV plane).
    P010Biplanar10,
}

impl FrameCachePixelFormat {
    /// Computes the exact byte footprint for validated even-dimension frames.
    pub fn frame_bytes(self, width: u32, height: u32) -> RenderResult<usize> {
        validate_nv12_dimensions(width, height)?;
        let luma_pixels = (width as usize).checked_mul(height as usize).ok_or_else(|| {
            RenderError::InvalidDimensions {
                width,
                height,
                reason: "frame pixel count overflowed usize".to_string(),
            }
        })?;
        let bytes = match self {
            Self::Nv12Biplanar8 => luma_pixels.checked_mul(3).map(|v| v / 2),
            Self::P010Biplanar10 => luma_pixels.checked_mul(3),
        };
        bytes.ok_or_else(|| RenderError::InvalidDimensions {
            width,
            height,
            reason: "frame byte size overflowed usize".to_string(),
        })
    }
}

/// Validates even non-zero NV12/P010 dimensions within the `8K` safety ceiling.
pub fn validate_nv12_dimensions(width: u32, height: u32) -> RenderResult<()> {
    if width == 0 || height == 0 {
        return Err(RenderError::InvalidDimensions {
            width,
            height,
            reason: "NV12 frame width and height must be non-zero".to_string(),
        });
    }
    if !width.is_multiple_of(2) || !height.is_multiple_of(2) {
        return Err(RenderError::InvalidDimensions {
            width,
            height,
            reason: "NV12/P010 4:2:0 chroma subsampling requires even width and height".to_string(),
        });
    }
    if width > MAX_CACHE_FRAME_WIDTH || height > MAX_CACHE_FRAME_HEIGHT {
        return Err(RenderError::InvalidDimensions {
            width,
            height,
            reason: format!(
                "dimensions exceed 8K ceiling ({MAX_CACHE_FRAME_WIDTH}x{MAX_CACHE_FRAME_HEIGHT})"
            ),
        });
    }
    Ok(())
}

/// Dual-tier cache partition separating active 4K playback from 540p GOP I-frame scrubbing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FrameCacheTier {
    /// Active full-resolution playback ring (`8` slots: `2` back + `1` current + `5` lookahead).
    Playback4k,
    /// Instant GOP I-frame scrub-proxy ring (`32` slots at `960x540` NV12).
    ScrubProxy540p,
}

/// Platform-native zero-copy hardware decoder handle or headless software NV12 staging fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlatformDecodeHandle {
    /// macOS / iOS VideoToolbox `CVPixelBuffer` backed by an `IOSurfaceRef`.
    VideoToolboxIoSurface {
        /// Retained `CVPixelBufferRef` opaque address.
        cv_pixel_buffer_ptr: u64,
        /// Backing `IOSurfaceID` for Metal `newTextureWithDescriptor:iosurface:plane:`.
        iosurface_id: u32,
        /// Luma plane row stride in bytes.
        y_stride: u32,
        /// Chroma plane row stride in bytes.
        uv_stride: u32,
    },
    /// Windows Media Foundation D3D11 NV12 surface shared into D3D12 via NT `HANDLE`.
    MediaFoundationDxgi {
        /// `IDXGIResource1::CreateSharedHandle` NT handle value.
        shared_handle: u64,
        /// Cross-API `ID3D11Fence`/`ID3D12Fence` signal value required before sampling.
        fence_value: u64,
        /// Luma plane row stride in bytes.
        y_stride: u32,
        /// Chroma plane row stride in bytes.
        uv_stride: u32,
    },
    /// Android `AMediaCodec` -> `AImageReader` `AHardwareBuffer` with Vulkan acquire sync FD.
    AMediaCodecHardwareBuffer {
        /// Opaque `AHardwareBuffer*` pointer.
        ahb_ptr: u64,
        /// Vulkan acquire sync file descriptor (`-1` if already signaled).
        acquire_sync_fd: i32,
        /// Luma plane row stride in bytes.
        y_stride: u32,
        /// Chroma plane row stride in bytes.
        uv_stride: u32,
    },
    /// Linux VA-API `DRM_PRIME_2` DMA-BUF export imported via `VK_EXT_external_memory_dma_buf`.
    VaApiDmaBuf {
        /// Exported DMA-BUF file descriptor (must be `>= 0`).
        dma_buf_fd: i32,
        /// Backing `VASurfaceID` returned to the decoder pool on eviction.
        va_surface_id: u32,
        /// DRM format modifier.
        drm_modifier: u64,
        /// Luma plane row stride in bytes.
        y_stride: u32,
        /// Chroma plane row stride in bytes.
        uv_stride: u32,
    },
    /// Web (`wasm32`) WebCodecs `VideoFrame` imported via `GPUDevice::importExternalTexture`.
    WebCodecsVideoFrame {
        /// Registered JS `VideoFrame` table handle (non-zero; must call `.close()` on eviction).
        frame_id: u64,
        /// Presentation timestamp in microseconds.
        timestamp_us: i64,
    },
    /// CPU-only software NV12 staging upload fallback for headless CI and Mesa software raster.
    SoftwareNv12Staging {
        /// Unique monotonic staging buffer identifier.
        staging_id: u64,
    },
}

impl PlatformDecodeHandle {
    /// Returns `true` when this handle represents true zero-copy GPU surface sharing.
    #[must_use]
    pub const fn is_zero_copy(self) -> bool {
        !matches!(self, Self::SoftwareNv12Staging { .. })
    }

    /// Validates native handle invariants fail-closed before admitting into the GPU ring.
    pub fn validate(self) -> RenderResult<()> {
        let valid = match self {
            Self::VideoToolboxIoSurface {
                cv_pixel_buffer_ptr,
                iosurface_id,
                y_stride,
                uv_stride,
            } => cv_pixel_buffer_ptr != 0 && iosurface_id != 0 && y_stride != 0 && uv_stride != 0,
            Self::MediaFoundationDxgi {
                shared_handle,
                y_stride,
                uv_stride,
                ..
            } => shared_handle != 0 && y_stride != 0 && uv_stride != 0,
            Self::AMediaCodecHardwareBuffer {
                ahb_ptr,
                acquire_sync_fd,
                y_stride,
                uv_stride,
            } => ahb_ptr != 0 && acquire_sync_fd >= -1 && y_stride != 0 && uv_stride != 0,
            Self::VaApiDmaBuf {
                dma_buf_fd,
                y_stride,
                uv_stride,
                ..
            } => dma_buf_fd >= 0 && y_stride != 0 && uv_stride != 0,
            Self::WebCodecsVideoFrame { frame_id, .. } => frame_id != 0,
            Self::SoftwareNv12Staging { staging_id } => staging_id != 0,
        };
        if !valid {
            return Err(RenderError::InvalidArgument(format!(
                "invalid platform decode handle: {self:?}"
            )));
        }
        Ok(())
    }
}

/// Exact rational-time lookup key for a cached decoded frame.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FrameCacheKey {
    /// Clip identifier owning this decoded frame.
    pub clip_id: String,
    /// Rational presentation timestamp numerator (non-negative).
    pub pts_num: i64,
    /// Rational presentation timestamp denominator (strictly positive).
    pub pts_den: i64,
    /// Dual-tier partition (`Playback4k` or `ScrubProxy540p`).
    pub tier: FrameCacheTier,
}

impl FrameCacheKey {
    /// Creates and validates a rational-time frame cache key.
    pub fn new(
        clip_id: impl Into<String>,
        pts_num: i64,
        pts_den: i64,
        tier: FrameCacheTier,
    ) -> RenderResult<Self> {
        let clip_id = clip_id.into();
        if clip_id.trim().is_empty() {
            return Err(RenderError::InvalidArgument(
                "frame cache clip_id must not be empty".to_string(),
            ));
        }
        if pts_num < 0 || pts_den <= 0 {
            return Err(RenderError::InvalidArgument(format!(
                "invalid rational PTS {pts_num}/{pts_den}: requires pts_num >= 0 and pts_den > 0"
            )));
        }
        Ok(Self {
            clip_id,
            pts_num,
            pts_den,
            tier,
        })
    }
}

/// Scrubbing state chosen from real-time scrubber velocity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScrubMode {
    /// Normal or slow playback (`|velocity| <= 2.0x`): use 4K NV12 playback ring.
    RealtimePlayback4k,
    /// Rapid scrubber drag (`|velocity| > 2.0x`): cancel B/P decodes and serve 540p I-frames.
    FastScrubProxy540p,
}

/// Deterministic scrubber scheduling directive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScrubDecision {
    /// Active scrub mode.
    pub mode: ScrubMode,
    /// Preferred ring tier to query first.
    pub preferred_tier: FrameCacheTier,
    /// Whether pending 4K B/P-frame decodes should be canceled immediately.
    pub cancel_pending_bp_decodes: bool,
    /// Inclusive lower bound of the protected playback prefetch window (`playhead - 2`).
    pub protected_window_start: i64,
    /// Inclusive upper bound of the protected playback prefetch window (`playhead + 5`).
    pub protected_window_end: i64,
}

/// Evaluates bidirectional scrubber velocity into a deterministic cache/decode decision.
#[must_use]
pub fn evaluate_scrub_velocity(velocity_x: f32, playhead_frame: i64) -> ScrubDecision {
    let fast = !velocity_x.is_finite() || velocity_x.abs() > SCRUB_FAST_VELOCITY_THRESHOLD;
    ScrubDecision {
        mode: if fast {
            ScrubMode::FastScrubProxy540p
        } else {
            ScrubMode::RealtimePlayback4k
        },
        preferred_tier: if fast {
            FrameCacheTier::ScrubProxy540p
        } else {
            FrameCacheTier::Playback4k
        },
        cancel_pending_bp_decodes: fast,
        protected_window_start: playhead_frame.saturating_sub(2),
        protected_window_end: playhead_frame.saturating_add(5),
    }
}
