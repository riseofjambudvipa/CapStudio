// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Integration tests for Milestone 7 Pro Multi-Track NLE & On-Device AI C-ABI FFI endpoints.

use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::ptr;

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::ffi_pro_nle::{
    capstudio_auto_reframe_preview_json, capstudio_eval_keyframe_curve_json,
    capstudio_list_gpu_transitions_json, capstudio_master_audio_preview_json,
    capstudio_validate_cube_lut_json,
};
use serde_json::{Value, json};

unsafe fn take_c_string(raw: *mut c_char) -> String {
    assert!(!raw.is_null(), "expected non-null C string from FFI");
    let text = unsafe { CStr::from_ptr(raw) }
        .to_str()
        .expect("FFI string must be valid UTF-8")
        .to_owned();
    unsafe { capstudio_string_free(raw) };
    text
}

fn call_with_json(
    f: unsafe extern "C" fn(*const c_char) -> *mut c_char,
    payload: &Value,
) -> Value {
    let raw_in = CString::new(payload.to_string()).expect("valid json cstring");
    let raw_out = unsafe { f(raw_in.as_ptr()) };
    serde_json::from_str(&unsafe { take_c_string(raw_out) }).expect("valid json output")
}

#[test]
fn keyframe_curve_ffi_evaluates_bezier_and_spring_and_rejects_invalid_inputs() {
    let bezier_spec = json!({
        "keyframes": [
            {
                "time": { "num": 0, "den": 1 },
                "value": 0.0,
                "easing": { "CubicBezier": { "x1": 0.25, "y1": 0.1, "x2": 0.25, "y2": 1.0 } }
            },
            {
                "time": { "num": 1, "den": 1 },
                "value": 100.0,
                "easing": "Linear"
            }
        ],
        "sample_times": [
            { "num": 0, "den": 1 },
            { "num": 1, "den": 2 },
            { "num": 1, "den": 1 }
        ]
    });
    let resp = call_with_json(capstudio_eval_keyframe_curve_json, &bezier_spec);
    assert_eq!(resp["ok"], true);
    assert_eq!(resp["keyframe_count"], 2);
    let samples = resp["samples"].as_array().expect("samples array");
    assert_eq!(samples.len(), 3);
    assert!((samples[0]["value"].as_f64().unwrap() - 0.0).abs() < 1e-6);
    assert!(samples[1]["value"].as_f64().unwrap() > 50.0);
    assert!((samples[2]["value"].as_f64().unwrap() - 100.0).abs() < 1e-6);

    let spring_spec = json!({
        "keyframes": [
            {
                "time": { "num": 0, "den": 1 },
                "value": 0.0,
                "easing": { "Spring": { "stiffness": 180.0, "damping": 12.0, "mass": 1.0, "initial_velocity": 0.0 } }
            },
            {
                "time": { "num": 2, "den": 1 },
                "value": 1.0,
                "easing": "Hold"
            }
        ],
        "sample_times": [
            { "num": 0, "den": 1 },
            { "num": 1, "den": 4 },
            { "num": 1, "den": 1 }
        ]
    });
    let spring_resp = call_with_json(capstudio_eval_keyframe_curve_json, &spring_spec);
    assert_eq!(spring_resp["ok"], true);
    let spring_mid = spring_resp["samples"][1]["value"].as_f64().unwrap();
    assert!(spring_mid > 0.5 && spring_mid.is_finite());

    // Negative: null pointer & out-of-range Bezier x1.
    let null_resp: Value = serde_json::from_str(&unsafe {
        take_c_string(capstudio_eval_keyframe_curve_json(ptr::null()))
    })
    .unwrap();
    assert_eq!(null_resp["ok"], false);

    let bad_bezier = json!({
        "keyframes": [
            {
                "time": { "num": 0, "den": 1 },
                "value": 0.0,
                "easing": { "CubicBezier": { "x1": 1.5, "y1": 0.0, "x2": 0.5, "y2": 1.0 } }
            }
        ],
        "sample_times": [{ "num": 0, "den": 1 }]
    });
    let bad_resp = call_with_json(capstudio_eval_keyframe_curve_json, &bad_bezier);
    assert_eq!(bad_resp["ok"], false);
}

#[test]
fn cube_lut_validation_and_gpu_transitions_ffi_return_expected_metadata() {
    let cube_2x2x2 = "\
TITLE \"Cinema Warm\"
LUT_3D_SIZE 2
0.0 0.0 0.0
1.0 0.0 0.0
0.0 1.0 0.0
1.0 1.0 0.0
0.0 0.0 1.0
1.0 0.0 1.0
0.0 1.0 1.0
1.0 1.0 1.0
";
    let c_cube = CString::new(cube_2x2x2).unwrap();
    let lut_resp: Value = serde_json::from_str(&unsafe {
        take_c_string(capstudio_validate_cube_lut_json(c_cube.as_ptr()))
    })
    .unwrap();
    assert_eq!(lut_resp["ok"], true);
    assert_eq!(lut_resp["title"], "Cinema Warm");
    assert_eq!(lut_resp["grid_size"], 2);
    assert_eq!(lut_resp["vram_bytes_rgba16f"], 64);
    assert_eq!(lut_resp["fits_mobile_vram_budget"], true);

    // Negative: invalid 1D LUT rejected.
    let bad_lut = CString::new("LUT_1D_SIZE 4\n0 0 0\n").unwrap();
    let bad_lut_resp: Value = serde_json::from_str(&unsafe {
        take_c_string(capstudio_validate_cube_lut_json(bad_lut.as_ptr()))
    })
    .unwrap();
    assert_eq!(bad_lut_resp["ok"], false);

    // List all 4 linear-light WGSL transitions.
    let tx_resp: Value = serde_json::from_str(&unsafe {
        take_c_string(capstudio_list_gpu_transitions_json())
    })
    .unwrap();
    assert_eq!(tx_resp["ok"], true);
    assert_eq!(tx_resp["count"], 4);
    let kinds: Vec<&str> = tx_resp["transitions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["kind"].as_str().unwrap())
        .collect();
    assert_eq!(
        kinds,
        vec!["crossfade", "directional_wipe", "zoom_blur", "whip_pan"]
    );
    assert!(tx_resp["transitions"][0]["default_uniforms"]["progress"].is_number());
}

#[test]
fn audio_mastering_and_auto_reframe_ffi_validate_and_compute_previews() {
    let audio_spec = json!({
        "target": "YouTubeTikTokReels",
        "ducking": {
            "threshold_dbfs": -30.0,
            "duck_depth_db": -12.0,
            "lookahead_ms": 15.0,
            "attack_ms": 20.0,
            "hold_ms": 150.0,
            "release_ms": 300.0,
            "enable_voice_band_carve": true
        }
    });
    let audio_resp = call_with_json(capstudio_master_audio_preview_json, &audio_spec);
    assert_eq!(audio_resp["ok"], true);
    assert_eq!(audio_resp["target_lufs"], -14.0);
    assert_eq!(audio_resp["true_peak_ceiling_dbtp"], -1.0);
    let out_lufs = audio_resp["report"]["output_lufs"].as_f64().unwrap();
    let out_peak = audio_resp["report"]["output_peak_dbtp"].as_f64().unwrap();
    assert!((out_lufs - (-14.0)).abs() < 1.5, "output_lufs={out_lufs}");
    assert!(out_peak <= -0.95, "output_peak_dbtp={out_peak}");

    // Negative: positive duck_depth_db rejected.
    let bad_audio = json!({
        "target": "Podcast",
        "ducking": {
            "threshold_dbfs": -30.0,
            "duck_depth_db": 6.0,
            "lookahead_ms": 15.0,
            "attack_ms": 20.0,
            "hold_ms": 150.0,
            "release_ms": 300.0,
            "enable_voice_band_carve": true
        }
    });
    assert_eq!(
        call_with_json(capstudio_master_audio_preview_json, &bad_audio)["ok"],
        false
    );

    // 9:16 Auto-Reframe tracking + shot-boundary snap.
    let reframe_spec = json!({
        "config": {
            "frame_width": 1920,
            "frame_height": 1080,
            "min_cutoff_hz": 0.8,
            "beta": 0.005,
            "d_cutoff_hz": 1.0,
            "deadzone_px": 14.0,
            "shot_snap_ratio": 0.35,
            "min_confidence": 0.25
        },
        "dt_seconds": 0.0333333,
        "frames": [
            { "detection": { "x": 200.0, "y": 200.0, "width": 200.0, "height": 300.0, "confidence": 0.95 } },
            { "detection": { "x": 250.0, "y": 200.0, "width": 200.0, "height": 300.0, "confidence": 0.95 } },
            { "detection": { "x": 1450.0, "y": 200.0, "width": 200.0, "height": 300.0, "confidence": 0.92 }, "is_shot_boundary": true }
        ]
    });
    let reframe_resp = call_with_json(capstudio_auto_reframe_preview_json, &reframe_spec);
    assert_eq!(reframe_resp["ok"], true);
    assert_eq!(reframe_resp["crop_width"], 608);
    assert_eq!(reframe_resp["crop_height"], 1080);
    let crops = reframe_resp["crops"].as_array().unwrap();
    assert_eq!(crops.len(), 3);
    for c in crops {
        let x = c["x"].as_u64().unwrap();
        let w = c["width"].as_u64().unwrap();
        assert!(x + w <= 1920);
    }
    assert!(crops[2]["x"].as_u64().unwrap() > crops[0]["x"].as_u64().unwrap() + 800);

    // Negative: invalid frame dimensions rejected.
    let bad_reframe = json!({
        "config": {
            "frame_width": 4,
            "frame_height": 4,
            "min_cutoff_hz": 0.8,
            "beta": 0.005,
            "d_cutoff_hz": 1.0,
            "deadzone_px": 14.0,
            "shot_snap_ratio": 0.35,
            "min_confidence": 0.25
        },
        "frames": []
    });
    assert_eq!(
        call_with_json(capstudio_auto_reframe_preview_json, &bad_reframe)["ok"],
        false
    );
}
