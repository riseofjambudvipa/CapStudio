// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! E2E verification for Milestone 26.6 C-ABI FFI endpoints (`#97–#101`).

use std::ffi::{CStr, CString, c_char};
use std::ptr;

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::ffi_m26_pro::{
    capstudio_audio_restore_json, capstudio_color_wheels_grade_json,
    capstudio_imf_package_validate_json, capstudio_telea_inpaint_json,
    capstudio_tempo_map_eval_json,
};
use serde_json::Value;

fn call(func: unsafe extern "C" fn(*const c_char) -> *mut c_char, payload: &str) -> Value {
    let c = CString::new(payload).expect("valid cstr");
    let raw = unsafe { func(c.as_ptr()) };
    assert!(!raw.is_null(), "FFI returned null");
    let text = unsafe { CStr::from_ptr(raw) }.to_str().expect("utf8").to_owned();
    unsafe { capstudio_string_free(raw) };
    serde_json::from_str(&text).expect("valid JSON envelope")
}

fn call_null(func: unsafe extern "C" fn(*const c_char) -> *mut c_char) -> Value {
    let raw = unsafe { func(ptr::null()) };
    assert!(!raw.is_null());
    let text = unsafe { CStr::from_ptr(raw) }.to_str().expect("utf8").to_owned();
    unsafe { capstudio_string_free(raw) };
    serde_json::from_str(&text).expect("valid JSON envelope")
}

#[test]
fn m26_pro_all_five_ffi_symbols_succeed_and_fail_closed() {
    // #97 Color wheels grade (graded + CAT16 + identity bypass).
    let cw = call(capstudio_color_wheels_grade_json, r#"{"temperature_k":5200.0,"adaptation":"cat16","gain_y":1.15}"#);
    assert_eq!(cw["ok"], true);
    assert_eq!(cw["data"]["wgsl_validated"], true);
    assert_eq!(cw["data"]["adaptation"], "cat16");
    assert_eq!(cw["data"]["identity_bypass"], false);
    assert_eq!(cw["data"]["pixels_processed"], 256);
    assert_eq!(cw["data"]["output_bytes"], 1024);
    assert!(cw["data"]["mean_luma_delta"].as_f64().unwrap_or(0.0).abs() > 0.001);

    let cw_id = call(capstudio_color_wheels_grade_json, r#"{"temperature_k":6504.0}"#);
    assert_eq!(cw_id["ok"], true);
    assert_eq!(cw_id["data"]["identity_bypass"], true);

    // #98 Telea inpaint.
    let tel = call(capstudio_telea_inpaint_json, r#"{"width":24,"height":24,"epsilon_radius":5,"mask_dilate_px":1}"#);
    assert_eq!(tel["ok"], true);
    assert_eq!(tel["data"]["masked_pixels"], 16);
    assert_eq!(tel["data"]["unmasked_preserved"], true);
    assert_eq!(tel["data"]["output_bytes"], 24 * 24 * 4);
    assert!(tel["data"]["roi_pixels"].as_u64().unwrap_or(0) > 16);

    // #99 Audio restoration.
    let aud = call(capstudio_audio_restore_json, r#"{"sample_rate_hz":48000,"channels":1,"dehum_hz":50.0,"dehum_harmonics":4}"#);
    assert_eq!(aud["ok"], true);
    assert_eq!(aud["data"]["samples_processed"], 12_000);
    assert_eq!(aud["data"]["dehum_applied"], true);
    assert_eq!(aud["data"]["deplosive_applied"], true);
    assert!(aud["data"]["clicks_repaired"].as_u64().unwrap_or(0) >= 1);
    assert!(aud["data"]["peak_abs"].as_f64().unwrap_or(99.0) <= 2.0);

    // #100 Tempo map evaluation.
    let tm = call(capstudio_tempo_map_eval_json, r#"{"base_bpm":120.0,"target_bpm":140.0,"curve":"linear","ramp_end_sec":10.0,"query_sec":5.0,"grid_division":"eighth_triplet"}"#);
    assert_eq!(tm["ok"], true);
    assert_eq!(tm["data"]["ppqn"], 960);
    assert!((tm["data"]["bpm_at_query"].as_f64().unwrap_or(0.0) - 130.0).abs() < 1e-6);
    assert!(tm["data"]["roundtrip_tick_error"].as_i64().unwrap_or(99) <= 1);

    // #101 IMF package validation (SHA-256 clean, SHA-1 clean, tamper fail).
    let imf = call(capstudio_imf_package_validate_json, r#"{"hash_algorithm":"sha256"}"#);
    assert_eq!(imf["ok"], true);
    assert_eq!(imf["data"]["valid"], true);
    assert_eq!(imf["data"]["error_count"], 0);
    assert_eq!(imf["data"]["asset_count"], 1);
    assert_eq!(imf["data"]["segment_count"], 1);

    let imf_sha1 = call(capstudio_imf_package_validate_json, r#"{"hash_algorithm":"sha1"}"#);
    assert_eq!(imf_sha1["ok"], true);
    assert_eq!(imf_sha1["data"]["valid"], true);

    let imf_tamper = call(capstudio_imf_package_validate_json, r#"{"hash_algorithm":"sha256","tamper_test":true}"#);
    assert_eq!(imf_tamper["ok"], true);
    assert_eq!(imf_tamper["data"]["valid"], false);
    assert!(imf_tamper["data"]["error_count"].as_u64().unwrap_or(0) >= 1);

    // Negative / null / malformed / XXE fail-closed matrix.
    let fns: [unsafe extern "C" fn(*const c_char) -> *mut c_char; 5] = [
        capstudio_color_wheels_grade_json,
        capstudio_telea_inpaint_json,
        capstudio_audio_restore_json,
        capstudio_tempo_map_eval_json,
        capstudio_imf_package_validate_json,
    ];
    for f in fns {
        assert_eq!(call_null(f)["ok"], false);
        assert_eq!(call(f, "{malformed")["ok"], false);
        assert_eq!(call(f, "   ")["ok"], false);
    }
    assert_eq!(call(capstudio_color_wheels_grade_json, r#"{"width":9999}"#)["ok"], false);
    assert_eq!(call(capstudio_color_wheels_grade_json, r#"{"adaptation":"invalid"}"#)["ok"], false);
    assert_eq!(call(capstudio_telea_inpaint_json, r#"{"epsilon_radius":99}"#)["ok"], false);
    assert_eq!(call(capstudio_audio_restore_json, r#"{"sample_rate_hz":100}"#)["ok"], false);
    assert_eq!(call(capstudio_tempo_map_eval_json, r#"{"curve":"bounce"}"#)["ok"], false);
    assert_eq!(call(capstudio_tempo_map_eval_json, r#"{"base_bpm":0.0}"#)["ok"], false);
    assert_eq!(call(capstudio_imf_package_validate_json, r#"{"hash_algorithm":"md5"}"#)["ok"], false);
    let xxe = r#"{"asset_map_xml":"<!DOCTYPE foo [<!ENTITY xxe SYSTEM \"file:///etc/passwd\">]><AssetMap/>","pkl_xml":"<PackingList/>","cpl_xml":"<CompositionPlaylist/>"}"#;
    assert_eq!(call(capstudio_imf_package_validate_json, xxe)["ok"], false);
}
