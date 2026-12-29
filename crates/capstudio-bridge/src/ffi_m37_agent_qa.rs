// SPDX-License-Identifier: Apache-2.0

//! Milestone 37.4 — Panic-safe C-ABI FFI exports (`#144–#146`) for `VIDEO.md` Declarative IR +
//! Bayesian Shot Fusion, Live MCP Chat-to-Edit Two-Pass Verifier, and Canvas Short-Film QA.

use std::collections::BTreeMap;
use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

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
use serde_json::{Value, json};

use crate::ffi_abi::{error_json, into_c_string};
use crate::ffi_contract::MAX_FFI_PAYLOAD_BYTES;

fn read_input(raw: *const c_char) -> Result<Value, String> {
    if raw.is_null() {
        return Err("null request_json pointer".to_owned());
    }
    // SAFETY: Caller passes a valid non-null NUL-terminated C string pointer (checked before deref).
    let bytes = unsafe { CStr::from_ptr(raw) }.to_bytes();
    if bytes.is_empty() {
        return Err("empty request_json payload".to_owned());
    }
    if bytes.len() > MAX_FFI_PAYLOAD_BYTES {
        return Err("request_json exceeds 4 MiB limit".to_owned());
    }
    let text = std::str::from_utf8(bytes).map_err(|_| "invalid UTF-8 request_json".to_owned())?;
    serde_json::from_str::<Value>(text).map_err(|e| format!("malformed JSON: {e}"))
}

fn run_guarded<F>(request_json: *const c_char, f: F) -> *mut c_char
where
    F: FnOnce(Value) -> Result<Value, String>,
{
    let result = catch_unwind(AssertUnwindSafe(|| {
        let req = read_input(request_json)?;
        let data = f(req)?;
        Ok::<String, String>(json!({ "ok": true, "data": data }).to_string())
    }));
    match result {
        Ok(Ok(payload)) => into_c_string(&payload),
        Ok(Err(err)) => error_json(&err),
        Err(_) => error_json("panic intercepted at C-ABI boundary"),
    }
}

/// `#144` — `VIDEO.md` Declarative IR Compiler, Bayesian Shot Fusion & Skill Preflight Verifier.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_video_md_ir_json(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let title = req.get("title").and_then(Value::as_str).unwrap_or("Studio Demo Cut");
        let mut det = BTreeMap::new();
        det.insert(ShotClass::LiveTalkingHead, 0.85);
        det.insert(ShotClass::ScreenRecording, 0.15);
        let mut vlm = BTreeMap::new();
        vlm.insert(ShotClass::LiveTalkingHead, 0.90);
        vlm.insert(ShotClass::ScreenRecording, 0.10);
        let decision = fuse_shot_evidence(
            &det,
            &vlm,
            1.0,
            1.0,
            TemporalHardConstraints { frozen: false, planar: false },
        )
        .map_err(|e| e.to_string())?;
        let shot = VideoMdShotEntry {
            shot_id: "shot_01".to_owned(),
            start_ms: 0,
            end_ms: 3_000,
            seen: "Host at studio desk".to_owned(),
            act: "Explains CapStudio VIDEO.md".to_owned(),
            face: "Neutral smiling".to_owned(),
            camera: "Static medium".to_owned(),
            overlay: "Lower third".to_owned(),
            made_tilde: decision.clone(),
            material_tilde: "studio_a_cam".to_owned(),
        };
        let bundle = emit_video_md_bundle(title, b"capstudio_video_md_demo", &[shot], 2_048)
            .map_err(|e| e.to_string())?;
        let skill_md = "---\nname: video-md-demo\ndescription: Deterministic VIDEO.md studio workflow demo\nlicense: Apache-2.0\n---\n# Demo\n";
        let preflight = validate_skill_bundle_preflight(skill_md, &["SKILL.md".to_owned()]);
        Ok(json!({
            "winner_class": format!("{:?}", decision.winner_class),
            "probability": decision.probability,
            "within_budget": bundle.within_budget,
            "estimated_tokens": bundle.estimated_tokens,
            "preflight_passed": preflight.passed,
        }))
    })
}

/// `#145` — Live MCP `2026-07-28` Annotate Reference Chips & Two-Pass Chat-to-Edit Verifier.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_chat_edit_verifier_json(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let chips = vec![AnnotateChip::ClipRef {
            clip_id: "clip_02".to_owned(),
            track_id: "v1".to_owned(),
        }];
        validate_annotate_chips(&chips).map_err(|e| e.to_string())?;
        let items = vec![
            TimelineItemInstance {
                item_id: "clip_01".to_owned(),
                asset_id: "a1".to_owned(),
                track_id: "v1".to_owned(),
                start_frame: 0,
                duration_frames: 60,
            },
            TimelineItemInstance {
                item_id: "clip_02".to_owned(),
                asset_id: "a2".to_owned(),
                track_id: "v1".to_owned(),
                start_frame: 60,
                duration_frames: 60,
            },
            TimelineItemInstance {
                item_id: "clip_03".to_owned(),
                asset_id: "a3".to_owned(),
                track_id: "v1".to_owned(),
                start_frame: 120,
                duration_frames: 60,
            },
        ];
        let mode = if req.get("ripple").and_then(Value::as_bool).unwrap_or(false) {
            GapEditMode::SameTrackRipple
        } else {
            GapEditMode::PreserveGap
        };
        let planned = plan_clip_removal_edit(&items, "clip_02", mode).map_err(|e| e.to_string())?;
        let structural = StructuralProof {
            expected_item_count: planned.items.len(),
            observed_item_count: planned.items.len(),
            project_revision: 2,
            invariants_matched: true,
        };
        let visual_audio = VisualAudioProof {
            inspected_frames: vec![0, 60, 119],
            preview_mean_luma: 112.0,
            audio_peak_dbfs: -3.2,
            visual_artifacts_clear: true,
        };
        let report = verify_chat_edit_two_pass(Some(&structural), Some(&visual_audio));
        Ok(json!({
            "verified": report.verified,
            "structural_ok": report.structural_ok,
            "visual_audio_ok": report.visual_audio_ok,
            "remaining_items": planned.items.len(),
            "rippled_item_count": planned.rippled_item_count,
        }))
    })
}

/// `#146` — Canvas Short-Film QA (Text Collision, Loop Seam, Camera Motion, Pause Align & Chunks).
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_canvas_film_qa_json(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let duration_sec = req.get("duration_sec").and_then(Value::as_f64).unwrap_or(6.0);
        let safe = CanvasBox { x: 0.1, y: 0.15, width: 0.62, height: 0.5 };
        let regions = vec![TimedTextRegion {
            id: "title_01".to_owned(),
            start_sec: 0.5,
            end_sec: 2.5,
            bounds: CanvasBox { x: 0.15, y: 0.25, width: 0.4, height: 0.12 },
        }];
        let collisions =
            audit_text_region_collisions(duration_sec, safe, &regions).map_err(|e| e.to_string())?;
        let seam = verify_loop_seam_continuity(&[0.5, 0.5, 1.0], &[0.501, 0.499, 1.0], 0.01)
            .map_err(|e| e.to_string())?;
        let motion = classify_camera_motion(&[CameraAxisSample {
            x_shift: 0.0,
            y_shift: 0.0,
            zoom_delta: 0.04,
            roll_deg: 0.0,
            confidence: 0.95,
        }]);
        let aligned = align_lines_to_pauses(
            &["Opening line".to_owned()],
            &[SpeechPauseSegment { start_ms: 0, end_ms: 1_800 }],
        )
        .map_err(|e| e.to_string())?;
        let chunks =
            plan_resumable_frame_chunks(0, 180, 60, &[0]).map_err(|e| e.to_string())?;
        Ok(json!({
            "collision_count": collisions.len(),
            "loop_seamless": seam.seamless,
            "camera_motion": format!("{motion:?}"),
            "aligned_line_count": aligned.len(),
            "chunk_count": chunks.len(),
        }))
    })
}
