// SPDX-License-Identifier: Apache-2.0

use std::ffi::{CStr, CString};

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::{
    capstudio_temporal_magic_erase_json, capstudio_viral_fx_pack_json,
};
use serde_json::{Value, json};

fn take_json(ptr: *mut std::ffi::c_char) -> Value {
    assert!(!ptr.is_null());
    let s = unsafe { CStr::from_ptr(ptr) }.to_str().expect("utf8").to_owned();
    unsafe { capstudio_string_free(ptr) };
    serde_json::from_str(&s).expect("valid json")
}

#[test]
fn ffi_temporal_magic_erase_succeeds_and_fails_closed() {
    let req = CString::new(
        json!({
            "width": 32,
            "height": 32,
            "use_temporal_neighbor": true,
            "boxes": [{"x": 0.375, "y": 0.375, "width": 0.25, "height": 0.25}]
        })
        .to_string(),
    )
    .expect("cstr");
    let out = take_json(unsafe { capstudio_temporal_magic_erase_json(req.as_ptr()) });
    assert_eq!(out["ok"], true);
    assert!(out["data"]["temporal_filled_pixels"].as_u64().unwrap_or(0) >= 64);

    let err = take_json(unsafe { capstudio_temporal_magic_erase_json(std::ptr::null()) });
    assert_eq!(err["ok"], false);
}

#[test]
fn ffi_viral_fx_pack_validates_wgsl_and_applies_presets() {
    let req = CString::new(
        json!({
            "width": 32,
            "height": 32,
            "preset": "cyber_glitch",
            "time_sec": 0.75
        })
        .to_string(),
    )
    .expect("cstr");
    let out = take_json(unsafe { capstudio_viral_fx_pack_json(req.as_ptr()) });
    assert_eq!(out["ok"], true);
    assert_eq!(out["wgsl_validated"], true);
    assert!(out["data"]["active_effect_count"].as_u64().unwrap_or(0) >= 2);
    assert!(out["data"]["mean_abs_delta_rgb"].as_f64().unwrap_or(0.0) > 0.5);

    let bad = CString::new(json!({"preset": "unknown_fx"}).to_string()).expect("cstr");
    let err = take_json(unsafe { capstudio_viral_fx_pack_json(bad.as_ptr()) });
    assert_eq!(err["ok"], false);
}
