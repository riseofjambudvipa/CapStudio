// SPDX-License-Identifier: Apache-2.0

//! End-to-end integration tests for the 6-platform zero-copy NV12 frame-cache bridge.

use capstudio_bridge::{
    BridgeError, FrameCacheBridgeSession, TargetPlatform, platform_frame_import_spec,
};
use capstudio_render::{
    FrameAdmissionRequest, FrameCacheKey, FrameCachePixelFormat, FrameCacheTier,
    PlatformDecodeHandle, ScrubMode,
};

#[test]
fn all_six_platforms_expose_zero_copy_import_specs_and_accept_native_handles() {
    let cases = [
        (
            TargetPlatform::MacOs,
            "VideoToolbox",
            PlatformDecodeHandle::VideoToolboxIoSurface {
                cv_pixel_buffer_ptr: 0xAA01,
                iosurface_id: 7,
                y_stride: 3_840,
                uv_stride: 3_840,
            },
        ),
        (
            TargetPlatform::Ios,
            "VideoToolbox",
            PlatformDecodeHandle::VideoToolboxIoSurface {
                cv_pixel_buffer_ptr: 0xAA02,
                iosurface_id: 8,
                y_stride: 3_840,
                uv_stride: 3_840,
            },
        ),
        (
            TargetPlatform::Windows,
            "Media Foundation",
            PlatformDecodeHandle::MediaFoundationDxgi {
                shared_handle: 0xBB01,
                fence_value: 1,
                y_stride: 3_840,
                uv_stride: 3_840,
            },
        ),
        (
            TargetPlatform::Android,
            "AMediaCodec",
            PlatformDecodeHandle::AMediaCodecHardwareBuffer {
                ahb_ptr: 0xCC01,
                acquire_sync_fd: -1,
                y_stride: 3_840,
                uv_stride: 3_840,
            },
        ),
        (
            TargetPlatform::Linux,
            "VA-API",
            PlatformDecodeHandle::VaApiDmaBuf {
                dma_buf_fd: 21,
                va_surface_id: 9,
                drm_modifier: 0,
                y_stride: 3_840,
                uv_stride: 3_840,
            },
        ),
        (
            TargetPlatform::Web,
            "WebCodecs",
            PlatformDecodeHandle::WebCodecsVideoFrame {
                frame_id: 77,
                timestamp_us: 16_667,
            },
        ),
    ];

    for (platform, expected_decoder, handle) in cases {
        let spec = platform_frame_import_spec(platform);
        assert!(spec.hardware_decoder.contains(expected_decoder));
        assert!(handle.is_zero_copy());

        let mut session = FrameCacheBridgeSession::new(platform);
        let key = FrameCacheKey::new("clip_4k", 1, 60, FrameCacheTier::Playback4k).expect("key");
        let evicted = session
            .admit_frame(
                FrameAdmissionRequest {
                    key,
                    width: 3_840,
                    height: 2_160,
                    format: FrameCachePixelFormat::Nv12Biplanar8,
                    handle,
                    frame_index: 1,
                    is_keyframe: true,
                    submission_id: 1,
                },
                1,
            )
            .expect("native handle admitted");
        assert!(evicted.is_empty());

        let (outcome, frame) = session
            .scrub_lookup("clip_4k", 1, 60, 1.0, 1, 2)
            .expect("lookup succeeds");
        assert!(outcome.cache_hit);
        assert_eq!(outcome.decision.mode, ScrubMode::RealtimePlayback4k);
        assert_eq!(frame.expect("frame present").handle, handle);
    }
}

#[test]
fn cross_platform_handle_mismatch_and_surface_pause_fail_closed() {
    let mut session = FrameCacheBridgeSession::new(TargetPlatform::Android);

    // Linux VA-API DMA-BUF handle must be rejected on Android.
    let wrong_handle = PlatformDecodeHandle::VaApiDmaBuf {
        dma_buf_fd: 9,
        va_surface_id: 2,
        drm_modifier: 0,
        y_stride: 960,
        uv_stride: 960,
    };
    let key = FrameCacheKey::new("clip_p", 0, 60, FrameCacheTier::ScrubProxy540p).expect("key");
    let err = session.admit_frame(
        FrameAdmissionRequest {
            key: key.clone(),
            width: 960,
            height: 540,
            format: FrameCachePixelFormat::Nv12Biplanar8,
            handle: wrong_handle,
            frame_index: 0,
            is_keyframe: true,
            submission_id: 10,
        },
        0,
    );
    assert!(matches!(err, Err(BridgeError::PlatformComplianceFailed { .. })));

    // Software fallback is allowed on Android; fast scrub (>2x) hits 540p tier.
    session
        .admit_frame(
            FrameAdmissionRequest {
                key: key.clone(),
                width: 960,
                height: 540,
                format: FrameCachePixelFormat::Nv12Biplanar8,
                handle: PlatformDecodeHandle::SoftwareNv12Staging { staging_id: 5 },
                frame_index: 0,
                is_keyframe: true,
                submission_id: 10,
            },
            0,
        )
        .expect("software fallback admitted");

    let (fast_out, _) = session
        .scrub_lookup("clip_p", 0, 60, 4.0, 0, 12)
        .expect("fast scrub hit");
    assert!(fast_out.cache_hit);
    assert_eq!(fast_out.decision.mode, ScrubMode::FastScrubProxy540p);

    // Surface cleanup bumps generation, pauses admits/samples, and fence-defers until sub 12 finishes.
    let (gen_after, immediate) = session.on_surface_cleanup_or_pause();
    assert_eq!(gen_after, 2);
    assert!(immediate.is_empty());
    assert!(session.is_surface_paused());
    assert!(session.scrub_lookup("clip_p", 0, 60, 1.0, 0, 13).is_err());

    let released = session.complete_gpu_submission(12);
    assert_eq!(released.len(), 1);
    assert_eq!(session.on_surface_available(), 2);
    assert!(!session.is_surface_paused());
}
