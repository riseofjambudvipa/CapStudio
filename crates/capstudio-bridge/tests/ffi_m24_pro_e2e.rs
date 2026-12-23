// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! E2E verification for Milestone 24.6 C-ABI FFI endpoints (`#87–#91`).

use std::ffi::{CStr, CString, c_char};
use std::ptr;

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::ffi_m24_pro::{
    capstudio_bwf_ixml_meta_json, capstudio_guided_matte_refine_json,
    capstudio_lens_distortion_json, capstudio_phase_vocoder_stretch_json,
    capstudio_reconform_diff_json,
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
fn m24_pro_all_five_ffi_symbols_succeed_and_fail_closed() {
    let lens = call(capstudio_lens_distortion_json, r#"{"k1":-0.2,"auto_crop_black_borders":true}"#);
    assert_eq!(lens["ok"], true);
    assert_eq!(lens["data"]["wgsl_validated"], true);
    assert_eq!(lens["data"]["out_of_bounds_pixels"], 0);

    let matte = call(capstudio_guided_matte_refine_json, r#"{"radius":4,"guidance_mode":"rgb"}"#);
    assert_eq!(matte["ok"], true);
    assert!(matte["data"]["mean_alpha_after"].as_f64().is_some());

    let pvoc = call(capstudio_phase_vocoder_stretch_json, r#"{"stretch_ratio":1.5,"pitch_semitones":4.0}"#);
    assert_eq!(pvoc["ok"], true);
    assert_eq!(pvoc["data"]["output_len"], 6_144);

    let diff = call(capstudio_reconform_diff_json, r#"{}"#);
    assert_eq!(diff["ok"], true);
    assert_eq!(diff["data"]["frame_conservation_ok"], true);
    assert_eq!(diff["data"]["old_duration"], 220);
    assert_eq!(diff["data"]["new_duration"], 244);

    let bwf = call(capstudio_bwf_ixml_meta_json, r#"{"scene":"22B","take":"4","time_reference":5000000000}"#);
    assert_eq!(bwf["ok"], true);
    assert_eq!(bwf["data"]["bext_version"], 2);
    assert_eq!(bwf["data"]["roundtrip_ok"], true);
    assert_eq!(bwf["data"]["scene"], "22B");

    // Negative / null / malformed fail-closed matrix.
    let fns: [unsafe extern "C" fn(*const c_char) -> *mut c_char; 5] = [
        capstudio_lens_distortion_json,
        capstudio_guided_matte_refine_json,
        capstudio_phase_vocoder_stretch_json,
        capstudio_reconform_diff_json,
        capstudio_bwf_ixml_meta_json,
    ];
    for f in fns {
        assert_eq!(call_null(f)["ok"], false);
        assert_eq!(call(f, "{malformed")["ok"], false);
    }
    assert_eq!(call(capstudio_lens_distortion_json, r#"{"width":9999}"#)["ok"], false);
    assert_eq!(call(capstudio_phase_vocoder_stretch_json, r#"{"stretch_ratio":9.0}"#)["ok"], false);
}
