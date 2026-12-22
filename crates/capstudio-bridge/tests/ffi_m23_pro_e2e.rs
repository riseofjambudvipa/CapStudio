// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end positive and fail-closed negative tests for the 5 Milestone 23.6
//! C-ABI FFI exports in `capstudio_bridge::ffi_m23_pro` (`#82–#86`).

use std::ffi::{CStr, CString, c_char};
use std::ptr;

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::ffi_contract::MAX_FFI_PAYLOAD_BYTES;
use capstudio_bridge::ffi_m23_pro::{
    capstudio_caption_compliance_json, capstudio_dynamic_eq_isolate_json,
    capstudio_gyro_stabilize_json, capstudio_lut_cube_cie_json, capstudio_multicam_sync_json,
};
use serde_json::{Value, json};

fn cstr(s: &str) -> CString {
    CString::new(s).expect("test JSON must not contain NUL")
}

fn take_json(ptr_out: *mut c_char) -> Value {
    assert!(!ptr_out.is_null(), "FFI returned null pointer");
    let raw = unsafe { CStr::from_ptr(ptr_out) }.to_str().expect("valid UTF-8").to_owned();
    unsafe { capstudio_string_free(ptr_out) };
    serde_json::from_str(&raw).expect("valid JSON")
}

fn assert_err(val: &Value, ctx: &str) {
    assert_eq!(val["ok"], false, "{ctx}: expected ok=false, got {val}");
    assert!(!val["error"].as_str().unwrap_or_default().is_empty(), "{ctx}: empty error: {val}");
}

#[test]
fn m23_all_five_symbols_fail_closed_on_null_utf8_malformed_empty_and_oversized() {
    let bad_utf8: [u8; 3] = [0xFF, 0xFE, 0x00];
    let bad_utf8_ptr = bad_utf8.as_ptr().cast::<c_char>();
    let bad_json = cstr("{not_valid_json");
    let empty_json = cstr("   ");
    let oversized = cstr(&"a".repeat(MAX_FFI_PAYLOAD_BYTES + 1));

    let exports: [(&str, unsafe extern "C" fn(*const c_char) -> *mut c_char); 5] = [
        ("capstudio_multicam_sync_json", capstudio_multicam_sync_json),
        ("capstudio_lut_cube_cie_json", capstudio_lut_cube_cie_json),
        ("capstudio_gyro_stabilize_json", capstudio_gyro_stabilize_json),
        ("capstudio_dynamic_eq_isolate_json", capstudio_dynamic_eq_isolate_json),
        ("capstudio_caption_compliance_json", capstudio_caption_compliance_json),
    ];

    for (name, func) in exports {
        assert_err(&take_json(unsafe { func(ptr::null()) }), &format!("{name}:null"));
        assert_err(&take_json(unsafe { func(bad_utf8_ptr) }), &format!("{name}:utf8"));
        assert_err(&take_json(unsafe { func(bad_json.as_ptr()) }), &format!("{name}:bad_json"));
        assert_err(&take_json(unsafe { func(empty_json.as_ptr()) }), &format!("{name}:empty"));
        assert_err(&take_json(unsafe { func(oversized.as_ptr()) }), &format!("{name}:oversized"));
    }
}

#[test]
fn multicam_sync_default_custom_and_invalid() {
    let def_req = cstr("{}");
    let resp = take_json(unsafe { capstudio_multicam_sync_json(def_req.as_ptr()) });
    assert_eq!(resp["ok"], true, "{resp}");
    assert_eq!(resp["data"]["accepted"], true, "{resp}");
    assert_eq!(resp["data"]["status"], "accepted");
    assert!(resp["data"]["psr"].as_f64().unwrap_or(0.0) >= 6.0);
    assert!(resp["data"]["window_count"].as_u64().unwrap_or(0) >= 1);
    let delay = resp["data"]["delay_samples"].as_f64().unwrap_or(0.0);
    assert!((delay - 12.5).abs() < 1.5, "unexpected delay {delay}");
    assert!(resp["data"]["delay_ms"].as_f64().is_some());
    assert!(resp["data"]["drift_ppm"].as_f64().is_some());

    let custom = cstr(&json!({
        "sample_rate_hz": 48000, "delay_samples": 6.0, "drift_ppm": 10.0, "min_psr": 5.0
    }).to_string());
    let cresp = take_json(unsafe { capstudio_multicam_sync_json(custom.as_ptr()) });
    assert_eq!(cresp["ok"], true, "{cresp}");

    let half_pair = cstr(&json!({"reference_samples": [0.1, 0.2]}).to_string());
    assert_err(&take_json(unsafe { capstudio_multicam_sync_json(half_pair.as_ptr()) }), "sync:half");

    let bad_psr = cstr(&json!({"min_psr": 0.0}).to_string());
    assert_err(&take_json(unsafe { capstudio_multicam_sync_json(bad_psr.as_ptr()) }), "sync:bad_psr");
}

#[test]
fn lut_cube_cie_default_custom_and_invalid() {
    let def_req = cstr("{}");
    let resp = take_json(unsafe { capstudio_lut_cube_cie_json(def_req.as_ptr()) });
    assert_eq!(resp["ok"], true, "{resp}");
    assert_eq!(resp["data"]["title"], "CapStudio M23 Identity");
    assert_eq!(resp["data"]["lut_size"], 2);
    assert_eq!(resp["data"]["is_3d"], true);
    assert_eq!(resp["data"]["wgsl_validated"], true);
    assert_eq!(resp["data"]["gamut"], "rec709");
    assert!(resp["data"]["sample_count"].as_u64().unwrap_or(0) > 0);
    assert!(resp["data"]["xy_nonzero_bins"].as_u64().unwrap_or(0) > 0);
    assert!(resp["data"]["uv_nonzero_bins"].as_u64().unwrap_or(0) > 0);

    let p3 = cstr(&json!({"gamut": "display_p3", "input_is_srgb": false, "samples": [[0.2, 0.5, 0.8]]}).to_string());
    let p3_resp = take_json(unsafe { capstudio_lut_cube_cie_json(p3.as_ptr()) });
    assert_eq!(p3_resp["ok"], true, "{p3_resp}");
    assert_eq!(p3_resp["data"]["gamut"], "display_p3");

    let bad_gamut = cstr(&json!({"gamut": "adobe_rgb"}).to_string());
    assert_err(&take_json(unsafe { capstudio_lut_cube_cie_json(bad_gamut.as_ptr()) }), "lut:bad_gamut");
}

#[test]
fn gyro_stabilize_default_irls_and_invalid() {
    let def_req = cstr("{}");
    let resp = take_json(unsafe { capstudio_gyro_stabilize_json(def_req.as_ptr()) });
    assert_eq!(resp["ok"], true, "{resp}");
    assert_eq!(resp["data"]["smoother"], "savitzky_golay");
    assert_eq!(resp["data"]["within_max_zoom"], true);
    assert_eq!(resp["data"]["hemisphere_continuous"], true);
    assert_eq!(resp["data"]["scanline_count"], 8);
    assert!(resp["data"]["frame_count"].as_u64().unwrap_or(0) >= 16);
    assert!(resp["data"]["auto_zoom"].as_f64().unwrap_or(0.0) >= 1.0);
    assert!(resp["data"]["jitter_reduction_pct"].as_f64().unwrap_or(0.0) > 0.0);

    let irls = cstr(&json!({"smoother": "irls_tripod", "max_zoom": 1.25, "scanline_count": 4}).to_string());
    let irls_resp = take_json(unsafe { capstudio_gyro_stabilize_json(irls.as_ptr()) });
    assert_eq!(irls_resp["ok"], true, "{irls_resp}");
    assert_eq!(irls_resp["data"]["smoother"], "irls_tripod");
    assert_eq!(irls_resp["data"]["scanline_count"], 4);

    let bad_order = cstr(&json!({"sg_order": 3}).to_string());
    assert_err(&take_json(unsafe { capstudio_gyro_stabilize_json(bad_order.as_ptr()) }), "gyro:bad_order");

    let bad_smoother = cstr(&json!({"smoother": "kalman"}).to_string());
    assert_err(&take_json(unsafe { capstudio_gyro_stabilize_json(bad_smoother.as_ptr()) }), "gyro:bad_smoother");
}

#[test]
fn dynamic_eq_isolate_default_custom_and_invalid() {
    let def_req = cstr("{}");
    let resp = take_json(unsafe { capstudio_dynamic_eq_isolate_json(def_req.as_ptr()) });
    assert_eq!(resp["ok"], true, "{resp}");
    assert!(resp["data"]["sample_count"].as_u64().unwrap_or(0) > 0);
    assert_eq!(resp["data"]["denormals_flushed"], true);
    assert_eq!(resp["data"]["all_finite"], true);
    assert!(resp["data"]["eq_max_gain_reduction_db"].as_f64().unwrap_or(0.0) >= 0.0);
    assert!(resp["data"]["deess_max_reduction_db"].as_f64().unwrap_or(0.0) >= 0.0);
    assert!(resp["data"]["snr_improvement_db"].as_f64().is_some());

    let custom = cstr(&json!({
        "sample_rate_hz": 44100, "eq_freq_hz": 2500.0, "eq_threshold_db": -20.0,
        "eq_max_cut_db": 6.0, "deess_threshold_db": -10.0, "isolate_strength": 2.0, "spectral_floor_beta": 0.02
    }).to_string());
    assert_eq!(take_json(unsafe { capstudio_dynamic_eq_isolate_json(custom.as_ptr()) })["ok"], true);

    let bad_sr = cstr(&json!({"sample_rate_hz": 1000}).to_string());
    assert_err(&take_json(unsafe { capstudio_dynamic_eq_isolate_json(bad_sr.as_ptr()) }), "eq:bad_sr");
}

#[test]
fn caption_compliance_multilingual_standards_and_invalid() {
    let def_req = cstr("{}");
    let resp = take_json(unsafe { capstudio_caption_compliance_json(def_req.as_ptr()) });
    assert_eq!(resp["ok"], true, "{resp}");
    assert_eq!(resp["data"]["standard"], "netflix_timed_text");
    assert_eq!(resp["data"]["cue_count"], 3);
    assert_eq!(resp["data"]["devanagari_intact"], true);
    assert_eq!(resp["data"]["arabic_bidi_isolated"], true);
    assert!(resp["data"]["violation_count"].as_u64().unwrap_or(0) > 0);
    assert!(resp["data"]["fixed_cue_count"].as_u64().unwrap_or(0) > 0);
    assert!(resp["data"]["passed_after_fix"].as_bool().is_some());

    let ebu = cstr(&json!({"standard": "ebu_tt_d", "fps": 25.0, "auto_fix": true}).to_string());
    let ebu_resp = take_json(unsafe { capstudio_caption_compliance_json(ebu.as_ptr()) });
    assert_eq!(ebu_resp["ok"], true, "{ebu_resp}");
    assert_eq!(ebu_resp["data"]["standard"], "ebu_tt_d");

    let bad_std = cstr(&json!({"standard": "unknown_std"}).to_string());
    assert_err(&take_json(unsafe { capstudio_caption_compliance_json(bad_std.as_ptr()) }), "cap:bad_std");
}
