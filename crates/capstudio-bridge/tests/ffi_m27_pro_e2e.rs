// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end positive and fail-closed tests for Milestone 27.6 C-ABI exports (`#102–#106`).

use std::ffi::{CStr, CString, c_char};
use std::ptr;

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::ffi_m27_pro::{
    capstudio_adm_bwf_validate_json, capstudio_anamorphic_glow_blur_json,
    capstudio_kalman_box_track_json, capstudio_marker_chapter_sync_json,
    capstudio_true_peak_limiter_json,
};
use serde_json::{Value, json};

fn cstr(s: &str) -> CString {
    CString::new(s).expect("valid CString without interior NUL")
}

fn call_json(
    func: unsafe extern "C" fn(*const c_char) -> *mut c_char,
    payload: &Value,
    label: &str,
) -> Value {
    let req = cstr(&payload.to_string());
    let ptr = unsafe { func(req.as_ptr()) };
    assert!(!ptr.is_null(), "{label}: returned null");
    let text = unsafe { CStr::from_ptr(ptr) }.to_str().expect("utf8").to_owned();
    unsafe { capstudio_string_free(ptr) };
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{label}: invalid JSON {e}: {text}"))
}

fn call_raw(
    func: unsafe extern "C" fn(*const c_char) -> *mut c_char,
    ptr_in: *const c_char,
    label: &str,
) -> Value {
    let ptr = unsafe { func(ptr_in) };
    assert!(!ptr.is_null(), "{label}: returned null");
    let text = unsafe { CStr::from_ptr(ptr) }.to_str().expect("utf8").to_owned();
    unsafe { capstudio_string_free(ptr) };
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{label}: invalid JSON {e}: {text}"))
}

#[test]
fn m27_102_anamorphic_glow_blur_positive_and_negative() {
    let ok = call_json(capstudio_anamorphic_glow_blur_json, &json!({}), "bloom_default");
    assert_eq!(ok["ok"], true);
    let d = &ok["data"];
    assert_eq!(d["wgsl_validated"], true);
    assert_eq!(d["width"], 32);
    assert_eq!(d["height"], 32);
    assert_eq!(d["identity_bypass"], false);
    assert_eq!(d["bloom_applied"], true);
    assert_eq!(d["motion_blur_applied"], true);
    assert!(d["bright_pixel_count"].as_u64().unwrap_or(0) > 0);
    assert!(d["peak_bloom_luma"].as_f64().unwrap_or(0.0) > 0.0);
    assert_eq!(d["output_bytes"], 32 * 32 * 4);

    let id = call_json(
        capstudio_anamorphic_glow_blur_json,
        &json!({"bloom_intensity": 0.0, "shutter_length_px": 0.0}),
        "bloom_identity",
    );
    assert_eq!(id["ok"], true);
    assert_eq!(id["data"]["identity_bypass"], true);

    let bad = call_json(
        capstudio_anamorphic_glow_blur_json,
        &json!({"width": 0}),
        "bloom_bad_width",
    );
    assert_eq!(bad["ok"], false);
    assert_eq!(call_raw(capstudio_anamorphic_glow_blur_json, ptr::null(), "bloom_null")["ok"], false);
}

#[test]
fn m27_103_kalman_box_track_positive_and_negative() {
    let pix = call_json(capstudio_kalman_box_track_json, &json!({}), "track_pixelate");
    assert_eq!(pix["ok"], true);
    let d = &pix["data"];
    assert_eq!(d["frames_processed"], 8);
    assert_eq!(d["confirmed_tracks"], 1);
    assert_eq!(d["callout_anchor_count"], 1);
    assert!(d["privacy_pixels_modified"].as_u64().unwrap_or(0) > 0);
    assert_eq!(d["privacy_mode"], "pixelate");
    assert_eq!(d["coasted_occlusion"], true);

    let bb = call_json(
        capstudio_kalman_box_track_json,
        &json!({"privacy_mode": "box_blur", "box_radius_px": 3}),
        "track_box_blur",
    );
    assert_eq!(bb["ok"], true);
    assert_eq!(bb["data"]["privacy_mode"], "box_blur");

    let bad_mode = call_json(
        capstudio_kalman_box_track_json,
        &json!({"privacy_mode": "gaussian_magic"}),
        "track_bad_mode",
    );
    assert_eq!(bad_mode["ok"], false);

    let bad_frames = call_json(
        capstudio_kalman_box_track_json,
        &json!({"frames": 1}),
        "track_bad_frames",
    );
    assert_eq!(bad_frames["ok"], false);
}

#[test]
fn m27_104_true_peak_limiter_positive_and_negative() {
    let isp = call_json(capstudio_true_peak_limiter_json, &json!({}), "tpl_isp");
    assert_eq!(isp["ok"], true);
    let d = &isp["data"];
    assert_eq!(d["compliant"], true);
    assert!(d["input_true_peak_dbtp"].as_f64().unwrap_or(0.0) > 0.0);
    assert!(d["output_true_peak_dbtp"].as_f64().unwrap_or(99.0) <= -0.95);
    assert!(d["samples_attenuated"].as_u64().unwrap_or(0) > 0);
    assert!(d["max_gain_reduction_db"].as_f64().unwrap_or(0.0) > 0.0);

    let quiet = call_json(
        capstudio_true_peak_limiter_json,
        &json!({"test_signal": "quiet_sine"}),
        "tpl_quiet",
    );
    assert_eq!(quiet["ok"], true);
    assert_eq!(quiet["data"]["compliant"], true);
    assert_eq!(quiet["data"]["samples_attenuated"], 0);

    let bad_sig = call_json(
        capstudio_true_peak_limiter_json,
        &json!({"test_signal": "pink_noise"}),
        "tpl_bad_sig",
    );
    assert_eq!(bad_sig["ok"], false);

    let bad_dur = call_json(
        capstudio_true_peak_limiter_json,
        &json!({"duration_ms": 5}),
        "tpl_bad_dur",
    );
    assert_eq!(bad_dur["ok"], false);
}

#[test]
fn m27_105_marker_chapter_sync_positive_and_negative() {
    let ok = call_json(capstudio_marker_chapter_sync_json, &json!({}), "marker_default");
    assert_eq!(ok["ok"], true);
    let d = &ok["data"];
    assert_eq!(d["marker_count"], 4);
    assert_eq!(d["chapter_count"], 3);
    assert_eq!(d["valid_youtube"], true);
    assert!(d["shifted_count"].as_u64().unwrap_or(0) >= 1);
    assert!(d["csv_lines"].as_u64().unwrap_or(0) >= 4);
    assert!(d["edl_lines"].as_u64().unwrap_or(0) >= 1);
    assert!(d["youtube_text"].as_str().unwrap_or_default().contains("00:00"));

    let bad_fps = call_json(
        capstudio_marker_chapter_sync_json,
        &json!({"fps_num": 0}),
        "marker_bad_fps",
    );
    assert_eq!(bad_fps["ok"], false);
}

#[test]
fn m27_106_adm_bwf_validate_positive_negative_and_xxe() {
    for preset in ["direct_speakers_5_1", "atmos_7_1_4_with_object", "hoa_ambix"] {
        let resp = call_json(
            capstudio_adm_bwf_validate_json,
            &json!({"preset": preset, "embed_wav_roundtrip": true}),
            preset,
        );
        assert_eq!(resp["ok"], true, "preset {preset} failed: {resp}");
        let d = &resp["data"];
        assert_eq!(d["preset"], preset);
        assert_eq!(d["valid"], true);
        assert_eq!(d["wav_roundtrip_ok"], true);
        assert!(d["axml_bytes"].as_u64().unwrap_or(0) > 0);
        assert!(d["chna_bytes"].as_u64().unwrap_or(0) > 0);
    }

    let bad_preset = call_json(
        capstudio_adm_bwf_validate_json,
        &json!({"preset": "unknown_11_2"}),
        "adm_bad_preset",
    );
    assert_eq!(bad_preset["ok"], false);

    let xxe = "<!DOCTYPE foo [<!ENTITY xxe SYSTEM \"file:///etc/passwd\">]><ebuCoreMain>&xxe;</ebuCoreMain>";
    let xxe_resp = call_json(
        capstudio_adm_bwf_validate_json,
        &json!({"custom_axml": xxe}),
        "adm_xxe",
    );
    assert_eq!(xxe_resp["ok"], false);
}
