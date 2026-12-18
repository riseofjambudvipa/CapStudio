// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use std::ffi::{CStr, CString};

use capstudio_bridge::capstudio_color_match_oklab_json;
use capstudio_bridge::ffi_abi::capstudio_string_free;
use serde_json::{Value, json};

fn call_color_match(req: &Value) -> Value {
    let c_req = CString::new(req.to_string()).expect("valid json cstr");
    let raw = unsafe { capstudio_color_match_oklab_json(c_req.as_ptr()) };
    assert!(!raw.is_null());
    let text = unsafe { CStr::from_ptr(raw) }
        .to_str()
        .expect("utf8")
        .to_string();
    unsafe { capstudio_string_free(raw) };
    serde_json::from_str(&text).expect("valid response json")
}

#[test]
fn color_match_synthetic_presets_validate_wgsl_and_reduce_delta_e() {
    for preset in ["warm_to_cool", "cool_to_warm", "studio_interview", "custom"] {
        let resp = call_color_match(&json!({
            "preset": preset,
            "strength": 0.9,
            "luma_weight": 0.75,
            "skin_protection": 0.85,
            "skin_hue_tolerance": 0.28,
            "width": 24,
            "height": 16,
            "validate_wgsl": true
        }));
        assert_eq!(resp["ok"], true, "preset {preset} failed: {resp}");
        let data = &resp["data"];
        assert_eq!(data["preset"], preset);
        assert_eq!(data["wgsl_validated"], true);
        assert_eq!(data["pixel_count"], 24 * 16);
        assert!(data["mean_delta_e_before"].as_f64().unwrap() > 0.02);
        assert!(
            data["mean_delta_e_after"].as_f64().unwrap()
                < data["mean_delta_e_before"].as_f64().unwrap(),
            "preset {preset} should reduce delta E"
        );
        assert!(data["delta_e_reduction_pct"].as_f64().unwrap() > 10.0);
        assert!(data["skin_pixel_ratio"].as_f64().unwrap() > 0.10);
        assert_eq!(data["matched_sample_rgba"].as_array().unwrap().len(), 18);
    }
}

#[test]
fn color_match_explicit_rgba8_buffers_and_skin_protection_comparison() {
    // 4x2 frame: left half skin tone, right half warm background; reference is cool blue.
    let mut src = Vec::with_capacity(8 * 4);
    let mut reference = Vec::with_capacity(8 * 4);
    for idx in 0..8 {
        if idx % 4 < 2 {
            src.extend_from_slice(&[214, 158, 128, 255]);
        } else {
            src.extend_from_slice(&[206, 140, 88, 255]);
        }
        reference.extend_from_slice(&[64, 122, 188, 255]);
    }

    let unprot = call_color_match(&json!({
        "preset": "custom",
        "strength": 1.0,
        "luma_weight": 0.8,
        "skin_protection": 0.0,
        "width": 4,
        "height": 2,
        "src_rgba": src,
        "ref_rgba": reference,
    }));
    let prot = call_color_match(&json!({
        "preset": "custom",
        "strength": 1.0,
        "luma_weight": 0.8,
        "skin_protection": 1.0,
        "width": 4,
        "height": 2,
        "src_rgba": src,
        "ref_rgba": reference,
    }));

    assert_eq!(unprot["ok"], true);
    assert_eq!(prot["ok"], true);
    let skin_unprot = unprot["data"]["skin_delta_e_after"].as_f64().unwrap();
    let skin_prot = prot["data"]["skin_delta_e_after"].as_f64().unwrap();
    assert!(
        skin_prot < skin_unprot * 0.25,
        "skin_protection=1.0 ({skin_prot}) must drastically reduce skin shift vs 0.0 ({skin_unprot})"
    );
}

#[test]
fn color_match_fails_closed_on_null_bad_json_and_out_of_bounds() {
    let null_ptr = unsafe { capstudio_color_match_oklab_json(std::ptr::null()) };
    assert!(!null_ptr.is_null());
    let null_text = unsafe { CStr::from_ptr(null_ptr) }.to_str().unwrap().to_string();
    unsafe { capstudio_string_free(null_ptr) };
    let null_json: Value = serde_json::from_str(&null_text).unwrap();
    assert_eq!(null_json["ok"], false);

    let bad_preset = call_color_match(&json!({"preset": "neon_cyberpunk"}));
    assert_eq!(bad_preset["ok"], false);

    let bad_dims = call_color_match(&json!({"preset": "warm_to_cool", "width": 0, "height": 16}));
    assert_eq!(bad_dims["ok"], false);

    let oversized = call_color_match(&json!({"preset": "warm_to_cool", "width": 512, "height": 16}));
    assert_eq!(oversized["ok"], false);

    let bad_strength = call_color_match(&json!({"preset": "warm_to_cool", "strength": 1.8}));
    assert_eq!(bad_strength["ok"], false);

    let bad_skin = call_color_match(&json!({"preset": "warm_to_cool", "skin_protection": -0.2}));
    assert_eq!(bad_skin["ok"], false);
}
