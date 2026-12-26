// SPDX-License-Identifier: Apache-2.0

//! Milestone 33.5 E2E tests — Panic-safe C-ABI FFI (`#129–#132`).

use std::ffi::{CStr, CString};

use capstudio_bridge::{
    capstudio_batch_repurpose_json, capstudio_deflicker_pip_json,     capstudio_spring_motion_json, capstudio_ttml_chapters_json,
};
use capstudio_bridge::ffi_abi::capstudio_string_free;
use serde_json::Value;

fn call_ffi(
    f: extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_char,
    payload: &str,
) -> Value {
    let c_in = CString::new(payload).expect("valid cstr");
    let raw = f(c_in.as_ptr());
    assert!(!raw.is_null());
    let text = unsafe { CStr::from_ptr(raw) }.to_str().expect("utf8").to_owned();
    unsafe { capstudio_string_free(raw) };
    serde_json::from_str(&text).expect("valid json")
}

#[test]
fn m33_ffi_symbols_129_to_132_roundtrip_and_fail_closed() {
    let r129 = call_ffi(capstudio_spring_motion_json, r#"{"stiffness":100,"damping":4,"time_sec":0.25}"#);
    assert_eq!(r129["ok"], true);
    assert_eq!(r129["data"]["regime"], "Underdamped");

    let r130 = call_ffi(capstudio_ttml_chapters_json, r#"{"language":"en","caption_text":"Hi"}"#);
    assert_eq!(r130["ok"], true);
    assert_eq!(r130["data"]["ttml_valid"], true);
    assert_eq!(r130["data"]["chpl_bytes"], 44);

    let r131 = call_ffi(capstudio_batch_repurpose_json, r#"{"max_clips":2}"#);
    assert_eq!(r131["ok"], true);
    assert_eq!(r131["data"]["delivery_count"], 3);

    let r132 = call_ffi(capstudio_deflicker_pip_json, r#"{"width":16,"height":16,"enabled":false}"#);
    assert_eq!(r132["ok"], true);
    assert_eq!(r132["data"]["wgsl_valid"], true);
    assert_eq!(r132["data"]["bypass_exact"], true);

    // Null pointer fails closed with ok=false
    let null_ptr = capstudio_spring_motion_json(std::ptr::null());
    let null_text = unsafe { CStr::from_ptr(null_ptr) }.to_str().expect("utf8").to_owned();
    unsafe { capstudio_string_free(null_ptr) };
    let v: Value = serde_json::from_str(&null_text).expect("json");
    assert_eq!(v["ok"], false);
}
