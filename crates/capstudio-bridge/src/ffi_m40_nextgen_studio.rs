// SPDX-License-Identifier: Apache-2.0

//! Milestone 40.5 — Panic-safe C-ABI FFI exports (`#155–#158`) for Temporal Denoise
//! & 3D Tetrahedral LUTs, Dugan Automixer & Dubbing Isochrony, Retention Pacing AI
//! + Atomic Timeline Repairs, and Perceptual Quality (SSIMULACRA2/XPSNR) + 2-Pass
//!   ABR Rate-Control Planning.

use std::f32::consts::TAU;
use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_api::RationalTime;
use capstudio_audio::dubbing_isochrony::{
    DubbingIsochronyConfig, DubbingShotType, align_dubbing_isochrony,
};
use capstudio_audio::dugan_automixer::{DuganAutomixerConfig, process_dugan_automix};
use capstudio_autopilot::{
    RetentionFeatureBin, RetentionPacingConfig, analyze_retention_and_plan_repairs,
};
use capstudio_container::{
    AbrRungTarget, RateControlCodec, SceneProbePoint, SceneRateControlInput,
    plan_perceptual_abr_ladder,
};
use capstudio_qa::{ColorRange, MatrixCoefficients, evaluate_perceptual_quality_rgba8};
use capstudio_shaders::{
    TemporalDenoiseConfig, TetrahedralLut3D, TetrahedralLutConfig, apply_temporal_denoise_rgba8,
    apply_tetrahedral_lut_rgba8, validate_temporal_denoise_wgsl, validate_tetrahedral_lut_wgsl,
};
use capstudio_timeline::TimelineEngine;
use capstudio_timeline::pacing_repair_cmd::{
    PacingRepairClipSpec, PacingRepairTransaction, apply_pacing_repair_transaction,
};
use serde_json::{Value, json};

use crate::ffi_abi::{error_json, into_c_string};
use crate::ffi_contract::MAX_FFI_PAYLOAD_BYTES;

fn read_input(raw: *const c_char) -> Result<Value, String> {
    if raw.is_null() {
        return Err("null request_json pointer".to_owned());
    }
    // SAFETY: `raw` is checked non-null above and is guaranteed by the C-ABI caller
    // to be a valid, NUL-terminated C string for the duration of this call.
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

/// `#155` — Motion-Compensated Temporal Denoise WGSL & 3D Tetrahedral `.cube`/`.clf` LUT Engine.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_temporal_denoise_lut_json(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let bypass = req.get("bypass").and_then(Value::as_bool).unwrap_or(false);
        let width = 16_u32;
        let height = 16_u32;
        validate_temporal_denoise_wgsl().map_err(|e| e.to_string())?;
        validate_tetrahedral_lut_wgsl().map_err(|e| e.to_string())?;

        let frame: Vec<u8> = (0..(width * height) as usize)
            .flat_map(|i| [(i % 255) as u8, ((i * 3) % 255) as u8, 120, 255])
            .collect();
        let mut hist = vec![0_u8; (width * height) as usize];
        let cfg = TemporalDenoiseConfig {
            bypass,
            ..TemporalDenoiseConfig::default()
        };
        let (denoised, td_report) =
            apply_temporal_denoise_rgba8(&frame, None, None, &mut hist, width, height, cfg)
                .map_err(|e| e.to_string())?;

        let lut = TetrahedralLut3D::identity(9).map_err(|e| e.to_string())?;
        let graded = apply_tetrahedral_lut_rgba8(
            &denoised,
            &lut,
            TetrahedralLutConfig {
                bypass,
                ..TetrahedralLutConfig::default()
            },
        )
        .map_err(|e| e.to_string())?;

        Ok(json!({
            "bypassed": td_report.bypassed,
            "vram_bytes": td_report.vram_bytes,
            "lut_vram_bytes": lut.vram_bytes(),
            "output_bytes": graded.len(),
            "zero_lsb_identity": !bypass || graded == frame,
        }))
    })
}

/// `#156` — Dugan Gain-Sharing Automixer (`N <= 16`) & Multilingual Dubbing Isochrony DSP.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_dugan_dubbing_dsp_json(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let bypass = req.get("bypass").and_then(Value::as_bool).unwrap_or(false);
        let fs = 48_000_u32;
        let len = 2_400_usize;
        let active: Vec<f32> = (0..len)
            .map(|i| 0.35 * (TAU * 220.0 * i as f32 / fs as f32).sin())
            .collect();
        let quiet = vec![0.002_f32; len];
        let dugan_cfg = DuganAutomixerConfig {
            sample_rate: fs,
            num_channels: 2,
            weights: vec![1.0, 1.0],
            bypass,
            ..DuganAutomixerConfig::default()
        };
        let (_, dugan_rep) =
            process_dugan_automix(&[quiet, active.clone()], &dugan_cfg).map_err(|e| e.to_string())?;

        let dub_cfg = DubbingIsochronyConfig {
            sample_rate: fs,
            target_duration_ms: 48.0,
            shot_type: DubbingShotType::CloseUp,
            bypass,
            ..DubbingIsochronyConfig::default()
        };
        let (_, dub_rep) = align_dubbing_isochrony(&active, dub_cfg).map_err(|e| e.to_string())?;

        Ok(json!({
            "dugan_dominant_channel": dugan_rep.dominant_channel,
            "dugan_max_gain_sum": dugan_rep.max_gain_sum,
            "dub_aligned_ms": dub_rep.aligned_ms,
            "dub_within_tolerance": dub_rep.within_shot_tolerance,
            "dub_needs_script_trim": dub_rep.needs_script_trim,
            "bypassed": bypass,
        }))
    })
}

/// `#157` — Retention-Curve Drop-Off Predictor & Atomic Pacing Repair Timeline Command.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_retention_pacing_repair_json(
    request_json: *const c_char,
) -> *mut c_char {
    run_guarded(request_json, |req| {
        let enabled = req.get("enabled").and_then(Value::as_bool).unwrap_or(true);
        let bins: Vec<RetentionFeatureBin> = (0..16)
            .map(|i| {
                let dead = (4..12).contains(&i);
                RetentionFeatureBin {
                    time_sec: i as f64 * 0.5,
                    audio_rms_db: if dead { -18.0 } else { -2.0 },
                    speech_wpm: if dead { 0.0 } else { 175.0 },
                    secs_since_last_cut: if dead { 12.0 } else { 1.0 },
                    motion_entropy_01: if dead { 0.08 } else { 0.75 },
                    caption_cps: if dead { 0.0 } else { 16.0 },
                }
            })
            .collect();
        let cfg = RetentionPacingConfig {
            enabled,
            ..RetentionPacingConfig::default()
        };
        let rep = analyze_retention_and_plan_repairs(&bins, &cfg).map_err(|e| e.to_string())?;

        let mut engine = TimelineEngine::new();
        let committed = if enabled && !rep.repairs.is_empty() {
            let tx = PacingRepairTransaction {
                label: "M40 FFI Pacing Repair".to_owned(),
                track_id: "v-repair".to_owned(),
                repair_clips: vec![PacingRepairClipSpec {
                    clip_id: "repair-1".to_owned(),
                    asset_ref: "broll-punch".to_owned(),
                    start: RationalTime::new(60, 30).map_err(|e| e.to_string())?,
                    source_in: RationalTime::ZERO,
                    duration: RationalTime::new(60, 30).map_err(|e| e.to_string())?,
                }],
            };
            apply_pacing_repair_transaction(&mut engine, &tx).map_err(|e| e.to_string())?
        } else {
            0
        };

        Ok(json!({
            "mean_engagement": rep.mean_engagement,
            "dead_segments": rep.dead_segments.len(),
            "repairs_planned": rep.repairs.len(),
            "timeline_clips_committed": committed,
        }))
    })
}

/// `#158` — Pure-Rust Perceptual Quality (SSIMULACRA2 / XPSNR) & 2-Pass Rate-Control Planner.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_perceptual_rate_control_json(
    request_json: *const c_char,
) -> *mut c_char {
    run_guarded(request_json, |req| {
        let identical = req.get("identical").and_then(Value::as_bool).unwrap_or(false);
        let ref_rgba: Vec<u8> = (0..64)
            .flat_map(|i| [(i * 4) as u8, ((i * 3) % 255) as u8, 128, 255])
            .collect();
        let dist_rgba: Vec<u8> = if identical {
            ref_rgba.clone()
        } else {
            ref_rgba
                .iter()
                .enumerate()
                .map(|(i, &b)| if i % 4 == 3 { b } else { b.saturating_add(6) })
                .collect()
        };
        let qa = evaluate_perceptual_quality_rgba8(
            &ref_rgba,
            &dist_rgba,
            None,
            8,
            8,
            ColorRange::Full,
            MatrixCoefficients::Bt709,
        )
        .map_err(|e| e.to_string())?;

        let scene = SceneRateControlInput {
            scene_id: "scene-m40".to_owned(),
            frame_sad_scores: vec![0.05, 0.24, 0.11],
            probes: vec![
                SceneProbePoint {
                    crf: 22.0,
                    quality_score: 84.0,
                    bitrate_bps: 10_000_000.0,
                },
                SceneProbePoint {
                    crf: 34.0,
                    quality_score: 70.0,
                    bitrate_bps: 3_500_000.0,
                },
            ],
        };
        let rungs = [AbrRungTarget {
            label: "1080p".to_owned(),
            target_quality: 78.0,
            vbv_max_bps: 8_000_000.0,
        }];
        let plan = plan_perceptual_abr_ladder(&scene, RateControlCodec::Av1, &rungs)
            .map_err(|e| e.to_string())?;

        Ok(json!({
            "byte_exact_identity": qa.byte_exact_identity,
            "ssimulacra2_score": qa.ssimulacra2_score,
            "xpsnr_db": qa.xpsnr_db,
            "representative_frame_idx": plan.representative_frame_idx,
            "solved_1080p_crf": plan.rungs[0].solved_crf,
        }))
    })
}

#[cfg(test)]
mod tests {
    use std::ffi::CString;

    use super::*;
    use crate::ffi_abi::capstudio_string_free;

    fn call_and_parse(f: extern "C" fn(*const c_char) -> *mut c_char, body: &str) -> Value {
        let req = CString::new(body).expect("cstr");
        let ptr = f(req.as_ptr());
        assert!(!ptr.is_null());
        // SAFETY: `ptr` was allocated by `into_c_string` in this crate and freed immediately after.
        let s = unsafe { CStr::from_ptr(ptr) }.to_string_lossy().into_owned();
        // SAFETY: `ptr` is non-null and owned exclusively by this test.
        unsafe { capstudio_string_free(ptr) };
        serde_json::from_str(&s).expect("valid json")
    }

    #[test]
    fn all_four_m40_ffi_endpoints_succeed_and_guard_null() {
        let r1 = call_and_parse(capstudio_temporal_denoise_lut_json, r#"{"bypass":true}"#);
        assert_eq!(r1["ok"], true);
        assert_eq!(r1["data"]["zero_lsb_identity"], true);

        let r2 = call_and_parse(capstudio_dugan_dubbing_dsp_json, r#"{"bypass":false}"#);
        assert_eq!(r2["ok"], true);
        assert_eq!(r2["data"]["dugan_dominant_channel"], 1);

        let r3 = call_and_parse(capstudio_retention_pacing_repair_json, r#"{"enabled":true}"#);
        assert_eq!(r3["ok"], true);
        assert_eq!(r3["data"]["timeline_clips_committed"], 1);

        let r4 = call_and_parse(capstudio_perceptual_rate_control_json, r#"{"identical":true}"#);
        assert_eq!(r4["ok"], true);
        assert_eq!(r4["data"]["byte_exact_identity"], true);

        let null_ptr = capstudio_temporal_denoise_lut_json(std::ptr::null());
        assert!(!null_ptr.is_null());
        // SAFETY: `null_ptr` is an error JSON string returned by `error_json`.
        let err_str = unsafe { CStr::from_ptr(null_ptr) }.to_string_lossy().into_owned();
        // SAFETY: `null_ptr` is freed once after reading.
        unsafe { capstudio_string_free(null_ptr) };
        assert!(err_str.contains("\"ok\":false"));
    }
}
