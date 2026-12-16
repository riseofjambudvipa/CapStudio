// SPDX-License-Identifier: Apache-2.0

//! 6-platform zero-copy hardware decode -> `wgpu` NV12 frame-cache bridge tying
//! [`Nv12FrameCacheRing`] to [`TargetPlatform`] import contracts and surface lifecycle events.

use capstudio_render::{
    CachedGpuFrame, EvictedGpuFrame, FrameAdmissionRequest, FrameCacheKey, FrameCacheStats,
    Nv12FrameCacheRing, PlatformDecodeHandle, ScrubDecision, evaluate_scrub_velocity,
};
use serde::{Deserialize, Serialize};

use crate::error::{BridgeError, BridgeResult};
use crate::platform_adapter::TargetPlatform;

/// Static 6-platform hardware decoder and zero-copy GPU import contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformFrameImportSpec {
    /// Target OS/runtime platform.
    pub platform: TargetPlatform,
    /// Native hardware decoder API.
    pub hardware_decoder: &'static str,
    /// Native GPU zero-copy import path into `wgpu 31`.
    pub gpu_import_path: &'static str,
    /// Synchronization and native handle release contract on LRU eviction.
    pub release_contract: &'static str,
}

const fn platform_name(platform: TargetPlatform) -> &'static str {
    match platform {
        TargetPlatform::MacOs => "macOS",
        TargetPlatform::Ios => "iOS",
        TargetPlatform::Windows => "Windows",
        TargetPlatform::Android => "Android",
        TargetPlatform::Linux => "Linux",
        TargetPlatform::Web => "Web",
    }
}

/// Returns the verified zero-copy decode -> `wgpu` import specification for a platform.
#[must_use]
pub const fn platform_frame_import_spec(platform: TargetPlatform) -> PlatformFrameImportSpec {
    match platform {
        TargetPlatform::MacOs | TargetPlatform::Ios => PlatformFrameImportSpec {
            platform,
            hardware_decoder: "VideoToolbox (VTDecompressionSession)",
            gpu_import_path: "Metal IOSurfaceRef (R8Unorm Y + Rg8Unorm UV)",
            release_contract: "CVPixelBufferRelease after wgpu::SubmissionIndex completion",
        },
        TargetPlatform::Windows => PlatformFrameImportSpec {
            platform,
            hardware_decoder: "Media Foundation (IMFDXGIDeviceManager + D3D11)",
            gpu_import_path: "D3D12 OpenSharedHandle (NV12 Y/UV subresource views)",
            release_contract: "ID3D12Fence wait then CloseHandle on eviction",
        },
        TargetPlatform::Android => PlatformFrameImportSpec {
            platform,
            hardware_decoder: "AMediaCodec -> AImageReader (USAGE_GPU_SAMPLED_IMAGE)",
            gpu_import_path: "Vulkan VK_ANDROID_external_memory_android_hardware_buffer",
            release_contract: "Acquire sync FD -> VkSemaphore; AImage_delete post-fence",
        },
        TargetPlatform::Linux => PlatformFrameImportSpec {
            platform,
            hardware_decoder: "VA-API (DRM_PRIME_2 DMA-BUF export)",
            gpu_import_path: "Vulkan VK_EXT_external_memory_dma_buf (EGL fallback)",
            release_contract: "vaSyncSurface / SYNC_IOC_WAIT; close(fd) + recycle VASurfaceID",
        },
        TargetPlatform::Web => PlatformFrameImportSpec {
            platform,
            hardware_decoder: "WebCodecs (web_sys::VideoDecoder)",
            gpu_import_path: "WebGPU GPUDevice::importExternalTexture (texture_external)",
            release_contract: "videoFrame.close() on LRU eviction",
        },
    }
}

/// Validates that a [`PlatformDecodeHandle`] is legal for the active [`TargetPlatform`].
///
/// [`PlatformDecodeHandle::SoftwareNv12Staging`] is permitted on every platform as the
/// deterministic headless/CI fallback.
pub fn validate_handle_for_platform(
    platform: TargetPlatform,
    handle: PlatformDecodeHandle,
) -> BridgeResult<()> {
    let compatible = matches!(
        (platform, handle),
        (_, PlatformDecodeHandle::SoftwareNv12Staging { .. })
            | (
                TargetPlatform::MacOs | TargetPlatform::Ios,
                PlatformDecodeHandle::VideoToolboxIoSurface { .. }
            )
            | (
                TargetPlatform::Windows,
                PlatformDecodeHandle::MediaFoundationDxgi { .. }
            )
            | (
                TargetPlatform::Android,
                PlatformDecodeHandle::AMediaCodecHardwareBuffer { .. }
            )
            | (
                TargetPlatform::Linux,
                PlatformDecodeHandle::VaApiDmaBuf { .. }
            )
            | (
                TargetPlatform::Web,
                PlatformDecodeHandle::WebCodecsVideoFrame { .. }
            )
    );
    if !compatible {
        return Err(BridgeError::PlatformComplianceFailed {
            platform: platform_name(platform),
            reason: format!("incompatible zero-copy decode handle {handle:?}"),
        });
    }
    Ok(())
}

/// Result of a scrubber lookup against [`FrameCacheBridgeSession`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScrubLookupOutcome {
    /// Deterministic scrub mode & prefetch window directive.
    pub decision: ScrubDecision,
    /// Whether the requested frame was served directly from the GPU ring.
    pub cache_hit: bool,
    /// Surface generation active for this lookup.
    pub generation: u64,
}

/// Platform-aware bridge wrapper around [`Nv12FrameCacheRing`] with lifecycle fencing.
#[derive(Debug, Clone)]
pub struct FrameCacheBridgeSession {
    platform: TargetPlatform,
    ring: Nv12FrameCacheRing,
    surface_paused: bool,
}

impl FrameCacheBridgeSession {
    /// Creates a new `128 MiB`-capped NV12 frame-cache bridge session for `platform`.
    #[must_use]
    pub fn new(platform: TargetPlatform) -> Self {
        Self {
            platform,
            ring: Nv12FrameCacheRing::new_dual_tier_128mib(),
            surface_paused: false,
        }
    }

    /// Returns the active target platform.
    #[must_use]
    pub const fn platform(&self) -> TargetPlatform {
        self.platform
    }

    /// Returns the static zero-copy import contract for this session's platform.
    #[must_use]
    pub const fn import_spec(&self) -> PlatformFrameImportSpec {
        platform_frame_import_spec(self.platform)
    }

    /// Returns `true` when GPU submissions are paused due to surface loss or backgrounding.
    #[must_use]
    pub const fn is_surface_paused(&self) -> bool {
        self.surface_paused
    }

    /// Admits a decoded frame after validating platform handle compatibility and surface state.
    pub fn admit_frame(
        &mut self,
        req: FrameAdmissionRequest,
        playhead_frame: i64,
    ) -> BridgeResult<Vec<EvictedGpuFrame>> {
        if self.surface_paused {
            return Err(BridgeError::InvalidSurfaceState {
                surface_id: 0,
                operation: "admit_frame",
                state: "Paused",
            });
        }
        validate_handle_for_platform(self.platform, req.handle)?;
        self.ring.admit(req, playhead_frame).map_err(|err| {
            BridgeError::PlatformComplianceFailed {
                platform: platform_name(self.platform),
                reason: err.to_string(),
            }
        })
    }

    /// Evaluates scrubber velocity and queries the preferred ring tier for `key`.
    pub fn scrub_lookup(
        &mut self,
        clip_id: &str,
        pts_num: i64,
        pts_den: i64,
        velocity_x: f32,
        playhead_frame: i64,
        submission_id: u64,
    ) -> BridgeResult<(ScrubLookupOutcome, Option<CachedGpuFrame>)> {
        if self.surface_paused {
            return Err(BridgeError::InvalidSurfaceState {
                surface_id: 0,
                operation: "scrub_lookup",
                state: "Paused",
            });
        }
        let decision = evaluate_scrub_velocity(velocity_x, playhead_frame);
        let key = FrameCacheKey::new(clip_id, pts_num, pts_den, decision.preferred_tier).map_err(
            |err| BridgeError::PlatformComplianceFailed {
                platform: platform_name(self.platform),
                reason: err.to_string(),
            },
        )?;
        let found = self.ring.lookup(&key, submission_id).cloned();
        let stats = self.ring.stats();
        Ok((
            ScrubLookupOutcome {
                decision,
                cache_hit: found.is_some(),
                generation: stats.current_generation,
            },
            found,
        ))
    }

    /// Marks a GPU submission complete and returns all fence-cleared handles ready for OS release.
    pub fn complete_gpu_submission(&mut self, submission_id: u64) -> Vec<EvictedGpuFrame> {
        self.ring.mark_gpu_submission_complete(submission_id)
    }

    /// Handles Android `SurfaceProducer` cleanup or iOS Metal background pause by bumping the
    /// generation fence, pausing new admits/samples, and draining stale handles safely.
    pub fn on_surface_cleanup_or_pause(&mut self) -> (u64, Vec<EvictedGpuFrame>) {
        self.surface_paused = true;
        self.ring.invalidate_generation()
    }

    /// Resumes GPU frame admission/sampling after surface recreation (`onSurfaceAvailable` / iOS foreground).
    pub fn on_surface_available(&mut self) -> u64 {
        self.surface_paused = false;
        self.ring.stats().current_generation
    }

    /// Returns the underlying ring telemetry snapshot.
    #[must_use]
    pub fn stats(&self) -> FrameCacheStats {
        self.ring.stats()
    }
}
