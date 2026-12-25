// SPDX-License-Identifier: Apache-2.0
//! Milestone 31.4 — End-to-End C-ABI Tests for Symbols `#120–#124`.

use std::ffi::{CStr, CString};

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::{
    capstudio_bg_depth_fx_eval, capstudio_face_retouch_apply,
    capstudio_magic_erase_brush_mask_eval, capstudio_one_euro_reframe_track,
    capstudio_vision_model_registry_probe,
};
use serde_json::Value;

fn call_json(
    func: unsafe extern "C" fn(*const std::os::raw::c_char) -> *mut std::os::raw::c_char,
    payload: &str,
) -> Value {
    let Ok(c_in) = CString::new(payload) else {
        panic!("invalid test cstring");
    };
    let ptr = unsafe { func(c_in.as_ptr()) };
    assert!(!ptr.is_null());
    let text = unsafe { CStr::from_ptr(ptr) }.to_string_lossy().into_owned();
    unsafe { capstudio_string_free(ptr) };
    match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(e) => panic!("invalid JSON response: {e}: {text}"),
    }
}

#[test]
fn all_five_m31_symbols_succeed_and_enforce_fail_closed_invariants() {
    // #120 Background/Depth FX
    let bg = call_json(capstudio_bg_depth_fx_eval, r#"{"width":24,"height":24,"bokeh_radius_px":8.0}"#);
    assert_eq!(bg["ok"], true);
    assert_eq!(bg["data"]["uniform_bytes"], 48);
    assert_eq!(bg["data"]["wgsl_validated"], true);
    assert!(bg["data"]["edge_pixels"].as_u64().unwrap_or(0) > 0);

    // #121 Guided-Filter Frequency Separation Face Retouch
    let face = call_json(capstudio_face_retouch_apply, r#"{"width":32,"height":32,"texture_preserve_alpha":0.75}"#);
    assert_eq!(face["ok"], true);
    assert!(face["data"]["retouched_pixels"].as_u64().unwrap_or(0) > 0);
    assert!(face["data"]["high_freq_energy_retained"].as_f64().unwrap_or(0.0) >= 0.5);

    // #122 OneEuro 9:16 Auto-Reframe
    let reframe = call_json(capstudio_one_euro_reframe_track, r#"{"frame_width":1920,"frame_height":1080,"frame_count":24}"#);
    assert_eq!(reframe["ok"], true);
    assert_eq!(reframe["data"]["all_in_bounds"], true);
    assert!(reframe["data"]["shot_snaps"].as_u64().unwrap_or(0) >= 1);
    assert!(reframe["data"]["jitter_reduction_ratio"].as_f64().unwrap_or(0.0) > 0.2);

    // #123 Commercial-Safe Vision ONNX Registry
    let reg = call_json(capstudio_vision_model_registry_probe, r#"{"device_tier":"mobile"}"#);
    assert_eq!(reg["ok"], true);
    assert_eq!(reg["data"]["registered_count"], 7);
    assert_eq!(reg["data"]["mobile_ceiling_mb"], 128);
    assert_eq!(reg["data"]["all_commercial_safe"], true);

    // #124 Interactive Magic Erase Brush Mask Eval
    let brush = call_json(
        capstudio_magic_erase_brush_mask_eval,
        r#"{"width":32,"height":32,"use_temporal_neighbor":true,"strokes":[{"points":[[0.35,0.5],[0.5,0.5],[0.65,0.5]],"radius_norm":0.09,"is_eraser":false}]}"#,
    );
    assert_eq!(brush["ok"], true);
    assert_eq!(brush["data"]["stroke_count"], 1);
    assert!(brush["data"]["masked_pixels"].as_u64().unwrap_or(0) > 0);
    assert!(brush["data"]["temporal_filled_pixels"].as_u64().unwrap_or(0) > 0);

    // Fail-closed checks: invalid texture_preserve_alpha < 0.65, banned CC-BY-NC model, empty strokes
    assert_eq!(call_json(capstudio_face_retouch_apply, r#"{"texture_preserve_alpha":0.40}"#)["ok"], false);
    assert_eq!(call_json(capstudio_vision_model_registry_probe, r#"{"probe_model_id":"depth-anything-v2-large"}"#)["ok"], false);
    assert_eq!(call_json(capstudio_vision_model_registry_probe, r#"{"probe_model_id":"bria-rmbg-2.0"}"#)["ok"], false);
    assert_eq!(call_json(capstudio_magic_erase_brush_mask_eval, r#"{"strokes":[]}"#)["ok"], false);
    assert_eq!(call_json(capstudio_bg_depth_fx_eval, r#"{"width":0}"#)["ok"], false);
    assert_eq!(call_json(capstudio_one_euro_reframe_track, r#"{"frame_count":0}"#)["ok"], false);
}
