// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! E2E verification for Milestone 25.6 C-ABI FFI endpoints (`#92–#96`).

use std::ffi::{CStr, CString, c_char};
use std::ptr;

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::ffi_m25_pro::{
    capstudio_ale_dailies_json, capstudio_fdn_reverb_json, capstudio_hue_curves_grade_json,
    capstudio_roto_bezier_mask_json, capstudio_take_comping_json,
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
fn m25_pro_all_five_ffi_symbols_succeed_and_fail_closed() {
    let hue = call(capstudio_hue_curves_grade_json, r#"{"hue_shift_turns":0.1,"sat_multiplier":1.3}"#);
    assert_eq!(hue["ok"], true);
    assert_eq!(hue["data"]["wgsl_validated"], true);
    assert!(hue["data"]["cpu_lut_max_diff_lsb"].as_u64().unwrap_or(99) <= 1);
    assert!(hue["data"]["wrap_value_gap"].as_f64().unwrap_or(1.0) <= 1e-5);

    let roto = call(capstudio_roto_bezier_mask_json, r#"{"inner_feather_px":2.0,"outer_feather_px":3.0,"fill_rule":"even_odd"}"#);
    assert_eq!(roto["ok"], true);
    assert_eq!(roto["data"]["fill_rule"], "even_odd");
    assert!(roto["data"]["coverage_ratio"].as_f64().unwrap_or(0.0) > 0.1);

    let fdn = call(capstudio_fdn_reverb_json, r#"{"preset":"tight_room","probe_impulse":true,"ir_duration_s":1.0}"#);
    assert_eq!(fdn["ok"], true);
    assert!(fdn["data"]["measured_rt60_s"].as_f64().is_some());
    assert!(fdn["data"]["late_tail_lr_correlation"].as_f64().unwrap_or(1.0) < 0.35);

    let comp = call(capstudio_take_comping_json, r#"{"active_take":"take_1","swipe_take":"take_2","crossfade_ms":20}"#);
    assert_eq!(comp["ok"], true);
    assert_eq!(comp["data"]["duration_conserved"], true);
    assert_eq!(comp["data"]["segment_count"], 3);
    assert_eq!(comp["data"]["crossfade_count"], 2);

    let ale = call(capstudio_ale_dailies_json, r#"{"emit_roundtrip":true}"#);
    assert_eq!(ale["ok"], true);
    assert_eq!(ale["data"]["row_count"], 2);
    assert_eq!(ale["data"]["cdl_row_count"], 2);
    assert_eq!(ale["data"]["roundtrip_ok"], true);
    assert_eq!(ale["data"]["first_scene"], "14A");

    // Negative / null / malformed fail-closed matrix.
    let fns: [unsafe extern "C" fn(*const c_char) -> *mut c_char; 5] = [
        capstudio_hue_curves_grade_json,
        capstudio_roto_bezier_mask_json,
        capstudio_fdn_reverb_json,
        capstudio_take_comping_json,
        capstudio_ale_dailies_json,
    ];
    for f in fns {
        assert_eq!(call_null(f)["ok"], false);
        assert_eq!(call(f, "{malformed")["ok"], false);
    }
    assert_eq!(call(capstudio_hue_curves_grade_json, r#"{"width":9999}"#)["ok"], false);
    assert_eq!(call(capstudio_fdn_reverb_json, r#"{"preset":"unknown_space"}"#)["ok"], false);
    assert_eq!(call(capstudio_take_comping_json, r#"{"swipe_take":"missing_take"}"#)["ok"], false);
    assert_eq!(call(capstudio_ale_dailies_json, r#"{"ale_text":"Heading\nFPS\t24\n"}"#)["ok"], false);
}
