// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end positive and fail-closed negative tests for the 5 Milestone 21.6
//! C-ABI FFI exports in `capstudio_bridge::ffi_m21_pro` (`#72–#76`).

use std::ffi::{CStr, CString, c_char};
use std::ptr;

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::ffi_contract::MAX_FFI_PAYLOAD_BYTES;
use capstudio_bridge::ffi_m21_pro::{
    capstudio_audio_loudness_compliance_json, capstudio_audio_reactive_fft_json,
    capstudio_optical_flow_warp_json, capstudio_proxy_plan_relink_json,
    capstudio_timeline_trim_op_json,
};
use serde_json::{Value, json};

fn cstr(s: &str) -> CString {
    CString::new(s).expect("test JSON must not contain NUL")
}

fn take_json(ptr_out: *mut c_char) -> Value {
    assert!(!ptr_out.is_null(), "FFI returned null pointer");
    let raw = unsafe { CStr::from_ptr(ptr_out) }.to_str().expect("valid UTF-8").to_owned();
    unsafe { capstudio_string_free(ptr_out) };
    serde_json::from_str(&raw).expect("valid JSON")
}

fn assert_err(val: &Value, ctx: &str) {
    assert_eq!(val["ok"], false, "{ctx}: expected ok=false, got {val}");
    assert!(!val["error"].as_str().unwrap_or_default().is_empty(), "{ctx}: empty error: {val}");
}

#[test]
fn m21_all_five_symbols_fail_closed_on_null_utf8_malformed_empty_and_oversized() {
    let bad_utf8: [u8; 3] = [0xFF, 0xFE, 0x00];
    let bad_utf8_ptr = bad_utf8.as_ptr().cast::<c_char>();
    let bad_json = cstr("{not_valid_json");
    let empty_json = cstr("   ");
    let oversized = cstr(&"a".repeat(MAX_FFI_PAYLOAD_BYTES + 1));

    let exports: [(&str, unsafe extern "C" fn(*const c_char) -> *mut c_char); 5] = [
        ("capstudio_optical_flow_warp_json", capstudio_optical_flow_warp_json),
        ("capstudio_audio_loudness_compliance_json", capstudio_audio_loudness_compliance_json),
        ("capstudio_audio_reactive_fft_json", capstudio_audio_reactive_fft_json),
        ("capstudio_timeline_trim_op_json", capstudio_timeline_trim_op_json),
        ("capstudio_proxy_plan_relink_json", capstudio_proxy_plan_relink_json),
    ];

    for (name, func) in exports {
        assert_err(&take_json(unsafe { func(ptr::null()) }), &format!("{name}:null"));
        assert_err(&take_json(unsafe { func(bad_utf8_ptr) }), &format!("{name}:utf8"));
        assert_err(&take_json(unsafe { func(bad_json.as_ptr()) }), &format!("{name}:bad_json"));
        assert_err(&take_json(unsafe { func(empty_json.as_ptr()) }), &format!("{name}:empty"));
        assert_err(&take_json(unsafe { func(oversized.as_ptr()) }), &format!("{name}:oversized"));
    }
}

#[test]
fn optical_flow_warp_positive_and_bounds() {
    let ok_req = cstr(
        &json!({
            "width": 16, "height": 16, "blend_t": 0.5,
            "mode": "optical_flow", "iterations": 8, "pyramid_levels": 2
        })
        .to_string(),
    );
    let ok = take_json(unsafe { capstudio_optical_flow_warp_json(ok_req.as_ptr()) });
    assert_eq!(ok["ok"], true, "{ok}");
    assert_eq!(ok["data"]["wgsl_validated"], true);
    assert_eq!(ok["data"]["effective_mode"], "optical_flow");
    assert_eq!(ok["data"]["output_bytes"], 16 * 16 * 4);
    assert_eq!(ok["data"]["scene_cut_detected"], false);

    let blend_req = cstr(&json!({"mode": "frame_blend"}).to_string());
    let blend = take_json(unsafe { capstudio_optical_flow_warp_json(blend_req.as_ptr()) });
    assert_eq!(blend["ok"], true, "{blend}");
    assert_eq!(blend["data"]["effective_mode"], "frame_blend");

    let too_big = cstr(&json!({"width": 512, "height": 512}).to_string());
    assert_err(&take_json(unsafe { capstudio_optical_flow_warp_json(too_big.as_ptr()) }), "flow:too_big");

    let bad_t = cstr(&json!({"blend_t": 2.5}).to_string());
    assert_err(&take_json(unsafe { capstudio_optical_flow_warp_json(bad_t.as_ptr()) }), "flow:bad_t");
}

#[test]
fn audio_loudness_compliance_positive_and_invalid() {
    for profile in [
        "ebu_r128_broadcast",
        "atsc_a85_broadcast",
        "youtube_streaming",
        "podcast_voice",
        "ebu_r128_short_form",
    ] {
        let req = cstr(&json!({"profile": profile, "duration_ms": 500}).to_string());
        let resp = take_json(unsafe { capstudio_audio_loudness_compliance_json(req.as_ptr()) });
        assert_eq!(resp["ok"], true, "{profile}: {resp}");
        assert!(resp["data"]["integrated_lufs"].is_number());
        assert!(resp["data"]["true_peak_dbtp"].is_number());
        assert!(resp["data"]["lra_lu"].is_number());
        assert!(resp["data"]["recommended_gain_db"].is_number());
        assert!(resp["data"]["violations"].is_array());
        assert!(resp["data"]["passed"].is_boolean());
    }

    let bad_profile = cstr(&json!({"profile": "unknown_standard"}).to_string());
    assert_err(
        &take_json(unsafe { capstudio_audio_loudness_compliance_json(bad_profile.as_ptr()) }),
        "loudness:bad_profile",
    );

    let zero_dur = cstr(&json!({"duration_ms": 0}).to_string());
    assert_err(
        &take_json(unsafe { capstudio_audio_loudness_compliance_json(zero_dur.as_ptr()) }),
        "loudness:zero_dur",
    );
}

#[test]
fn audio_reactive_fft_positive_and_invalid() {
    let req = cstr(
        &json!({
            "sample_rate_hz": 48000, "channels": 1,
            "fft_size": 512, "num_bands": 16, "fps": 30.0
        })
        .to_string(),
    );
    let resp = take_json(unsafe { capstudio_audio_reactive_fft_json(req.as_ptr()) });
    assert_eq!(resp["ok"], true, "{resp}");
    assert!(resp["data"]["frame_count"].as_u64().unwrap_or(0) > 0);
    assert_eq!(resp["data"]["band_count"], 16);
    assert_eq!(resp["data"]["bands"].as_array().map(Vec::len), Some(16));
    assert!(resp["data"]["bass"].as_f64().unwrap_or(-1.0) >= 0.0);
    assert!(resp["data"]["mid"].as_f64().unwrap_or(-1.0) >= 0.0);
    assert!(resp["data"]["high"].as_f64().unwrap_or(-1.0) >= 0.0);

    let bad_fft = cstr(&json!({"fft_size": 300}).to_string());
    assert_err(&take_json(unsafe { capstudio_audio_reactive_fft_json(bad_fft.as_ptr()) }), "fft:non_pow2");
}

#[test]
fn timeline_trim_op_all_four_modes_and_invalid() {
    for op in ["ripple", "roll", "slip", "slide"] {
        let req = cstr(
            &json!({
                "operation": op, "delta_frames": 6,
                "fps_num": 30000, "fps_den": 1001
            })
            .to_string(),
        );
        let resp = take_json(unsafe { capstudio_timeline_trim_op_json(req.as_ptr()) });
        assert_eq!(resp["ok"], true, "{op}: {resp}");
        assert_eq!(resp["data"]["no_overlap"], true);
        assert_eq!(resp["data"]["source_bounds_ok"], true);
        assert_eq!(resp["data"]["clip_count"], 3);
        if op != "ripple" {
            assert_eq!(resp["data"]["total_duration_preserved"], true, "{op}");
        }
        assert!(resp["data"]["audio_xfade_ms"].is_number());
    }

    let bad_op = cstr(&json!({"operation": "warp"}).to_string());
    assert_err(&take_json(unsafe { capstudio_timeline_trim_op_json(bad_op.as_ptr()) }), "trim:bad_op");

    let bad_fps = cstr(&json!({"operation": "slip", "fps_num": 0}).to_string());
    assert_err(&take_json(unsafe { capstudio_timeline_trim_op_json(bad_fps.as_ptr()) }), "trim:bad_fps");
}

#[test]
fn proxy_plan_relink_positive_portrait_and_path_traversal_rejection() {
    let portrait = cstr(
        &json!({
            "source_width": 1080, "source_height": 1920, "fps": 30.0,
            "target_tier": "proxy540p", "mobile_ram_budget_mib": 128,
            "relink_path": "media/clip_01.mp4"
        })
        .to_string(),
    );
    let resp = take_json(unsafe { capstudio_proxy_plan_relink_json(portrait.as_ptr()) });
    assert_eq!(resp["ok"], true, "{resp}");
    assert_eq!(resp["data"]["is_portrait"], true);
    assert_eq!(resp["data"]["proxy_width"], 540);
    assert_eq!(resp["data"]["proxy_height"], 960);
    assert_eq!(resp["data"]["yuv420p_even_aligned"], true);
    assert_eq!(resp["data"]["within_ram_budget"], true);
    assert_eq!(resp["data"]["relink_matched"], true);
    assert_eq!(resp["data"]["relink_confidence"], 1.0);

    let traversal = cstr(
        &json!({
            "source_width": 1920, "source_height": 1080, "fps": 30.0,
            "target_tier": "proxy720p", "relink_path": "../etc/passwd"
        })
        .to_string(),
    );
    assert_err(
        &take_json(unsafe { capstudio_proxy_plan_relink_json(traversal.as_ptr()) }),
        "proxy:traversal",
    );

    let abs_path = cstr(
        &json!({
            "source_width": 1920, "source_height": 1080, "fps": 30.0,
            "target_tier": "proxy1080p", "relink_path": "/etc/passwd"
        })
        .to_string(),
    );
    assert_err(
        &take_json(unsafe { capstudio_proxy_plan_relink_json(abs_path.as_ptr()) }),
        "proxy:abs_path",
    );

    let zero_dim = cstr(&json!({"source_width": 0, "source_height": 1080}).to_string());
    assert_err(&take_json(unsafe { capstudio_proxy_plan_relink_json(zero_dim.as_ptr()) }), "proxy:zero_dim");
}
