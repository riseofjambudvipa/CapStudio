// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end positive and fail-closed negative tests for the 4 Milestone 19.5
//! C-ABI FFI exports in `capstudio_bridge::ffi_m19_pro`.

use std::f32::consts::TAU;
use std::ffi::{CStr, CString, c_char};
use std::ptr;

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::ffi_m19_pro::{
    capstudio_audio_multiband_dynamics_json, capstudio_film_emulation_preview_json,
    capstudio_render_assist_overlay_json, capstudio_smart_cache_plan_json,
};
use serde_json::{Value, json};

fn cstr(s: &str) -> CString {
    CString::new(s).expect("test JSON must not contain NUL")
}

fn take_json(ptr_out: *mut c_char) -> Value {
    assert!(!ptr_out.is_null(), "FFI returned null pointer");
    let raw = unsafe { CStr::from_ptr(ptr_out) }
        .to_str()
        .expect("valid UTF-8")
        .to_owned();
    unsafe { capstudio_string_free(ptr_out) };
    serde_json::from_str(&raw).expect("valid JSON")
}

fn assert_err(val: &Value, ctx: &str) {
    assert_eq!(val["ok"], false, "{ctx}: expected ok=false, got {val}");
    assert!(
        !val["error"].as_str().unwrap_or_default().is_empty(),
        "{ctx}: expected non-empty error string, got {val}"
    );
}

#[test]
fn m19_all_four_symbols_fail_closed_on_null_bad_utf8_and_invalid_json() {
    let bad_utf8: [u8; 3] = [0xFF, 0xFE, 0x00];
    let bad_utf8_ptr = bad_utf8.as_ptr().cast::<c_char>();
    let bad_json = cstr("{not_valid_json");
    let empty_json = cstr("   ");

    let exports: [(&str, unsafe extern "C" fn(*const c_char) -> *mut c_char); 4] = [
        (
            "capstudio_film_emulation_preview_json",
            capstudio_film_emulation_preview_json,
        ),
        (
            "capstudio_render_assist_overlay_json",
            capstudio_render_assist_overlay_json,
        ),
        (
            "capstudio_audio_multiband_dynamics_json",
            capstudio_audio_multiband_dynamics_json,
        ),
        (
            "capstudio_smart_cache_plan_json",
            capstudio_smart_cache_plan_json,
        ),
    ];

    for (name, func) in exports {
        assert_err(&take_json(unsafe { func(ptr::null()) }), &format!("{name}:null"));
        assert_err(&take_json(unsafe { func(bad_utf8_ptr) }), &format!("{name}:utf8"));
        assert_err(
            &take_json(unsafe { func(bad_json.as_ptr()) }),
            &format!("{name}:bad_json"),
        );
        assert_err(
            &take_json(unsafe { func(empty_json.as_ptr()) }),
            &format!("{name}:empty"),
        );
    }
}

#[test]
fn film_emulation_preview_positive_and_bounds() {
    let ok_req = cstr(&json!({"width": 16, "height": 12, "use_test_pattern": true}).to_string());
    let ok = take_json(unsafe { capstudio_film_emulation_preview_json(ok_req.as_ptr()) });
    assert_eq!(ok["ok"], true, "{ok}");
    assert_eq!(ok["data"]["wgsl_validated"], true);
    assert_eq!(ok["data"]["output_rgba_len"], 16 * 12 * 4);
    assert!(ok["data"]["mean_luma"].as_f64().unwrap_or(0.0) > 0.0);

    // Oversized pixel dimensions must fail closed.
    let too_big = cstr(&json!({"width": 512, "height": 512, "use_test_pattern": true}).to_string());
    assert_err(
        &take_json(unsafe { capstudio_film_emulation_preview_json(too_big.as_ptr()) }),
        "film_emulation:too_big",
    );

    // Out-of-range uniform must fail closed.
    let bad_uniform = cstr(
        &json!({
            "width": 8,
            "height": 8,
            "use_test_pattern": true,
            "uniforms": {
                "halation_threshold": 2.5,
                "halation_intensity": 0.3,
                "halation_radius_px": 2.0,
                "grain_amount": 0.05,
                "grain_size": 1.0,
                "grain_seed": 7,
                "vignette_strength": 0.2,
                "vignette_roundness": 1.0,
                "vignette_feather": 0.5,
                "chromatic_aberration_px": 0.5
            }
        })
        .to_string(),
    );
    assert_err(
        &take_json(unsafe { capstudio_film_emulation_preview_json(bad_uniform.as_ptr()) }),
        "film_emulation:bad_uniform",
    );
}

#[test]
fn assist_overlay_positive_and_bounds() {
    for mode in ["false_color", "zebra", "focus_peaking"] {
        let req = cstr(
            &json!({"width": 16, "height": 12, "use_test_pattern": true, "mode": mode})
                .to_string(),
        );
        let resp = take_json(unsafe { capstudio_render_assist_overlay_json(req.as_ptr()) });
        assert_eq!(resp["ok"], true, "{mode}: {resp}");
        assert_eq!(resp["data"]["mode"], mode);
        assert_eq!(resp["data"]["output_rgba_len"], 16 * 12 * 4);
    }

    let zero_dim = cstr(&json!({"width": 0, "height": 12, "use_test_pattern": true}).to_string());
    assert_err(
        &take_json(unsafe { capstudio_render_assist_overlay_json(zero_dim.as_ptr()) }),
        "assist_overlay:zero_dim",
    );
}

#[test]
fn multiband_dynamics_positive_and_bounds() {
    let pcm: Vec<f32> = (0..1024)
        .map(|i| 0.4 * (TAU * 440.0 * i as f32 / 48_000.0).sin())
        .collect();
    let req = cstr(&json!({"samples": pcm}).to_string());
    let resp = take_json(unsafe { capstudio_audio_multiband_dynamics_json(req.as_ptr()) });
    assert_eq!(resp["ok"], true, "{resp}");
    assert_eq!(resp["data"]["frames"], 1024);
    assert_eq!(resp["data"]["processed_sample_count"], 1024);
    assert!(resp["data"]["max_gain_reduction_db"].is_array());

    // Empty samples buffer must fail closed.
    let empty = cstr(&json!({"samples": []}).to_string());
    assert_err(
        &take_json(unsafe { capstudio_audio_multiband_dynamics_json(empty.as_ptr()) }),
        "multiband:empty",
    );

    // Invalid sample rate must fail closed.
    let bad_sr = cstr(
        &json!({
            "samples": [0.1, -0.1, 0.2],
            "config": {
                "sample_rate": 1000,
                "low_mid_hz": 200.0,
                "mid_high_hz": 2500.0,
                "bands": [
                    {"threshold_db": -18.0, "ratio": 2.0, "knee_db": 4.0, "attack_ms": 10.0, "release_ms": 80.0, "makeup_gain_db": 0.0},
                    {"threshold_db": -18.0, "ratio": 2.0, "knee_db": 4.0, "attack_ms": 10.0, "release_ms": 80.0, "makeup_gain_db": 0.0},
                    {"threshold_db": -18.0, "ratio": 2.0, "knee_db": 4.0, "attack_ms": 10.0, "release_ms": 80.0, "makeup_gain_db": 0.0}
                ]
            }
        })
        .to_string(),
    );
    assert_err(
        &take_json(unsafe { capstudio_audio_multiband_dynamics_json(bad_sr.as_ptr()) }),
        "multiband:bad_sr",
    );
}

#[test]
fn smart_cache_plan_positive_and_bounds() {
    let req = cstr(
        &json!({
            "existing": [
                {"segment_id": "s1", "start_frame": 0, "end_frame": 30, "content_fingerprint": "h1", "estimated_bytes": 100, "priority": 10},
                {"segment_id": "stale", "start_frame": 30, "end_frame": 60, "content_fingerprint": "hs", "estimated_bytes": 50, "priority": 1}
            ],
            "desired": [
                {"segment_id": "s1", "start_frame": 0, "end_frame": 30, "content_fingerprint": "h1", "estimated_bytes": 100, "priority": 10},
                {"segment_id": "s2", "start_frame": 30, "end_frame": 60, "content_fingerprint": "h2", "estimated_bytes": 100, "priority": 5}
            ],
            "max_budget_bytes": 150
        })
        .to_string(),
    );
    let resp = take_json(unsafe { capstudio_smart_cache_plan_json(req.as_ptr()) });
    assert_eq!(resp["ok"], true, "{resp}");
    assert_eq!(resp["data"]["cache_hits"], json!(["s1"]));
    assert_eq!(resp["data"]["dirty_segments"], json!(["s2"]));
    assert_eq!(resp["data"]["evicted_segments"], json!(["stale", "s2"]));
    assert_eq!(resp["data"]["projected_bytes"], 100);

    // Invalid segment count (> 4096) must fail closed.
    let too_many: Vec<Value> = (0..4097)
        .map(|i| {
            json!({
                "segment_id": format!("s{i}"),
                "start_frame": i,
                "end_frame": i + 1,
                "content_fingerprint": "fp",
                "estimated_bytes": 1,
                "priority": 1
            })
        })
        .collect();
    let over_req = cstr(&json!({"desired": too_many, "max_budget_bytes": 10000}).to_string());
    assert_err(
        &take_json(unsafe { capstudio_smart_cache_plan_json(over_req.as_ptr()) }),
        "smart_cache:too_many",
    );
}
