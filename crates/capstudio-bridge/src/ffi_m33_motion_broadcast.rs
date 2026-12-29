// SPDX-License-Identifier: Apache-2.0

//! Milestone 33.5 — Panic-safe C-ABI FFI exports (`#129–#132`) for Analytical Spring Motion,
//! W3C TTML/IMSC 1.1 + MP4 `chpl`/`tx3g` Chapters, Multi-Aspect Batch Repurpose Factory, and
//! Temporal Deflicker + Rounded-Rect PiP Drop Shadow.

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_autopilot::{
    BatchRepurposeRequest, HighlightSpanInput, RepurposeAspect, SubjectTrackSample,
    plan_batch_repurpose,
};
use capstudio_interchange::{
    Mp4Chapter, TtmlCue, TtmlDocument, decode_mp4_chpl_box, emit_ttml_imsc11, encode_mp4_chpl_box,
    encode_tx3g_sample_entry, validate_ttml_imsc11,
};
use capstudio_shaders::{
    DeflickerPipConfig, apply_deflicker_pip_rgba8, validate_deflicker_pip_wgsl,
};
use capstudio_templates::{
    KineticGraphicKind, KineticMotionRequest, SpringConfig, evaluate_kinetic_motion,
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

/// `#129` — Analytical spring-physics kinetic motion graphics & shutter-angle blur probe.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_spring_motion_json(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let kind = match req.get("kind").and_then(Value::as_str).unwrap_or("safe_lower_third") {
            "kinetic_callout" => KineticGraphicKind::KineticCallout,
            "animated_counter" => KineticGraphicKind::AnimatedCounter,
            "progress_ring" => KineticGraphicKind::ProgressRing,
            _ => KineticGraphicKind::SafeLowerThird,
        };
        let motion_req = KineticMotionRequest {
            kind,
            spring: SpringConfig {
                mass: req.get("mass").and_then(Value::as_f64).unwrap_or(1.0),
                stiffness: req.get("stiffness").and_then(Value::as_f64).unwrap_or(100.0),
                damping: req.get("damping").and_then(Value::as_f64).unwrap_or(12.0),
                initial_pos: req.get("initial_pos").and_then(Value::as_f64).unwrap_or(0.0),
                initial_vel: req.get("initial_vel").and_then(Value::as_f64).unwrap_or(0.0),
                target: req.get("target").and_then(Value::as_f64).unwrap_or(1.0),
                ..SpringConfig::default()
            },
            time_sec: req.get("time_sec").and_then(Value::as_f64).unwrap_or(0.25),
            fps: req.get("fps").and_then(Value::as_f64).unwrap_or(60.0),
            shutter_angle_deg: req.get("shutter_angle_deg").and_then(Value::as_f64).unwrap_or(180.0),
            shutter_phase_deg: req.get("shutter_phase_deg").and_then(Value::as_f64).unwrap_or(-90.0),
            blur_samples: req.get("blur_samples").and_then(Value::as_u64).unwrap_or(8) as u32,
            counter_target: req.get("counter_target").and_then(Value::as_f64).unwrap_or(100.0),
        };
        let frame = evaluate_kinetic_motion(&motion_req).map_err(|e| e.to_string())?;
        Ok(json!({
            "position": frame.state.position,
            "velocity": frame.state.velocity,
            "zeta": frame.state.zeta,
            "regime": format!("{:?}", frame.state.regime),
            "settled": frame.state.settled,
            "blur_samples": frame.blur_samples.len(),
            "display_value": frame.display_value,
        }))
    })
}

/// `#130` — W3C TTML/IMSC 1.1 & MP4 `chpl`/`tx3g` broadcast chapter/caption codec probe.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_ttml_chapters_json(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let lang = req.get("language").and_then(Value::as_str).unwrap_or("en").to_owned();
        let doc = TtmlDocument {
            language: lang,
            cues: vec![TtmlCue {
                begin_ms: 0,
                end_ms: 2_500,
                text: req.get("caption_text").and_then(Value::as_str).unwrap_or("CapStudio Broadcast").to_owned(),
                region: "bottom".to_owned(),
            }],
        };
        let xml = emit_ttml_imsc11(&doc).map_err(|e| e.to_string())?;
        let report = validate_ttml_imsc11(&xml).map_err(|e| e.to_string())?;
        let chapters = vec![
            Mp4Chapter { start_ms: 0, title: "Intro".to_owned() },
            Mp4Chapter { start_ms: 12_500, title: "Main".to_owned() },
        ];
        let chpl = encode_mp4_chpl_box(&chapters).map_err(|e| e.to_string())?;
        let roundtrip = decode_mp4_chpl_box(&chpl).map_err(|e| e.to_string())?;
        let tx3g = encode_tx3g_sample_entry("Inter", 24, 1080, 120).map_err(|e| e.to_string())?;
        Ok(json!({
            "ttml_valid": report.valid,
            "cue_count": report.cue_count,
            "xml_bytes": xml.len(),
            "chpl_bytes": chpl.len(),
            "chapter_count": roundtrip.len(),
            "tx3g_bytes": tx3g.len(),
        }))
    })
}

/// `#131` — Multi-aspect batch repurpose factory (`16:9` -> `9:16`, `1:1`, `4:5`) probe.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_batch_repurpose_json(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let max_clips = req.get("max_clips").and_then(Value::as_u64).unwrap_or(2).clamp(1, 10) as usize;
        let plan = plan_batch_repurpose(&BatchRepurposeRequest {
            source_width: req.get("source_width").and_then(Value::as_u64).unwrap_or(1920) as u32,
            source_height: req.get("source_height").and_then(Value::as_u64).unwrap_or(1080) as u32,
            target_aspects: vec![
                RepurposeAspect::Vertical9x16,
                RepurposeAspect::Square1x1,
                RepurposeAspect::Portrait4x5,
            ],
            highlight_spans: vec![
                HighlightSpanInput {
                    span_id: "h1".to_owned(),
                    start_ms: 0,
                    end_ms: 25_000,
                    transcript_text: "Why batch repurpose cuts editing time by 5x?".to_owned(),
                    acoustic_excitement: 0.90,
                    shot_boundary_score: 0.84,
                    pause_filler_ratio: 0.04,
                },
                HighlightSpanInput {
                    span_id: "h2".to_owned(),
                    start_ms: 30_000,
                    end_ms: 55_000,
                    transcript_text: "How subject tracking keeps every frame centered!".to_owned(),
                    acoustic_excitement: 0.87,
                    shot_boundary_score: 0.80,
                    pause_filler_ratio: 0.05,
                },
            ],
            subject_track: vec![
                SubjectTrackSample { time_ms: 0, subject_x: 0.30, subject_y: 0.45, is_shot_cut: false },
                SubjectTrackSample { time_ms: 15_000, subject_x: 0.72, subject_y: 0.50, is_shot_cut: true },
            ],
            max_clips,
            cooldown_ms: 4_000,
            smoothing_alpha: 0.35,
        })
        .map_err(|e| e.to_string())?;
        Ok(json!({
            "delivery_count": plan.deliveries.len(),
            "source_width": plan.source_width,
            "source_height": plan.source_height,
            "first_aspect_keyframes": plan.deliveries.first().map(|d| d.crop_keyframes.len()).unwrap_or(0),
        }))
    })
}

/// `#132` — Temporal deflicker + rounded-rect PiP analytical Gaussian shadow probe.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_deflicker_pip_json(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        validate_deflicker_pip_wgsl().map_err(|e| e.to_string())?;
        let width = req.get("width").and_then(Value::as_u64).unwrap_or(16).clamp(4, 128) as u32;
        let height = req.get("height").and_then(Value::as_u64).unwrap_or(16).clamp(4, 128) as u32;
        let enabled = req.get("enabled").and_then(Value::as_bool).unwrap_or(true);
        let bg = vec![90_u8; (width * height * 4) as usize];
        let pip = vec![200_u8; (width * height * 4) as usize];
        let lumas = vec![0.40_f32, 0.52, 0.44, 0.90];
        let cfg = DeflickerPipConfig { enabled, ..DeflickerPipConfig::default() };
        let rep = apply_deflicker_pip_rgba8(&bg, &pip, width, height, &lumas, &cfg)
            .map_err(|e| e.to_string())?;
        Ok(json!({
            "wgsl_valid": rep.wgsl_valid,
            "applied_gain": rep.applied_gain,
            "scene_cut_reset": rep.scene_cut_reset,
            "output_bytes": rep.output_bytes,
            "bypass_exact": !enabled && rep.rgba8 == bg,
        }))
    })
}
