// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Multi-Cam Audio-Sync & Podcast Auto-Director E2E Tests
// Module:      crates/capstudio-timeline/tests/multicam_e2e.rs
// Purpose:     End-to-end positive and negative verification of audio envelope
//              cross-correlation sync, podcast auto-director cut planning,
//              contiguous coverage invariants, and TimelineEngine Undo/Redo.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

use capstudio_api::{CommandBus, RationalTime, TimelineCommand, Track, TrackKind};
use capstudio_timeline::{
    build_multicam_timeline_commands, estimate_audio_sync_offset_ms, plan_multicam_cuts,
    CameraAngle, MulticamDirectorConfig, MulticamError, MulticamPlan, SpeakerActivitySegment,
    TimelineEngine,
};

fn podcast_angles() -> Vec<CameraAngle> {
    vec![
        CameraAngle {
            angle_id: "cam_host".into(),
            label: "Host Close-Up".into(),
            media_uri: "media://podcast/host.mp4".into(),
            speaker_id: Some("host".into()),
            is_wide_shot: false,
            sync_offset_ms: 0,
        },
        CameraAngle {
            angle_id: "cam_guest".into(),
            label: "Guest Close-Up".into(),
            media_uri: "media://podcast/guest.mp4".into(),
            speaker_id: Some("guest".into()),
            is_wide_shot: false,
            sync_offset_ms: 200,
        },
        CameraAngle {
            angle_id: "cam_wide".into(),
            label: "Wide Two-Shot".into(),
            media_uri: "media://podcast/wide.mp4".into(),
            speaker_id: None,
            is_wide_shot: true,
            sync_offset_ms: -100,
        },
    ]
}

fn synthetic_envelope(len: usize) -> Vec<f32> {
    let mut env = vec![0.02_f32; len];
    // Distinct multi-peak clap & speech pattern for unambiguous correlation.
    for &(idx, amp) in &[
        (20usize, 0.95_f32),
        (21, 0.60),
        (22, 0.25),
        (40, 0.70),
        (41, 0.85),
        (42, 0.40),
        (65, 1.00),
        (66, 0.50),
    ] {
        if idx < len {
            env[idx] = amp;
        }
    }
    env
}

fn shift_envelope(src: &[f32], shift_frames: isize) -> Vec<f32> {
    let mut out = vec![0.02_f32; src.len()];
    for (i, &val) in src.iter().enumerate() {
        let dst = i as isize + shift_frames;
        if dst >= 0 && (dst as usize) < out.len() {
            out[dst as usize] = val;
        }
    }
    out
}

#[test]
fn cross_correlation_recovers_positive_and_negative_sync_lags() {
    let reference = synthetic_envelope(120);
    let frame_ms = 20_u32;

    // Target delayed by +7 frames (+140 ms).
    let delayed = shift_envelope(&reference, 7);
    let (pos_offset_ms, pos_score) =
        estimate_audio_sync_offset_ms(&reference, &delayed, frame_ms, 20).unwrap();
    assert_eq!(pos_offset_ms, 140);
    assert!(pos_score > 0.99, "expected high correlation, got {pos_score}");

    // Target advanced by -5 frames (-100 ms).
    let advanced = shift_envelope(&reference, -5);
    let (neg_offset_ms, neg_score) =
        estimate_audio_sync_offset_ms(&reference, &advanced, frame_ms, 20).unwrap();
    assert_eq!(neg_offset_ms, -100);
    assert!(neg_score > 0.99, "expected high correlation, got {neg_score}");

    // Zero lag identity check.
    let (zero_offset_ms, zero_score) =
        estimate_audio_sync_offset_ms(&reference, &reference, frame_ms, 20).unwrap();
    assert_eq!(zero_offset_ms, 0);
    assert!(zero_score > 0.999);
}

#[test]
fn podcast_auto_director_switches_speakers_handles_overlap_and_filters_short_interruptions() {
    let angles = podcast_angles();
    let cfg = MulticamDirectorConfig::default();
    let total_ms = 14_000_u64;

    // 0..3000: host solo
    // 3000..3500: brief guest interruption (500ms < 1500ms min_shot_duration -> filtered out)
    // 3500..6000: host continues
    // 6000..8500: host + guest overlap (2500ms -> wide shot)
    // 8500..12000: guest solo (3500ms -> guest camera)
    // 12000..14000: silence (2000ms -> wide shot)
    let segments = vec![
        SpeakerActivitySegment {
            speaker_id: "host".into(),
            start_ms: 0,
            end_ms: 3_000,
            energy_db: -14.0,
        },
        SpeakerActivitySegment {
            speaker_id: "guest".into(),
            start_ms: 3_000,
            end_ms: 3_500,
            energy_db: -16.0,
        },
        SpeakerActivitySegment {
            speaker_id: "host".into(),
            start_ms: 3_500,
            end_ms: 8_500,
            energy_db: -13.5,
        },
        SpeakerActivitySegment {
            speaker_id: "guest".into(),
            start_ms: 6_000,
            end_ms: 12_000,
            energy_db: -15.0,
        },
    ];

    let plan = plan_multicam_cuts(&angles, &segments, total_ms, &cfg).unwrap();
    assert_eq!(plan.total_duration_ms, total_ms);
    assert_eq!(plan.cuts.len(), 4);

    // 1. Host holds continuously across the filtered 500ms interruption (0..6000).
    assert_eq!(plan.cuts[0].angle_id, "cam_host");
    assert_eq!((plan.cuts[0].start_ms, plan.cuts[0].end_ms), (0, 6_000));

    // 2. Overlap routes to wide shot (6000..8500).
    assert_eq!(plan.cuts[1].angle_id, "cam_wide");
    assert_eq!((plan.cuts[1].start_ms, plan.cuts[1].end_ms), (6_000, 8_500));

    // 3. Guest solo routes to guest angle (8500..12000).
    assert_eq!(plan.cuts[2].angle_id, "cam_guest");
    assert_eq!(
        (plan.cuts[2].start_ms, plan.cuts[2].end_ms),
        (8_500, 12_000)
    );

    // 4. Trailing silence routes to wide shot (12000..14000).
    assert_eq!(plan.cuts[3].angle_id, "cam_wide");
    assert_eq!(
        (plan.cuts[3].start_ms, plan.cuts[3].end_ms),
        (12_000, 14_000)
    );

    // Verify contiguous 0..total_ms coverage with no gaps, overlaps, or adjacent duplicates.
    assert_eq!(plan.cuts.first().unwrap().start_ms, 0);
    assert_eq!(plan.cuts.last().unwrap().end_ms, total_ms);
    for pair in plan.cuts.windows(2) {
        assert_eq!(pair[0].end_ms, pair[1].start_ms);
        assert_ne!(pair[0].angle_id, pair[1].angle_id);
    }

    // Verify usage totals sum to total_duration_ms.
    let usage_sum: u64 = plan.angle_usage_ms.iter().map(|(_, ms)| *ms).sum();
    assert_eq!(usage_sum, total_ms);

    // Verify serde JSON roundtrip of MulticamPlan.
    let json = serde_json::to_string(&plan).unwrap();
    let decoded: MulticamPlan = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, plan);
}

#[test]
fn multicam_timeline_commands_execute_with_atomic_undo_redo_roundtrip() {
    let angles = podcast_angles();
    let cfg = MulticamDirectorConfig::default();
    let segments = vec![
        SpeakerActivitySegment {
            speaker_id: "host".into(),
            start_ms: 0,
            end_ms: 3_000,
            energy_db: -14.0,
        },
        SpeakerActivitySegment {
            speaker_id: "guest".into(),
            start_ms: 3_000,
            end_ms: 6_000,
            energy_db: -15.0,
        },
        SpeakerActivitySegment {
            speaker_id: "host".into(),
            start_ms: 6_000,
            end_ms: 9_000,
            energy_db: -14.0,
        },
        SpeakerActivitySegment {
            speaker_id: "guest".into(),
            start_ms: 6_000,
            end_ms: 9_000,
            energy_db: -14.5,
        },
    ];

    let plan = plan_multicam_cuts(&angles, &segments, 9_000, &cfg).unwrap();
    assert_eq!(plan.cuts.len(), 3);

    let cmds =
        build_multicam_timeline_commands("v_main", &plan, &angles, cfg.fps_num, cfg.fps_den)
            .unwrap();
    assert_eq!(cmds.len(), plan.cuts.len() + 2);

    let mut engine = TimelineEngine::new();
    engine
        .execute(TimelineCommand::AddTrack(Track {
            id: "v_main".into(),
            name: "Multicam Program".into(),
            kind: TrackKind::Video,
        }))
        .unwrap();

    for cmd in cmds {
        engine.execute(cmd).unwrap();
    }

    let snap_after = engine.snapshot().clone();
    assert_eq!(snap_after.clips.len(), 3);

    // Guest angle has +200ms sync_offset_ms; cut starts at 3000ms -> source_in = 3.2s (96/30).
    let guest_clip = &snap_after.clips["mc_v_main_0001"];
    assert_eq!(guest_clip.asset_ref, "media://podcast/guest.mp4");
    assert_eq!(guest_clip.start, RationalTime::new(3, 1).unwrap());
    assert_eq!(guest_clip.duration, RationalTime::new(3, 1).unwrap());
    assert_eq!(guest_clip.source_in, RationalTime::from_frames(96, 30, 1).unwrap());

    // Wide angle has -100ms sync_offset_ms; cut starts at 6000ms -> source_in = 5.9s (177/30).
    let wide_clip = &snap_after.clips["mc_v_main_0002"];
    assert_eq!(wide_clip.asset_ref, "media://podcast/wide.mp4");
    assert_eq!(wide_clip.source_in, RationalTime::from_frames(177, 30, 1).unwrap());

    // Single Undo reverts the entire grouped multicam edit cleanly.
    engine.execute(TimelineCommand::Undo).unwrap();
    assert!(engine.snapshot().clips.is_empty());

    // Single Redo restores the exact snapshot identically.
    engine.execute(TimelineCommand::Redo).unwrap();
    assert_eq!(engine.snapshot(), &snap_after);
}

#[test]
fn rejects_invalid_inputs_cleanly() {
    let cfg = MulticamDirectorConfig::default();
    let angles = podcast_angles();

    // Empty angles.
    assert_eq!(
        plan_multicam_cuts(&[], &[], 5_000, &cfg),
        Err(MulticamError::EmptyAngles)
    );

    // Duplicate angle IDs.
    let dup_angles = vec![angles[0].clone(), angles[0].clone()];
    assert_eq!(
        plan_multicam_cuts(&dup_angles, &[], 5_000, &cfg),
        Err(MulticamError::DuplicateAngleId("cam_host".into()))
    );

    // Zero total duration.
    assert_eq!(
        plan_multicam_cuts(&angles, &[], 0, &cfg),
        Err(MulticamError::ZeroTotalDuration)
    );

    // Invalid segment (start_ms >= end_ms).
    let bad_seg = vec![SpeakerActivitySegment {
        speaker_id: "host".into(),
        start_ms: 4_000,
        end_ms: 4_000,
        energy_db: -12.0,
    }];
    assert!(matches!(
        plan_multicam_cuts(&angles, &bad_seg, 5_000, &cfg),
        Err(MulticamError::InvalidSegment {
            start_ms: 4_000,
            end_ms: 4_000,
            ..
        })
    ));

    // Empty audio envelopes.
    assert!(matches!(
        estimate_audio_sync_offset_ms(&[], &[0.5, 0.8], 20, 5),
        Err(MulticamError::InvalidEnvelope(_))
    ));
    assert!(matches!(
        estimate_audio_sync_offset_ms(&[0.5, 0.8], &[], 20, 5),
        Err(MulticamError::InvalidEnvelope(_))
    ));
}
