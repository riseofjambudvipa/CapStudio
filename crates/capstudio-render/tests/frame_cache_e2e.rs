// SPDX-License-Identifier: Apache-2.0

//! End-to-end integration tests for the dual-tier `<128 MiB` NV12 zero-copy 4K60 scrubbing
//! frame-cache ring, playback window protection, and generation-fenced eviction.

use capstudio_render::{
    COMBINED_DUAL_TIER_TARGET_BYTES, FRAME_CACHE_HARD_CAP_BYTES, FrameAdmissionRequest,
    FrameCacheKey, FrameCachePixelFormat, FrameCacheTier, Nv12FrameCacheRing,
    PLAYBACK_4K_MAX_SLOTS, PROXY_540P_NV12_FRAME_BYTES, PlatformDecodeHandle, RenderError,
    SCRUB_540P_MAX_SLOTS, ScrubMode, UHD_4K_NV12_FRAME_BYTES, evaluate_scrub_velocity,
};

fn vt_handle(id: u64) -> PlatformDecodeHandle {
    PlatformDecodeHandle::VideoToolboxIoSurface {
        cv_pixel_buffer_ptr: 0x1000 + id * 16,
        iosurface_id: (id as u32) + 1,
        y_stride: 3_840,
        uv_stride: 3_840,
    }
}

#[test]
fn dual_tier_4k_and_540p_ring_stays_under_128_mib_and_evicts_outside_playhead_window() {
    assert_eq!(UHD_4K_NV12_FRAME_BYTES, 12_441_600);
    assert_eq!(PROXY_540P_NV12_FRAME_BYTES, 777_600);
    assert_eq!(COMBINED_DUAL_TIER_TARGET_BYTES, 124_416_000);
    const { assert!(COMBINED_DUAL_TIER_TARGET_BYTES < FRAME_CACHE_HARD_CAP_BYTES); }

    let mut ring = Nv12FrameCacheRing::new_dual_tier_128mib();
    let playhead = 10_i64;

    // Fill all 32 540p GOP I-frame scrub slots (23.73 MiB).
    for i in 0..SCRUB_540P_MAX_SLOTS {
        let key = FrameCacheKey::new("clip_main", (i as i64) * 30, 60, FrameCacheTier::ScrubProxy540p)
            .expect("valid 540p key");
        let evicted = ring
            .admit(
                FrameAdmissionRequest {
                    key,
                    width: 960,
                    height: 540,
                    format: FrameCachePixelFormat::Nv12Biplanar8,
                    handle: PlatformDecodeHandle::SoftwareNv12Staging {
                        staging_id: (i as u64) + 1,
                    },
                    frame_index: (i as i64) * 30,
                    is_keyframe: true,
                    submission_id: 0,
                },
                playhead,
            )
            .expect("admit 540p frame");
        assert!(evicted.is_empty());
    }

    // Fill 8 active 4K NV12 playback slots (94.92 MiB): frames 5, 8..=14.
    // Frame 5 is outside [playhead - 2, playhead + 5] = [8, 15].
    let playback_frames = [5_i64, 8, 9, 10, 11, 12, 13, 14];
    assert_eq!(playback_frames.len(), PLAYBACK_4K_MAX_SLOTS);
    for (idx, &frame_no) in playback_frames.iter().enumerate() {
        let key = FrameCacheKey::new("clip_main", frame_no, 60, FrameCacheTier::Playback4k)
            .expect("valid 4k key");
        let evicted = ring
            .admit(
                FrameAdmissionRequest {
                    key,
                    width: 3_840,
                    height: 2_160,
                    format: FrameCachePixelFormat::Nv12Biplanar8,
                    handle: vt_handle((idx as u64) + 1),
                    frame_index: frame_no,
                    is_keyframe: frame_no == 5,
                    submission_id: 0,
                },
                playhead,
            )
            .expect("admit 4k frame");
        assert!(evicted.is_empty());
    }

    let stats = ring.stats();
    assert_eq!(stats.playback_4k_slots, 8);
    assert_eq!(stats.scrub_540p_slots, 32);
    assert_eq!(stats.active_bytes, COMBINED_DUAL_TIER_TARGET_BYTES);
    assert!(stats.active_bytes <= FRAME_CACHE_HARD_CAP_BYTES);

    // Admitting a 9th 4K frame (frame 15 inside window) must evict frame 5 (outside [8, 15]).
    let key15 = FrameCacheKey::new("clip_main", 15, 60, FrameCacheTier::Playback4k).expect("key 15");
    let evicted = ring
        .admit(
            FrameAdmissionRequest {
                key: key15.clone(),
                width: 3_840,
                height: 2_160,
                format: FrameCachePixelFormat::Nv12Biplanar8,
                handle: vt_handle(99),
                frame_index: 15,
                is_keyframe: false,
                submission_id: 0,
            },
            playhead,
        )
        .expect("admit 9th 4k frame");
    assert_eq!(evicted.len(), 1);
    assert_eq!(evicted[0].key.pts_num, 5);
    assert_eq!(ring.stats().playback_4k_slots, 8);
    assert!(ring.lookup(&key15, 1).is_some());
}

#[test]
fn generation_fenced_eviction_defers_os_handle_release_until_gpu_submission_completes() {
    let mut ring =
        Nv12FrameCacheRing::with_limits(FRAME_CACHE_HARD_CAP_BYTES, 1, 1).expect("1-slot ring");
    let key1 = FrameCacheKey::new("clip_a", 1, 60, FrameCacheTier::Playback4k).expect("k1");
    let key2 = FrameCacheKey::new("clip_a", 2, 60, FrameCacheTier::Playback4k).expect("k2");

    ring.admit(
        FrameAdmissionRequest {
            key: key1.clone(),
            width: 3_840,
            height: 2_160,
            format: FrameCachePixelFormat::Nv12Biplanar8,
            handle: PlatformDecodeHandle::VaApiDmaBuf {
                dma_buf_fd: 17,
                va_surface_id: 3,
                drm_modifier: 0,
                y_stride: 3_840,
                uv_stride: 3_840,
            },
            frame_index: 1,
            is_keyframe: true,
            submission_id: 42,
        },
        1,
    )
    .expect("admit k1");

    // Evict k1 while submission 42 is still in-flight on the GPU.
    let immediate = ring
        .admit(
            FrameAdmissionRequest {
                key: key2.clone(),
                width: 3_840,
                height: 2_160,
                format: FrameCachePixelFormat::Nv12Biplanar8,
                handle: PlatformDecodeHandle::VaApiDmaBuf {
                    dma_buf_fd: 18,
                    va_surface_id: 4,
                    drm_modifier: 0,
                    y_stride: 3_840,
                    uv_stride: 3_840,
                },
                frame_index: 2,
                is_keyframe: false,
                submission_id: 45,
            },
            2,
        )
        .expect("admit k2");
    assert!(immediate.is_empty(), "in-flight GPU handle must not be released early");
    assert_eq!(ring.stats().pending_release_count, 1);

    // Completing submission 41 is still too early.
    assert!(ring.mark_gpu_submission_complete(41).is_empty());
    assert_eq!(ring.stats().pending_release_count, 1);

    // Completing submission 42 releases k1 safely.
    let released = ring.mark_gpu_submission_complete(42);
    assert_eq!(released.len(), 1);
    assert_eq!(released[0].key, key1);
    assert_eq!(ring.stats().pending_release_count, 0);

    // Generation invalidation drains k2 into pending until submission 45 completes.
    let (new_gen, ready_on_inv) = ring.invalidate_generation();
    assert_eq!(new_gen, 2);
    assert!(ready_on_inv.is_empty());
    assert_eq!(ring.stats().pending_release_count, 1);
    assert_eq!(ring.mark_gpu_submission_complete(45).len(), 1);
}

#[test]
fn scrub_velocity_state_machine_and_fail_closed_negative_guards_work() {
    let fast = evaluate_scrub_velocity(3.5, 120);
    assert_eq!(fast.mode, ScrubMode::FastScrubProxy540p);
    assert_eq!(fast.preferred_tier, FrameCacheTier::ScrubProxy540p);
    assert!(fast.cancel_pending_bp_decodes);
    assert_eq!(fast.protected_window_start, 118);
    assert_eq!(fast.protected_window_end, 125);

    let normal = evaluate_scrub_velocity(-1.0, 120);
    assert_eq!(normal.mode, ScrubMode::RealtimePlayback4k);
    assert_eq!(normal.preferred_tier, FrameCacheTier::Playback4k);
    assert!(!normal.cancel_pending_bp_decodes);

    // Negative guards: odd NV12 dimensions, invalid PTS, null OS handles, and oversized cap.
    assert!(matches!(
        FrameCachePixelFormat::Nv12Biplanar8.frame_bytes(1921, 1080),
        Err(RenderError::InvalidDimensions { .. })
    ));
    assert!(matches!(
        FrameCacheKey::new("clip", 10, 0, FrameCacheTier::Playback4k),
        Err(RenderError::InvalidArgument(_))
    ));
    assert!(matches!(
        PlatformDecodeHandle::VaApiDmaBuf {
            dma_buf_fd: -1,
            va_surface_id: 1,
            drm_modifier: 0,
            y_stride: 1920,
            uv_stride: 1920,
        }
        .validate(),
        Err(RenderError::InvalidArgument(_))
    ));
    assert!(matches!(
        Nv12FrameCacheRing::with_limits(FRAME_CACHE_HARD_CAP_BYTES + 1, 8, 32),
        Err(RenderError::BudgetExceeded { .. })
    ));
}
