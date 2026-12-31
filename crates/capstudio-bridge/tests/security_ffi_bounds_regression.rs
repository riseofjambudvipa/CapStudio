// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Positive and negative security regression tests for `capstudio-bridge`
//! FFI arithmetic bounds, integer truncation rejection, and preview JSON caps.

use std::ffi::{CStr, CString};

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::ffi_m30_transitions_audio::capstudio_sroll_foley_render;
use capstudio_bridge::ffi_preview::{RENDER_ERR_INVALID_SCENE_JSON, capstudio_render_frame_rgba};

fn call_foley(req_json: &str) -> serde_json::Value {
    let c_req = CString::new(req_json).expect("valid CString");
    // SAFETY: `c_req` is a valid NUL-terminated C string; returned pointer is freed below.
    let ptr = unsafe { capstudio_sroll_foley_render(c_req.as_ptr()) };
    assert!(!ptr.is_null(), "FFI must return a JSON envelope");
    // SAFETY: `ptr` was allocated by `into_c_string` in `capstudio-bridge`.
    let text = unsafe { CStr::from_ptr(ptr) }
        .to_str()
        .expect("UTF-8 response")
        .to_owned();
    // SAFETY: `ptr` is freed exactly once with matching allocator.
    unsafe { capstudio_string_free(ptr) };
    serde_json::from_str(&text).expect("valid JSON envelope")
}

#[test]
fn positive_sroll_foley_render_accepts_valid_request() {
    let resp = call_foley(r#"{"duration_ms":500,"sample_rate_hz":48000}"#);
    assert_eq!(resp["ok"], serde_json::json!(true));
    assert_eq!(resp["data"]["layers"], serde_json::json!(3));
}

#[test]
fn negative_sroll_foley_render_rejects_u64_max_duration_without_overflow() {
    let payload = format!(r#"{{"duration_ms":{},"sample_rate_hz":48000}}"#, u64::MAX);
    let resp = call_foley(&payload);
    assert_eq!(resp["ok"], serde_json::json!(false));
    assert!(
        resp["error"]
            .as_str()
            .unwrap_or_default()
            .contains("duration_ms")
    );
}

#[test]
fn negative_sroll_foley_render_rejects_u32_truncating_sample_rate() {
    let truncated_sr: u64 = (1_u64 << 32) + 48_000;
    let payload = format!(r#"{{"duration_ms":500,"sample_rate_hz":{truncated_sr}}}"#);
    let resp = call_foley(&payload);
    assert_eq!(resp["ok"], serde_json::json!(false));
    assert!(
        resp["error"]
            .as_str()
            .unwrap_or_default()
            .contains("sample_rate_hz")
    );
}

#[test]
fn positive_and_negative_preview_scene_json_limits() {
    let mut buf = vec![0_u8; 16 * 16 * 4];
    // Positive: default null scene renders 1024 bytes.
    // SAFETY: `buf` has exact required length and `scene_json` is null.
    let rc_ok = unsafe {
        capstudio_render_frame_rgba(16, 16, 0, std::ptr::null(), buf.as_mut_ptr(), buf.len())
    };
    assert_eq!(rc_ok, 1024);

    // Negative: > 256 custom layers must be rejected with RENDER_ERR_INVALID_SCENE_JSON.
    let layer = r#"{"layer_id":"l","z_index":1,"opacity":1.0,"blend_mode":"Normal","rect":{"x":0,"y":0,"width":4,"height":4},"solid_rgba":[1.0,0.0,0.0,1.0]}"#;
    let layers_vec: Vec<&str> = std::iter::repeat_n(layer, 257).collect();
    let too_many_layers = CString::new(format!(r#"{{"layers":[{}]}}"#, layers_vec.join(",")))
        .expect("valid CString");
    // SAFETY: pointers and lengths are valid.
    let rc_layers = unsafe {
        capstudio_render_frame_rgba(
            16,
            16,
            0,
            too_many_layers.as_ptr(),
            buf.as_mut_ptr(),
            buf.len(),
        )
    };
    assert_eq!(rc_layers, RENDER_ERR_INVALID_SCENE_JSON);
}
