// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for M21.4 Magnetic Timeline Ripple, Roll, Slip, and Slide
//! trim operations over exact `RationalTime`.

use capstudio_api::RationalTime;
use capstudio_timeline::{
    apply_trim_operation, TrimClip, TrimConfig, TrimEdge, TrimError, TrimOperation,
    DEFAULT_AUDIO_XFADE_MS,
};

fn ntsc_frames(frames: i64, fps_num: i64) -> RationalTime {
    RationalTime::from_frames(frames, fps_num, 1_001).expect("valid NTSC RationalTime")
}

fn make_clip(
    id: &str,
    track_id: &str,
    start: RationalTime,
    source_in: RationalTime,
    duration: RationalTime,
    media_duration: RationalTime,
    flags: (bool, bool),
) -> TrimClip {
    TrimClip {
        id: id.to_string(),
        track_id: track_id.to_string(),
        start,
        source_in,
        duration,
        media_duration,
        has_audio: flags.0,
        sync_locked: flags.1,
    }
}

#[test]
fn ripple_out_and_in_with_sync_lock_and_ntsc_zero_drift() {
    let fps = 24_000;
    let clips = vec![
        make_clip(
            "v1_a",
            "V1",
            ntsc_frames(0, fps),
            ntsc_frames(24, fps),
            ntsc_frames(100, fps),
            ntsc_frames(200, fps),
            (true, true),
        ),
        make_clip(
            "v1_b",
            "V1",
            ntsc_frames(100, fps),
            ntsc_frames(10, fps),
            ntsc_frames(80, fps),
            ntsc_frames(150, fps),
            (true, true),
        ),
        make_clip(
            "a1_sync",
            "A1",
            ntsc_frames(100, fps),
            ntsc_frames(0, fps),
            ntsc_frames(80, fps),
            ntsc_frames(120, fps),
            (true, true),
        ),
        make_clip(
            "v2_free",
            "V2",
            ntsc_frames(100, fps),
            ntsc_frames(0, fps),
            ntsc_frames(50, fps),
            ntsc_frames(100, fps),
            (false, false),
        ),
    ];

    let config = TrimConfig {
        min_clip_duration: ntsc_frames(1, fps),
        clamp_to_handles: true,
        default_audio_xfade_ms: DEFAULT_AUDIO_XFADE_MS,
    };

    // Ripple Out +20 frames with sync_lock enabled
    let res = apply_trim_operation(
        &clips,
        &TrimOperation::Ripple {
            clip_id: "v1_a".into(),
            edge: TrimEdge::Out,
            delta: ntsc_frames(20, fps),
            sync_lock: true,
        },
        &config,
    )
    .expect("ripple out succeeds");

    assert!(!res.clamped);
    assert!(res.no_overlap);
    assert!(res.source_bounds_ok);
    assert!(!res.total_duration_preserved);
    assert_eq!(res.applied_delta, ntsc_frames(20, fps));
    assert_eq!(res.clips[0].duration, ntsc_frames(120, fps));
    assert_eq!(res.clips[1].start, ntsc_frames(120, fps));
    assert_eq!(res.clips[2].start, ntsc_frames(120, fps));
    // Unlocked track V2 stays at frame 100
    assert_eq!(res.clips[3].start, ntsc_frames(100, fps));
    assert_eq!(res.timeline_duration_before, ntsc_frames(180, fps));
    assert_eq!(res.timeline_duration_after, ntsc_frames(200, fps));
    assert_eq!(res.audio_xfade_ms, DEFAULT_AUDIO_XFADE_MS);
    assert_eq!(res.audio_xfade_hints.len(), 1);
    assert_eq!(res.audio_xfade_hints[0].reason, "ripple_edit_boundary");
    assert_eq!(res.audio_xfade_hints[0].edit_point, ntsc_frames(120, fps));

    // Ripple In +15 frames on v1_a with sync_lock=false (trims head, pulls V1 downstream left)
    let res_in = apply_trim_operation(
        &res.clips,
        &TrimOperation::Ripple {
            clip_id: "v1_a".into(),
            edge: TrimEdge::In,
            delta: ntsc_frames(15, fps),
            sync_lock: false,
        },
        &config,
    )
    .expect("ripple in succeeds");

    assert_eq!(res_in.clips[0].start, ntsc_frames(0, fps));
    assert_eq!(res_in.clips[0].source_in, ntsc_frames(39, fps));
    assert_eq!(res_in.clips[0].duration, ntsc_frames(105, fps));
    assert_eq!(res_in.clips[1].start, ntsc_frames(105, fps));
    // sync_lock=false so a1_sync remains at 120
    assert_eq!(res_in.clips[2].start, ntsc_frames(120, fps));
}

#[test]
fn roll_moves_shared_boundary_preserves_total_duration_and_clamps_handles() {
    let fps = 30_000;
    let clips = vec![
        make_clip(
            "left",
            "V1",
            ntsc_frames(0, fps),
            ntsc_frames(30, fps),
            ntsc_frames(100, fps),
            ntsc_frames(150, fps), // tail handle = 20 frames
            (true, true),
        ),
        make_clip(
            "right",
            "V1",
            ntsc_frames(100, fps),
            ntsc_frames(15, fps), // head handle = 15 frames
            ntsc_frames(100, fps),
            ntsc_frames(180, fps),
            (true, true),
        ),
    ];

    let clamped_cfg = TrimConfig {
        min_clip_duration: ntsc_frames(5, fps),
        clamp_to_handles: true,
        default_audio_xfade_ms: 8.0,
    };

    // Request +40 frames -> clamped to left tail handle (+20 frames)
    let res = apply_trim_operation(
        &clips,
        &TrimOperation::Roll {
            left_clip_id: "left".into(),
            right_clip_id: "right".into(),
            delta: ntsc_frames(40, fps),
        },
        &clamped_cfg,
    )
    .expect("clamped roll succeeds");

    assert!(res.clamped);
    assert!(res.no_overlap);
    assert!(res.total_duration_preserved);
    assert!(res.source_bounds_ok);
    assert_eq!(res.applied_delta, ntsc_frames(20, fps));
    assert_eq!(res.clips[0].duration, ntsc_frames(120, fps));
    assert_eq!(res.clips[1].start, ntsc_frames(120, fps));
    assert_eq!(res.clips[1].source_in, ntsc_frames(35, fps));
    assert_eq!(res.clips[1].duration, ntsc_frames(80, fps));
    assert_eq!(res.timeline_duration_before, ntsc_frames(200, fps));
    assert_eq!(res.timeline_duration_after, ntsc_frames(200, fps));
    assert_eq!(res.audio_xfade_ms, 8.0);
    assert_eq!(res.audio_xfade_hints[0].reason, "roll_edit_boundary");

    // Request -30 frames with clamp_to_handles=false -> fails closed on right head handle (15)
    let strict_cfg = TrimConfig {
        clamp_to_handles: false,
        ..clamped_cfg
    };
    let err = apply_trim_operation(
        &clips,
        &TrimOperation::Roll {
            left_clip_id: "left".into(),
            right_clip_id: "right".into(),
            delta: ntsc_frames(-30, fps),
        },
        &strict_cfg,
    )
    .expect_err("strict roll beyond handle must fail");
    assert!(matches!(err, TrimError::InvalidHandleBounds { .. }));
}

#[test]
fn slip_shifts_source_in_within_handles_keeping_timeline_bounds_fixed() {
    let fps = 30_000;
    let clips = vec![make_clip(
        "solo",
        "V1",
        ntsc_frames(60, fps),
        ntsc_frames(40, fps),
        ntsc_frames(100, fps),
        ntsc_frames(200, fps), // head=40, tail=60
        (true, true),
    )];

    let cfg = TrimConfig {
        min_clip_duration: ntsc_frames(1, fps),
        clamp_to_handles: true,
        default_audio_xfade_ms: 4.0,
    };

    // Slip forward +25 frames
    let res = apply_trim_operation(
        &clips,
        &TrimOperation::Slip {
            clip_id: "solo".into(),
            delta: ntsc_frames(25, fps),
        },
        &cfg,
    )
    .expect("slip succeeds");

    assert!(!res.clamped);
    assert!(res.total_duration_preserved);
    assert!(res.shifted_clip_ids.is_empty());
    assert_eq!(res.clips[0].start, ntsc_frames(60, fps));
    assert_eq!(res.clips[0].duration, ntsc_frames(100, fps));
    assert_eq!(res.clips[0].source_in, ntsc_frames(65, fps));
    assert_eq!(res.audio_xfade_hints.len(), 2);
    assert_eq!(res.audio_xfade_hints[0].reason, "slip_in_boundary");
    assert_eq!(res.audio_xfade_hints[1].reason, "slip_out_boundary");

    // Slip backward -100 frames -> clamped to -40 (source_in = 0)
    let res_clamp = apply_trim_operation(
        &clips,
        &TrimOperation::Slip {
            clip_id: "solo".into(),
            delta: ntsc_frames(-100, fps),
        },
        &cfg,
    )
    .expect("clamped backward slip succeeds");
    assert!(res_clamp.clamped);
    assert_eq!(res_clamp.applied_delta, ntsc_frames(-40, fps));
    assert_eq!(res_clamp.clips[0].source_in, RationalTime::ZERO);
}

#[test]
fn slide_moves_clip_adjusting_both_neighbors_and_preserving_duration() {
    let fps = 60_000;
    let clips = vec![
        make_clip(
            "a",
            "V1",
            ntsc_frames(0, fps),
            ntsc_frames(10, fps),
            ntsc_frames(120, fps),
            ntsc_frames(200, fps), // tail=70
            (true, true),
        ),
        make_clip(
            "b",
            "V1",
            ntsc_frames(120, fps),
            ntsc_frames(50, fps),
            ntsc_frames(60, fps),
            ntsc_frames(150, fps),
            (true, true),
        ),
        make_clip(
            "c",
            "V1",
            ntsc_frames(180, fps),
            ntsc_frames(40, fps), // head=40
            ntsc_frames(120, fps),
            ntsc_frames(240, fps),
            (true, true),
        ),
    ];

    let cfg = TrimConfig {
        min_clip_duration: ntsc_frames(10, fps),
        clamp_to_handles: true,
        default_audio_xfade_ms: 6.0,
    };

    // Slide B right by +30 frames
    let res = apply_trim_operation(
        &clips,
        &TrimOperation::Slide {
            clip_id: "b".into(),
            delta: ntsc_frames(30, fps),
        },
        &cfg,
    )
    .expect("slide right succeeds");

    assert!(!res.clamped);
    assert!(res.no_overlap);
    assert!(res.total_duration_preserved);
    assert!(res.source_bounds_ok);
    assert_eq!(res.clips[0].duration, ntsc_frames(150, fps));
    assert_eq!(res.clips[1].start, ntsc_frames(150, fps));
    assert_eq!(res.clips[1].source_in, ntsc_frames(50, fps)); // unchanged
    assert_eq!(res.clips[1].duration, ntsc_frames(60, fps)); // unchanged
    assert_eq!(res.clips[2].start, ntsc_frames(210, fps));
    assert_eq!(res.clips[2].source_in, ntsc_frames(70, fps));
    assert_eq!(res.clips[2].duration, ntsc_frames(90, fps));
    assert_eq!(res.audio_xfade_hints.len(), 2);
    assert_eq!(res.audio_xfade_hints[0].reason, "slide_left_boundary");
    assert_eq!(res.audio_xfade_hints[1].reason, "slide_right_boundary");

    // Sliding an outer clip without a left neighbor fails closed
    let missing_left = apply_trim_operation(
        &clips,
        &TrimOperation::Slide {
            clip_id: "a".into(),
            delta: ntsc_frames(5, fps),
        },
        &cfg,
    )
    .expect_err("slide without left neighbor must fail");
    assert!(matches!(
        missing_left,
        TrimError::AdjacentClipMissing { side, .. } if side == "left"
    ));
}

#[test]
fn fail_closed_rejects_overlaps_invalid_clips_bad_config_and_sync_lock_collision() {
    let fps = 30_000;
    let valid_clip = make_clip(
        "c1",
        "V1",
        ntsc_frames(0, fps),
        ntsc_frames(0, fps),
        ntsc_frames(60, fps),
        ntsc_frames(120, fps),
        (false, true),
    );

    // Invalid config: NaN xfade
    let bad_cfg = TrimConfig {
        default_audio_xfade_ms: f64::NAN,
        ..TrimConfig::default()
    };
    assert!(matches!(
        apply_trim_operation(
            std::slice::from_ref(&valid_clip),
            &TrimOperation::Slip {
                clip_id: "c1".into(),
                delta: RationalTime::ZERO,
            },
            &bad_cfg,
        ),
        Err(TrimError::InvalidConfig { .. })
    ));

    // Pre-existing overlap on V1
    let overlapping = vec![
        valid_clip.clone(),
        make_clip(
            "c2",
            "V1",
            ntsc_frames(50, fps),
            ntsc_frames(0, fps),
            ntsc_frames(60, fps),
            ntsc_frames(120, fps),
            (false, true),
        ),
    ];
    assert!(matches!(
        apply_trim_operation(
            &overlapping,
            &TrimOperation::Slip {
                clip_id: "c1".into(),
                delta: RationalTime::ZERO,
            },
            &TrimConfig::default(),
        ),
        Err(TrimError::OverlapDetected { .. })
    ));

    // Sync-lock collision: A1 has an earlier clip [0..90) and a sync-locked clip [100..150);
    // rippling V1_a [0..100) by -20 frames pulls A1_later to 80, colliding with A1_early!
    let sync_collision = vec![
        make_clip(
            "v1_a",
            "V1",
            ntsc_frames(0, fps),
            ntsc_frames(0, fps),
            ntsc_frames(100, fps),
            ntsc_frames(120, fps),
            (false, true),
        ),
        make_clip(
            "a1_early",
            "A1",
            ntsc_frames(0, fps),
            ntsc_frames(0, fps),
            ntsc_frames(90, fps),
            ntsc_frames(120, fps),
            (true, true),
        ),
        make_clip(
            "a1_later",
            "A1",
            ntsc_frames(100, fps),
            ntsc_frames(0, fps),
            ntsc_frames(50, fps),
            ntsc_frames(120, fps),
            (true, true),
        ),
    ];
    let err = apply_trim_operation(
        &sync_collision,
        &TrimOperation::Ripple {
            clip_id: "v1_a".into(),
            edge: TrimEdge::Out,
            delta: ntsc_frames(-20, fps),
            sync_lock: true,
        },
        &TrimConfig::default(),
    )
    .expect_err("sync-lock collision on A1 must fail closed");
    assert!(matches!(
        err,
        TrimError::OverlapDetected { track_id, .. } if track_id == "A1"
    ));
}
