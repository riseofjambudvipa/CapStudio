// SPDX-License-Identifier: Apache-2.0

//! Milestone 32.5 — Panic-safe C-ABI FFI exports (`#125–#128`) for Dual-Kawase Split-Wipe,
//! MLS Eye-Contact Gaze Warp, Pro Dialogue AGC + AR(p) Room-Tone Polish, and Multi-Modal
//! Viral Highlight WIS-DP Auto-Assembler.

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_audio::{DialoguePolishConfig, polish_dialogue_mono};
use capstudio_autopilot::{HighlightSpanInput, ViralHighlightRequest, select_viral_highlights};
use capstudio_shaders::{
    ExposureOverlayMode, SplitWipeKawaseConfig, apply_split_wipe_kawase_rgba8,
    validate_split_wipe_kawase_wgsl,
};
use capstudio_vfx::{EyeLandmarkRoi, GazeMlsConfig, GazePoint2D, apply_gaze_mls_warp_rgba8};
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

/// `#125` — Dual-Kawase blur + angled A/B split-screen wipe & exposure assist probe.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_split_wipe_kawase_json(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        validate_split_wipe_kawase_wgsl().map_err(|e| e.to_string())?;
        let width = req.get("width").and_then(Value::as_u64).unwrap_or(16).clamp(4, 256) as u32;
        let height = req.get("height").and_then(Value::as_u64).unwrap_or(16).clamp(4, 256) as u32;
        let overlay = match req.get("overlay_mode").and_then(Value::as_str).unwrap_or("none") {
            "false_color" => ExposureOverlayMode::FalseColor,
            "zebra" => ExposureOverlayMode::Zebra,
            _ => ExposureOverlayMode::None,
        };
        let cfg = SplitWipeKawaseConfig {
            wipe_pos_x: req.get("wipe_pos_x").and_then(Value::as_f64).unwrap_or(0.5) as f32,
            wipe_angle_deg: req.get("wipe_angle_deg").and_then(Value::as_f64).unwrap_or(0.0) as f32,
            kawase_passes: req.get("kawase_passes").and_then(Value::as_u64).unwrap_or(2) as u32,
            kawase_offset_px: req.get("kawase_offset_px").and_then(Value::as_f64).unwrap_or(1.0) as f32,
            overlay_mode: overlay,
            export_mode: req.get("export_mode").and_then(Value::as_bool).unwrap_or(false),
            bypass: req.get("bypass").and_then(Value::as_bool).unwrap_or(false),
            ..SplitWipeKawaseConfig::default()
        };
        let len = (width as usize) * (height as usize) * 4;
        let before = vec![40_u8; len];
        let mut after = vec![180_u8; len];
        if len >= 4 {
            after[0] = 250;
        }
        let (out, report) = apply_split_wipe_kawase_rgba8(&before, &after, width, height, &cfg)
            .map_err(|e| e.to_string())?;
        Ok(json!({
            "wgsl_valid": true,
            "output_bytes": out.len(),
            "report": report,
        }))
    })
}

/// `#126` — Clean-room Schaefer (2006) MLS 2D mesh warp for eye-contact gaze redirection.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_gaze_mls_warp_json(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let width = req.get("width").and_then(Value::as_u64).unwrap_or(64).clamp(16, 256) as u32;
        let height = req.get("height").and_then(Value::as_u64).unwrap_or(48).clamp(16, 256) as u32;
        let roi = EyeLandmarkRoi {
            inner_corner: GazePoint2D { x: width as f64 * 0.25, y: height as f64 * 0.5 },
            outer_corner: GazePoint2D { x: width as f64 * 0.75, y: height as f64 * 0.5 },
            iris_center: GazePoint2D { x: width as f64 * 0.5, y: height as f64 * 0.5 },
            iris_radius_px: (width as f64 * 0.08).max(3.0),
            openness: req.get("openness").and_then(Value::as_f64).unwrap_or(0.8),
        };
        let cfg = GazeMlsConfig {
            target_shift_x_px: req.get("shift_x_px").and_then(Value::as_f64).unwrap_or(3.0),
            target_shift_y_px: req.get("shift_y_px").and_then(Value::as_f64).unwrap_or(-1.0),
            strength: req.get("strength").and_then(Value::as_f64).unwrap_or(0.75),
            head_yaw_deg: req.get("head_yaw_deg").and_then(Value::as_f64).unwrap_or(0.0),
            ..GazeMlsConfig::default()
        };
        let frame = vec![190_u8; (width as usize) * (height as usize) * 4];
        let (out, report) = apply_gaze_mls_warp_rgba8(&frame, width, height, &roi, &cfg)
            .map_err(|e| e.to_string())?;
        Ok(json!({
            "output_bytes": out.len(),
            "report": report,
        }))
    })
}

/// `#127` — Pro Dialogue Auto-Leveler (ITU-R BS.1770-5 AGC), click/breath & AR(12) room-tone.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_dialogue_polish_json(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let sr = req.get("sample_rate").and_then(Value::as_u64).unwrap_or(48_000) as u32;
        let frames = req.get("frames").and_then(Value::as_u64).unwrap_or(4_800).clamp(256, 48_000) as usize;
        let cfg = DialoguePolishConfig {
            target_lufs: req.get("target_lufs").and_then(Value::as_f64).unwrap_or(-16.0) as f32,
            click_suppress: req.get("click_suppress").and_then(Value::as_f64).unwrap_or(0.75) as f32,
            breath_attenuation_db: req
                .get("breath_attenuation_db")
                .and_then(Value::as_f64)
                .unwrap_or(9.0) as f32,
            fill_room_tone: req.get("fill_room_tone").and_then(Value::as_bool).unwrap_or(true),
            wet_mix: req.get("wet_mix").and_then(Value::as_f64).unwrap_or(1.0) as f32,
            ..DialoguePolishConfig::default()
        };
        let mut pcm: Vec<f32> = (0..frames)
            .map(|i| (std::f32::consts::TAU * 220.0 * i as f32 / sr as f32).sin() * 0.05)
            .collect();
        if frames > 500 {
            pcm[400] = 0.6;
            pcm[401] = -0.5;
        }
        let (out, report) = polish_dialogue_mono(&pcm, sr, &cfg).map_err(|e| e.to_string())?;
        Ok(json!({
            "output_samples": out.len(),
            "report": report,
        }))
    })
}

/// `#128` — Multi-Modal Viral Highlight Scorer & Exact WIS-DP Rough-Cut Auto-Assembler.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_viral_highlights_json(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let parsed: ViralHighlightRequest = if req.get("candidates").is_some() {
            serde_json::from_value(req).map_err(|e| format!("invalid highlight request: {e}"))?
        } else {
            ViralHighlightRequest {
                candidates: vec![
                    HighlightSpanInput {
                        span_id: "h1".to_owned(),
                        start_ms: 0,
                        end_ms: 30_000,
                        transcript_text: "Why do 3 fast cuts double viewer retention?".to_owned(),
                        acoustic_excitement: 0.88,
                        shot_boundary_score: 0.82,
                        pause_filler_ratio: 0.05,
                    },
                    HighlightSpanInput {
                        span_id: "h2".to_owned(),
                        start_ms: 36_000,
                        end_ms: 66_000,
                        transcript_text: "How to polish podcast audio offline in 1 click?".to_owned(),
                        acoustic_excitement: 0.90,
                        shot_boundary_score: 0.78,
                        pause_filler_ratio: 0.04,
                    },
                ],
                max_clips: 2,
                min_cooldown_ms: 5_000,
                target_clip_duration_ms: 30_000,
                min_clip_duration_ms: 10_000,
                max_clip_duration_ms: 90_000,
            }
        };
        let plan = select_viral_highlights(&parsed).map_err(|e| e.to_string())?;
        Ok(json!({ "plan": plan }))
    })
}
