// SPDX-License-Identifier: Apache-2.0

//! Milestone 37.4 — CLI `m37-probe` Subcommand for `VIDEO.md` Declarative IR,
//! Live MCP Two-Pass Chat-to-Edit Verifier & Canvas Short-Film QA.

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
use serde_json::json;

/// Runs a deterministic end-to-end probe of all M37.1–M37.3 engines and returns JSON.
pub fn run_m37_probe() -> Result<String, String> {
    let mut det = BTreeMap::new();
    det.insert(ShotClass::LiveTalkingHead, 0.88);
    det.insert(ShotClass::ScreenRecording, 0.12);
    let mut vlm = BTreeMap::new();
    vlm.insert(ShotClass::LiveTalkingHead, 0.91);
    vlm.insert(ShotClass::ScreenRecording, 0.09);
    let decision = fuse_shot_evidence(
        &det,
        &vlm,
        1.0,
        1.0,
        TemporalHardConstraints { frozen: false, planar: false },
    )
    .map_err(|e| e.to_string())?;
    let bundle = emit_video_md_bundle(
        "M37 CLI Probe",
        b"capstudio_m37_probe",
        &[VideoMdShotEntry {
            shot_id: "shot_01".to_owned(),
            start_ms: 0,
            end_ms: 3_000,
            seen: "Studio desk".to_owned(),
            act: "Host speaking".to_owned(),
            face: "Neutral".to_owned(),
            camera: "Static".to_owned(),
            overlay: "Title".to_owned(),
            made_tilde: decision.clone(),
            material_tilde: "cam_a".to_owned(),
        }],
        2_048,
    )
    .map_err(|e| e.to_string())?;
    let preflight = validate_skill_bundle_preflight(
        "---\nname: m37-probe\ndescription: Deterministic M37 studio probe workflow\nlicense: Apache-2.0\n---\n# Probe\n",
        &["SKILL.md".to_owned()],
    );

    validate_annotate_chips(&[AnnotateChip::ClipRef {
        clip_id: "c2".to_owned(),
        track_id: "v1".to_owned(),
    }])
    .map_err(|e| e.to_string())?;
    let items = vec![
        TimelineItemInstance {
            item_id: "c1".to_owned(),
            asset_id: "a1".to_owned(),
            track_id: "v1".to_owned(),
            start_frame: 0,
            duration_frames: 60,
        },
        TimelineItemInstance {
            item_id: "c2".to_owned(),
            asset_id: "a2".to_owned(),
            track_id: "v1".to_owned(),
            start_frame: 60,
            duration_frames: 60,
        },
    ];
    let planned =
        plan_clip_removal_edit(&items, "c2", GapEditMode::PreserveGap).map_err(|e| e.to_string())?;
    let verify = verify_chat_edit_two_pass(
        Some(&StructuralProof {
            expected_item_count: planned.items.len(),
            observed_item_count: planned.items.len(),
            project_revision: 2,
            invariants_matched: true,
        }),
        Some(&VisualAudioProof {
            inspected_frames: vec![0, 59],
            preview_mean_luma: 110.0,
            audio_peak_dbfs: -3.0,
            visual_artifacts_clear: true,
        }),
    );

    let safe = CanvasBox { x: 0.1, y: 0.15, width: 0.62, height: 0.5 };
    let collisions = audit_text_region_collisions(
        6.0,
        safe,
        &[TimedTextRegion {
            id: "t1".to_owned(),
            start_sec: 0.5,
            end_sec: 2.0,
            bounds: CanvasBox { x: 0.15, y: 0.25, width: 0.4, height: 0.12 },
        }],
    )
    .map_err(|e| e.to_string())?;
    let seam = verify_loop_seam_continuity(&[0.5, 0.5], &[0.501, 0.499], 0.01)
        .map_err(|e| e.to_string())?;
    let motion = classify_camera_motion(&[CameraAxisSample {
        x_shift: 0.0,
        y_shift: 0.0,
        zoom_delta: 0.03,
        roll_deg: 0.0,
        confidence: 0.95,
    }]);
    let aligned = align_lines_to_pauses(
        &["Intro".to_owned()],
        &[SpeechPauseSegment { start_ms: 0, end_ms: 1_500 }],
    )
    .map_err(|e| e.to_string())?;
    let chunks = plan_resumable_frame_chunks(0, 120, 60, &[0]).map_err(|e| e.to_string())?;

    Ok(json!({
        "ok": true,
        "command": "m37-probe",
        "video_md_within_budget": bundle.within_budget,
        "preflight_passed": preflight.passed,
        "two_pass_verified": verify.verified,
        "collision_count": collisions.len(),
        "loop_seamless": seam.seamless,
        "camera_motion": format!("{motion:?}"),
        "aligned_lines": aligned.len(),
        "chunks": chunks.len(),
    })
    .to_string())
}

/// Dispatches M37 CLI subcommands.
pub fn try_run_m37_command(subcommand: &str, _args: &[String]) -> Option<Result<(), String>> {
    if subcommand != "m37-probe" {
        return None;
    }
    Some(run_m37_probe().map(|out| println!("{out}")))
}
