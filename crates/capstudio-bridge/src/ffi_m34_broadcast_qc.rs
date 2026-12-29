// SPDX-License-Identifier: Apache-2.0

//! Milestone 34.5 — Panic-safe C-ABI FFI exports (`#133–#136`) for Broadcast PSE/EBU R103 QC,
//! ACES 2.0 Output Transform + Dolby Vision Trim, EBU R128 S1 Loudness Guard, and
//! Proxy-to-Master Conform Audit.

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_audio::{BroadcastR128GuardConfig, enforce_broadcast_r128_s1_guard};
use capstudio_interchange::{
    MasterMediaRecord, ProxyClipRecord, audit_proxy_to_master_conform,
};
use capstudio_qa::{
    PseFrameSample, analyze_broadcast_pse, audit_ebu_r103_gamut, mitigate_pse_luminance_ema,
};
use capstudio_shaders::{
    Aces2OutputConfig, DolbyVisionTrimMetadata, apply_aces2_output_rgba8,
    validate_aces2_output_wgsl, validate_dolby_vision_trim,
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

/// `#133` — ITU-R BT.1702 Broadcast PSE Flash + EBU R 103 Gamut Legalizer QC probe.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_pse_gamut_qc_json(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let ema_alpha = req.get("ema_alpha").and_then(Value::as_f64).unwrap_or(0.25);
        let frames: Vec<PseFrameSample> = if let Some(val) = req.get("frames") {
            serde_json::from_value(val.clone()).map_err(|e| format!("invalid frames: {e}"))?
        } else {
            vec![
                PseFrameSample {
                    timestamp_ms: 0,
                    luminance_nits: 25.0,
                    red_linear: 0.2,
                    green_linear: 0.2,
                    blue_linear: 0.2,
                    affected_area_fraction: 0.5,
                },
                PseFrameSample {
                    timestamp_ms: 40,
                    luminance_nits: 55.0,
                    red_linear: 0.5,
                    green_linear: 0.5,
                    blue_linear: 0.5,
                    affected_area_fraction: 0.5,
                },
            ]
        };
        let pre = analyze_broadcast_pse(&frames).map_err(|e| e.to_string())?;
        let mitigated = mitigate_pse_luminance_ema(&frames, ema_alpha).map_err(|e| e.to_string())?;
        let post = analyze_broadcast_pse(&mitigated).map_err(|e| e.to_string())?;
        let pixels = vec![[0.5_f32, 0.5, 0.5]; 16];
        let gamut = audit_ebu_r103_gamut(&pixels).map_err(|e| e.to_string())?;
        Ok(json!({
            "pse_passed": pre.passed,
            "mitigated_passed": post.passed,
            "peak_general_flashes_per_sec": pre.peak_general_flashes_per_sec,
            "peak_red_flashes_per_sec": pre.peak_red_flashes_per_sec,
            "gamut_passed": gamut.passed,
            "rgb_bad_fraction": gamut.rgb_bad_fraction,
        }))
    })
}

/// `#134` — ACES 2.0 Output Transform WGSL + Dolby Vision L1/L2/L5/L6 Trim QC probe.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_aces2_dv_trim_json(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        validate_aces2_output_wgsl().map_err(|e| e.to_string())?;
        let cfg = Aces2OutputConfig {
            exposure_scale: req.get("exposure_scale").and_then(Value::as_f64).unwrap_or(1.0) as f32,
            peak_nits: req.get("peak_nits").and_then(Value::as_f64).unwrap_or(1000.0) as f32,
            chroma_preserve: req.get("chroma_preserve").and_then(Value::as_f64).unwrap_or(0.65)
                as f32,
            bypass: req.get("bypass").and_then(Value::as_bool).unwrap_or(false),
        };
        let rgba = vec![180_u8, 120, 90, 255, 220, 200, 180, 255];
        let out = apply_aces2_output_rgba8(&rgba, &cfg).map_err(|e| e.to_string())?;
        let dv = DolbyVisionTrimMetadata {
            l0_target_display_id: req
                .get("target_display_id")
                .and_then(Value::as_u64)
                .unwrap_or(48) as u16,
            l1_min_pq: 0.01,
            l1_mid_pq: 0.42,
            l1_max_pq: 0.78,
            shot_duration_ms: 2_500,
            l2_l8_lift: req.get("l2_lift").and_then(Value::as_f64).unwrap_or(0.0) as f32,
            l5_margins_px: [0, 0, 0, 0],
            l6_max_cll_nits: 1000,
            l6_max_fall_nits: 400,
        };
        let raw_xml = req.get("raw_xml").and_then(Value::as_str);
        let dv_report = validate_dolby_vision_trim(&dv, raw_xml);
        Ok(json!({
            "wgsl_validated": true,
            "output_bytes": out.len(),
            "dv_valid": dv_report.valid,
            "dv_issue_count": dv_report.issues.len(),
            "dv_issues": dv_report.issues,
        }))
    })
}

/// `#135` — Broadcast EBU R 128 S1 Short-Term Loudness & Low-Band Phase Guard probe.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_broadcast_r128_guard_json(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let sample_rate_raw = req.get("sample_rate_hz").and_then(Value::as_u64).unwrap_or(48_000);
        if !(8_000..=384_000).contains(&sample_rate_raw) {
            return Err("sample_rate_hz must be in 8000..=384000".to_string());
        }
        let sample_rate_hz = sample_rate_raw as u32;
        let cfg = BroadcastR128GuardConfig {
            sample_rate_hz,
            max_short_term_lufs: req
                .get("max_short_term_lufs")
                .and_then(Value::as_f64)
                .unwrap_or(-18.0),
            max_true_peak_dbtp: req
                .get("max_true_peak_dbtp")
                .and_then(Value::as_f64)
                .unwrap_or(-1.0),
            auto_fix_low_band_phase: req
                .get("auto_fix_low_band_phase")
                .and_then(Value::as_bool)
                .unwrap_or(true),
        };
        let frames = (sample_rate_hz as usize / 10).max(800);
        let mut stereo = Vec::with_capacity(frames * 2);
        for i in 0..frames {
            let s = (2.0 * std::f32::consts::PI * 1000.0 * i as f32 / sample_rate_hz as f32).sin()
                * 0.25;
            stereo.push(s);
            stereo.push(s);
        }
        let (out, rep) =
            enforce_broadcast_r128_s1_guard(&stereo, &cfg).map_err(|e| e.to_string())?;
        Ok(json!({
            "compliant": rep.compliant,
            "output_samples": out.len(),
            "post_peak_short_term_lufs": rep.post_peak_short_term_lufs,
            "post_true_peak_dbtp": rep.post_true_peak_dbtp,
            "applied_gain_db": rep.applied_gain_db,
            "phase_fix_applied": rep.phase_fix_applied,
        }))
    })
}

/// `#136` — Camera-Original Proxy-to-Master Conform Relinker Audit probe.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_proxy_conform_audit_json(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let reel = req.get("reel_name").and_then(Value::as_str).unwrap_or("A001C001").to_owned();
        let proxies = vec![ProxyClipRecord {
            clip_id: "clip_01".to_owned(),
            reel_name: reel.clone(),
            source_in_tc: "01:00:05:00".to_owned(),
            duration_frames: 120,
            fps_num: 24,
            fps_den: 1,
            drop_frame: false,
        }];
        let masters = vec![MasterMediaRecord {
            master_uri: "camera_raw/A001C001.mov".to_owned(),
            reel_name: reel,
            start_tc: "01:00:00:00".to_owned(),
            total_frames: 1_000,
            fps_num: 24,
            fps_den: 1,
            drop_frame: false,
        }];
        let report =
            audit_proxy_to_master_conform(&proxies, &masters).map_err(|e| e.to_string())?;
        Ok(json!({
            "all_frame_exact": report.all_frame_exact,
            "relinked_count": report.relinked_count,
            "mismatch_count": report.mismatch_count,
            "missing_count": report.missing_count,
        }))
    })
}
