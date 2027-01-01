// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_vfx::{
    DEFAULT_DUBBING_BATCH_LICENSE, DEFAULT_DUBBING_BATCH_MODEL_ID, DubbingBatchPlanRequest,
    DubbingBatchShotKind, DubbingSegmentSpec, plan_dubbing_timeline_timeline,
    validate_dubbing_timeline_firewall,
};

fn sample_request() -> DubbingBatchPlanRequest {
    DubbingBatchPlanRequest {
        model_id: DEFAULT_DUBBING_BATCH_MODEL_ID.to_owned(),
        license: DEFAULT_DUBBING_BATCH_LICENSE.to_owned(),
        estimated_ram_mib: 118,
        target_locales: vec!["hi-IN".to_owned(), "es-ES".to_owned(), "ar-SA".to_owned()],
        segments: vec![
            DubbingSegmentSpec {
                segment_id: "seg_intro".to_owned(),
                start_ms: 0,
                source_duration_ms: 2_000.0,
                target_duration_ms: 2_100.0,
                shot_type: DubbingBatchShotKind::CloseUp,
                blend_strength: 0.85,
            },
            DubbingSegmentSpec {
                segment_id: "seg_broll_vo".to_owned(),
                start_ms: 2_000,
                source_duration_ms: 3_000.0,
                target_duration_ms: 2_800.0,
                shot_type: DubbingBatchShotKind::VoiceOver,
                blend_strength: 0.90,
            },
            DubbingSegmentSpec {
                segment_id: "seg_outro".to_owned(),
                start_ms: 4_500,
                source_duration_ms: 1_500.0,
                target_duration_ms: 2_500.0,
                shot_type: DubbingBatchShotKind::MediumWide,
                blend_strength: 0.75,
            },
        ],
        fps: 30.0,
        bypass: false,
    }
}

#[test]
fn plans_multilocale_dubbing_detects_overlap_trim_and_voiceover_bypass() {
    let report = plan_dubbing_timeline_timeline(&sample_request()).expect("valid batch plan");
    assert_eq!(report.license, "Apache-2.0");
    assert_eq!(report.segment_count, 3);
    assert_eq!(report.target_locales.len(), 3);
    assert_eq!(report.overlap_collision_count, 1);
    assert_eq!(report.trim_warning_count, 1);
    assert!(!report.zero_lsb_bypass);

    // seg_intro: 60 frames, seg_broll_vo: 0 frames (VoiceOver), seg_outro: 45 frames => 105 * 3 = 315
    assert_eq!(report.planned_segments[0].lipsync_frames, 60);
    assert!(report.planned_segments[1].video_zero_lsb_bypass);
    assert_eq!(report.planned_segments[1].lipsync_frames, 0);
    assert!(report.planned_segments[2].overlaps_previous);
    assert!(report.planned_segments[2].needs_script_trim);
    assert_eq!(report.total_lipsync_frames, 315);
}

#[test]
fn global_bypass_triggers_exact_zero_lsb_and_zero_frames() {
    let mut req = sample_request();
    req.bypass = true;
    let report = plan_dubbing_timeline_timeline(&req).expect("bypass plan");
    assert!(report.zero_lsb_bypass);
    assert_eq!(report.total_lipsync_frames, 0);
    assert!(
        report
            .planned_segments
            .iter()
            .all(|s| s.video_zero_lsb_bypass && s.lipsync_frames == 0)
    );
}

#[test]
fn firewall_blocks_noncommercial_copyleft_and_homoglyph_models() {
    for (model, lic) in [
        ("wav2lip-gan", "Apache-2.0"),
        ("SadTalker-v2", "MIT"),
        ("LivePortrait-INT8", "Apache-2.0"),
        ("LatentSync-1.5", "Apache-2.0"),
        ("musetalk-nc-preview", "Apache-2.0"),
        ("musetalk-1.5-int8", "CC-BY-NC-4.0"),
        ("musetalk-1.5-int8", "GPL-3.0"),
        ("musetalk-\u{0430}pache", "Apache-2.0"),
        ("unknown-lipsync", "Apache-2.0"),
    ] {
        assert!(
            validate_dubbing_timeline_firewall(model, lic).is_err(),
            "expected firewall rejection for ({model}, {lic})"
        );
    }
}

#[test]
fn rejects_ram_overflow_empty_segments_and_unsafe_ids() {
    let mut over_ram = sample_request();
    over_ram.estimated_ram_mib = 129;
    assert!(plan_dubbing_timeline_timeline(&over_ram).is_err());

    let mut bad_seg = sample_request();
    bad_seg.segments[0].segment_id = "../escape".to_owned();
    assert!(plan_dubbing_timeline_timeline(&bad_seg).is_err());

    let mut empty_locales = sample_request();
    empty_locales.target_locales.clear();
    assert!(plan_dubbing_timeline_timeline(&empty_locales).is_err());
}
