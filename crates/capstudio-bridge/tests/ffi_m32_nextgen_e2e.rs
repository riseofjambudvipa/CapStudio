// SPDX-License-Identifier: Apache-2.0

use std::ffi::{CStr, CString};

use capstudio_bridge::{
    capstudio_dialogue_polish_json, capstudio_gaze_mls_warp_json,
    capstudio_split_wipe_kawase_json, capstudio_viral_highlights_json, ffi_abi::capstudio_string_free,
};
use serde_json::Value;

fn call_json(
    f: extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_char,
    payload: &str,
) -> Value {
    let c = CString::new(payload).expect("valid cstr");
    let ptr = f(c.as_ptr());
    assert!(!ptr.is_null());
    let text = unsafe { CStr::from_ptr(ptr) }.to_str().expect("utf8").to_owned();
    unsafe { capstudio_string_free(ptr) };
    serde_json::from_str(&text).expect("valid json")
}

#[test]
fn m32_nextgen_four_ffi_exports_succeed_and_fail_closed_on_null() {
    let wipe = call_json(
        capstudio_split_wipe_kawase_json,
        r#"{"width":16,"height":16,"overlay_mode":"false_color","export_mode":true}"#,
    );
    assert_eq!(wipe["ok"], true);
    assert_eq!(wipe["data"]["wgsl_valid"], true);
    assert_eq!(wipe["data"]["report"]["export_overlay_suppressed"], true);

    let gaze = call_json(
        capstudio_gaze_mls_warp_json,
        r#"{"width":64,"height":48,"shift_x_px":4.0,"strength":0.8}"#,
    );
    assert_eq!(gaze["ok"], true);
    assert_eq!(gaze["data"]["report"]["bypassed"], false);

    let dial = call_json(
        capstudio_dialogue_polish_json,
        r#"{"sample_rate":48000,"frames":4800,"target_lufs":-16.0}"#,
    );
    assert_eq!(dial["ok"], true);
    assert_eq!(dial["data"]["output_samples"], 4800);

    let hl = call_json(capstudio_viral_highlights_json, "{}");
    assert_eq!(hl["ok"], true);
    assert_eq!(hl["data"]["plan"]["selected_clips"].as_array().expect("arr").len(), 2);

    // Null pointer fail-closed check.
    let err_ptr = capstudio_split_wipe_kawase_json(std::ptr::null());
    let err_txt = unsafe { CStr::from_ptr(err_ptr) }.to_str().expect("utf8").to_owned();
    unsafe { capstudio_string_free(err_ptr) };
    let err_json: Value = serde_json::from_str(&err_txt).expect("json");
    assert_eq!(err_json["ok"], false);
}
