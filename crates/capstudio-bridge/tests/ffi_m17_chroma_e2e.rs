// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use std::ffi::{CStr, CString};

use capstudio_bridge::{capstudio_chroma_key_preview_json, ffi_abi::capstudio_string_free};
use serde_json::{Value, json};

fn call_chroma_key(payload: &str) -> Value {
    let c_req = CString::new(payload).expect("valid CString");
    let raw = unsafe { capstudio_chroma_key_preview_json(c_req.as_ptr()) };
    assert!(!raw.is_null(), "FFI must never return null");
    let text = unsafe { CStr::from_ptr(raw) }
        .to_str()
        .expect("valid UTF-8")
        .to_owned();
    unsafe { capstudio_string_free(raw) };
    serde_json::from_str(&text).expect("valid JSON")
}

#[test]
fn chroma_key_green_and_blue_screen_synthetic_preview_roundtrip() {
    let green = call_chroma_key(
        &json!({
            "preset": "green",
            "similarity": 0.25,
            "smoothness": 0.10,
            "despill_strength": 0.85,
            "light_wrap_strength": 0.30,
            "edge_gamma": 1.0,
            "validate_wgsl": true
        })
        .to_string(),
    );
    assert_eq!(green["ok"], Value::Bool(true), "green={green}");
    let data = &green["data"];
    assert_eq!(data["preset"], "green");
    assert_eq!(data["wgsl_validated"], Value::Bool(true));
    assert_eq!(data["width"], 32);
    assert_eq!(data["height"], 18);
    assert_eq!(data["sample_pixels_rgba"].as_array().unwrap().len(), 32);
    assert!(data["keyed_transparent_ratio"].as_f64().unwrap() > 0.30);
    assert!(data["foreground_preserved_ratio"].as_f64().unwrap() > 0.15);
    assert!(data["edge_spill_reduction_pct"].as_f64().unwrap() > 10.0);

    let blue = call_chroma_key(
        &json!({
            "preset": "blue",
            "despill_strength": 0.90,
            "light_wrap_strength": 0.40
        })
        .to_string(),
    );
    assert_eq!(blue["ok"], Value::Bool(true), "blue={blue}");
    assert_eq!(blue["data"]["preset"], "blue");
    assert_eq!(blue["data"]["uniforms"]["key_rgb"], json!([0.0, 0.0, 1.0]));
    assert!(blue["data"]["keyed_transparent_ratio"].as_f64().unwrap() > 0.30);
}

#[test]
fn chroma_key_explicit_rgba8_buffers_and_custom_key_succeed() {
    // 2x1 frame: pixel 0 is pure green (keys to bg red), pixel 1 is skin tone (preserved).
    let fg: Vec<u8> = vec![0, 255, 0, 255, 220, 160, 130, 255];
    let bg: Vec<u8> = vec![240, 20, 30, 255, 10, 20, 40, 255];
    let resp = call_chroma_key(
        &json!({
            "preset": "custom",
            "key_rgb": [0.0, 1.0, 0.0],
            "width": 2,
            "height": 1,
            "fg_rgba": fg,
            "bg_rgba": bg,
            "despill_strength": 0.5,
            "light_wrap_strength": 0.0
        })
        .to_string(),
    );
    assert_eq!(resp["ok"], Value::Bool(true), "resp={resp}");
    let data = &resp["data"];
    assert_eq!(data["pixel_count"], 2);
    assert!((data["keyed_transparent_ratio"].as_f64().unwrap() - 0.5).abs() < 1e-6);
    assert!((data["foreground_preserved_ratio"].as_f64().unwrap() - 0.5).abs() < 1e-6);
}

#[test]
fn chroma_key_fails_closed_on_null_bad_json_and_out_of_bounds() {
    let raw_null = unsafe { capstudio_chroma_key_preview_json(std::ptr::null()) };
    assert!(!raw_null.is_null());
    let null_text = unsafe { CStr::from_ptr(raw_null) }
        .to_str()
        .expect("utf8")
        .to_owned();
    unsafe { capstudio_string_free(raw_null) };
    let null_json: Value = serde_json::from_str(&null_text).expect("json");
    assert_eq!(null_json["ok"], Value::Bool(false));

    for bad in [
        "",
        "{invalid",
        &json!({"preset": "magenta"}).to_string(),
        &json!({"preset": "green", "similarity": 2.5}).to_string(),
        &json!({"preset": "green", "smoothness": 0.0}).to_string(),
        &json!({"preset": "green", "despill_strength": -0.2}).to_string(),
        &json!({"preset": "green", "light_wrap_strength": 1.5}).to_string(),
        &json!({"preset": "green", "edge_gamma": 9.0}).to_string(),
        &json!({"preset": "green", "width": 0, "height": 18}).to_string(),
        &json!({"preset": "green", "width": 512, "height": 512}).to_string(),
        &json!({"preset": "green", "width": 2, "height": 2, "fg_rgba": [0, 0], "bg_rgba": [0, 0]}).to_string(),
    ] {
        let resp = call_chroma_key(bad);
        assert_eq!(resp["ok"], Value::Bool(false), "expected fail-closed for {bad}: {resp}");
    }
}
