// SPDX-License-Identifier: Apache-2.0
#![cfg(feature = "dhat-heap")]
//! Milestone 37 — `dhat-heap` Zero-Leak Gate across M37.1–M37.3 Engines.

use std::collections::BTreeMap;

use capstudio_code2video::{
    CameraAxisSample, CanvasBox, SpeechPauseSegment, TimedTextRegion, align_lines_to_pauses,
    audit_text_region_collisions, classify_camera_motion, plan_resumable_frame_chunks,
    verify_loop_seam_continuity,
};
use capstudio_mcp::{
    AnnotateChip, GapEditMode, StructuralProof, TimelineItemInstance, VisualAudioProof,
    plan_clip_removal_edit, validate_annotate_chips, verify_chat_edit_two_pass,
};
use capstudio_skills::{
    ShotClass, TemporalHardConstraints, VideoMdShotEntry, emit_video_md_bundle, fuse_shot_evidence,
    validate_skill_bundle_preflight,
};

#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn run_m37_cycle() {
    let mut det = BTreeMap::new();
    det.insert(ShotClass::LiveTalkingHead, 0.9);
    let mut vlm = BTreeMap::new();
    vlm.insert(ShotClass::LiveTalkingHead, 0.9);
    let decision = fuse_shot_evidence(
        &det,
        &vlm,
        1.0,
        1.0,
        TemporalHardConstraints { frozen: false, planar: false },
    )
    .expect("fuse shot evidence");
    {
        let _ = emit_video_md_bundle(
            "M37",
            b"m37",
            &[VideoMdShotEntry {
                shot_id: "s1".to_owned(),
                start_ms: 0,
                end_ms: 2_000,
                seen: "Host".to_owned(),
                act: "Talk".to_owned(),
                face: "Neutral".to_owned(),
                camera: "Static".to_owned(),
                overlay: "None".to_owned(),
                made_tilde: decision,
                material_tilde: "cam_a".to_owned(),
            }],
            1_024,
        );
    }
    let _ = validate_skill_bundle_preflight(
        "---\nname: m37\ndescription: D\nlicense: Apache-2.0\n---\n# D\n",
        &["SKILL.md".to_owned()],
    );
    let _ = validate_annotate_chips(&[AnnotateChip::ClipRef {
        clip_id: "c1".to_owned(),
        track_id: "v1".to_owned(),
    }]);
    let items = vec![TimelineItemInstance {
        item_id: "c1".to_owned(),
        asset_id: "a1".to_owned(),
        track_id: "v1".to_owned(),
        start_frame: 0,
        duration_frames: 60,
    }];
    let _ = plan_clip_removal_edit(&items, "c1", GapEditMode::PreserveGap);
    let _ = verify_chat_edit_two_pass(
        Some(&StructuralProof {
            expected_item_count: 0,
            observed_item_count: 0,
            project_revision: 2,
            invariants_matched: true,
        }),
        Some(&VisualAudioProof {
            inspected_frames: vec![0],
            preview_mean_luma: 100.0,
            audio_peak_dbfs: -3.0,
            visual_artifacts_clear: true,
        }),
    );
    let safe = CanvasBox { x: 0.1, y: 0.15, width: 0.62, height: 0.5 };
    let _ = audit_text_region_collisions(
        4.0,
        safe,
        &[TimedTextRegion {
            id: "t1".to_owned(),
            start_sec: 0.5,
            end_sec: 2.0,
            bounds: CanvasBox { x: 0.15, y: 0.25, width: 0.3, height: 0.1 },
        }],
    );
    let _ = verify_loop_seam_continuity(&[0.5], &[0.5], 0.01);
    let _ = classify_camera_motion(&[CameraAxisSample {
        x_shift: 0.0,
        y_shift: 0.0,
        zoom_delta: 0.03,
        roll_deg: 0.0,
        confidence: 0.9,
    }]);
    let _ = align_lines_to_pauses(
        &["Line".to_owned()],
        &[SpeechPauseSegment { start_ms: 0, end_ms: 1_000 }],
    );
    let _ = plan_resumable_frame_chunks(0, 120, 60, &[0]);
}

#[test]
fn m37_engines_have_zero_retained_heap_leaks() {
    run_m37_cycle();
    std::thread::sleep(std::time::Duration::from_millis(20));

    let report_path = std::env::temp_dir().join("capstudio-dhat-m37-heap.json");
    let _profiler = dhat::Profiler::builder().testing().file_name(report_path).build();
    {
        run_m37_cycle();
    }
    let stats = dhat::HeapStats::get();
    dhat::assert!(stats.total_blocks > 0);
    dhat::assert_eq!(stats.curr_blocks, 0);
    dhat::assert_eq!(stats.curr_bytes, 0);
}
