// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end positive and fail-closed negative tests for the 5 Milestone 22.6
//! C-ABI FFI exports in `capstudio_bridge::ffi_m22_pro` (`#77–#81`).

use std::ffi::{CStr, CString, c_char};
use std::ptr;

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::ffi_contract::MAX_FFI_PAYLOAD_BYTES;
use capstudio_bridge::ffi_m22_pro::{
    capstudio_ambisonics_foa_json, capstudio_asc_cdl_rgc_json, capstudio_edl_hdr10plus_json,
    capstudio_planar_homography_json, capstudio_script_to_timeline_json,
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
fn m22_all_five_symbols_fail_closed_on_null_utf8_malformed_empty_and_oversized() {
    let bad_utf8: [u8; 3] = [0xFF, 0xFE, 0x00];
    let bad_utf8_ptr = bad_utf8.as_ptr().cast::<c_char>();
    let bad_json = cstr("{not_valid_json");
    let empty_json = cstr("   ");
    let oversized = cstr(&"a".repeat(MAX_FFI_PAYLOAD_BYTES + 1));

    let exports: [(&str, unsafe extern "C" fn(*const c_char) -> *mut c_char); 5] = [
        ("capstudio_asc_cdl_rgc_json", capstudio_asc_cdl_rgc_json),
        ("capstudio_planar_homography_json", capstudio_planar_homography_json),
        ("capstudio_ambisonics_foa_json", capstudio_ambisonics_foa_json),
        ("capstudio_script_to_timeline_json", capstudio_script_to_timeline_json),
        ("capstudio_edl_hdr10plus_json", capstudio_edl_hdr10plus_json),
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
fn asc_cdl_rgc_positive_and_bounds() {
    let req = cstr(
        &json!({
            "width": 16, "height": 16,
            "slope": [1.2, 1.0, 0.9], "offset": [0.02, 0.0, -0.01],
            "power": [1.0, 1.1, 0.95], "saturation": 1.2,
            "rgc_enabled": true, "rgc_direction": "forward"
        })
        .to_string(),
    );
    let resp = take_json(unsafe { capstudio_asc_cdl_rgc_json(req.as_ptr()) });
    assert_eq!(resp["ok"], true, "{resp}");
    assert_eq!(resp["data"]["wgsl_validated"], true);
    assert_eq!(resp["data"]["width"], 16);
    assert_eq!(resp["data"]["height"], 16);
    assert!(resp["data"]["max_channel_out"].as_f64().unwrap_or(0.0) > 0.0);

    let inv_req = cstr(&json!({"rgc_direction": "inverse"}).to_string());
    assert_eq!(take_json(unsafe { capstudio_asc_cdl_rgc_json(inv_req.as_ptr()) })["ok"], true);

    let too_big = cstr(&json!({"width": 512, "height": 8}).to_string());
    assert_err(&take_json(unsafe { capstudio_asc_cdl_rgc_json(too_big.as_ptr()) }), "cdl:too_big");

    let bad_dir = cstr(&json!({"rgc_direction": "sideways"}).to_string());
    assert_err(&take_json(unsafe { capstudio_asc_cdl_rgc_json(bad_dir.as_ptr()) }), "cdl:bad_dir");
}

#[test]
fn planar_homography_positive_outliers_and_invalid() {
    let req = cstr(&json!({"max_iterations": 128, "inlier_threshold_px": 2.0, "seed": 42}).to_string());
    let resp = take_json(unsafe { capstudio_planar_homography_json(req.as_ptr()) });
    assert_eq!(resp["ok"], true, "{resp}");
    assert_eq!(resp["data"]["total_points"], 8);
    assert_eq!(resp["data"]["inlier_count"], 6);
    assert!(resp["data"]["mean_reprojection_error_px"].as_f64().unwrap_or(99.0) < 0.01);
    assert_eq!(resp["data"]["matrix"].as_array().map(Vec::len), Some(9));
    assert!(resp["data"]["determinant"].as_f64().unwrap_or(0.0).abs() > 0.1);

    let too_few = cstr(&json!({"correspondences": [{"src": {"x": 0.0, "y": 0.0}, "dst": {"x": 1.0, "y": 1.0}}]}).to_string());
    assert_err(&take_json(unsafe { capstudio_planar_homography_json(too_few.as_ptr()) }), "homog:too_few");
}

#[test]
fn ambisonics_foa_positive_energy_conservation_and_bounds() {
    let req = cstr(&json!({"azimuth_deg": 45.0, "yaw_deg": 30.0, "frames": 256, "sample_rate": 48000}).to_string());
    let resp = take_json(unsafe { capstudio_ambisonics_foa_json(req.as_ptr()) });
    assert_eq!(resp["ok"], true, "{resp}");
    assert_eq!(resp["data"]["channels"], 4);
    assert_eq!(resp["data"]["frames"], 256);
    assert!(resp["data"]["energy_before"].as_f64().unwrap_or(0.0) > 0.0);
    assert!(resp["data"]["energy_delta"].as_f64().unwrap_or(1.0) < 1e-4);
    assert!(resp["data"]["peak_abs"].as_f64().unwrap_or(0.0) > 0.0);

    let too_many = cstr(&json!({"frames": 48_001}).to_string());
    assert_err(&take_json(unsafe { capstudio_ambisonics_foa_json(too_many.as_ptr()) }), "foa:too_many");

    let zero_dist = cstr(&json!({"distance_m": 0.0}).to_string());
    assert_err(&take_json(unsafe { capstudio_ambisonics_foa_json(zero_dist.as_ptr()) }), "foa:zero_dist");
}

#[test]
fn script_to_timeline_bilingual_positive_and_invalid() {
    let req = cstr(&json!({"pre_roll_ms": 100, "post_roll_ms": 150}).to_string());
    let resp = take_json(unsafe { capstudio_script_to_timeline_json(req.as_ptr()) });
    assert_eq!(resp["ok"], true, "{resp}");
    assert_eq!(resp["data"]["segment_count"], 2);
    assert_eq!(resp["data"]["unmatched_count"], 0);
    assert!(resp["data"]["total_duration_ms"].as_u64().unwrap_or(0) > 0);
    assert_eq!(resp["data"]["mean_coverage"], 1.0);
    assert_eq!(resp["data"]["selected_takes"], json!(["take_a", "take_b"]));

    let empty = cstr(&json!({"script_lines": []}).to_string());
    assert_err(&take_json(unsafe { capstudio_script_to_timeline_json(empty.as_ptr()) }), "script:empty");
}

#[test]
fn edl_hdr10plus_positive_ndf_df_and_invalid() {
    let ndf = cstr(&json!({"title": "CAPSTUDIO_M22", "drop_frame": false, "target_nits": 1000.0}).to_string());
    let resp = take_json(unsafe { capstudio_edl_hdr10plus_json(ndf.as_ptr()) });
    assert_eq!(resp["ok"], true, "{resp}");
    assert_eq!(resp["data"]["event_count"], 2);
    assert_eq!(resp["data"]["edl_roundtrip_ok"], true);
    assert_eq!(resp["data"]["fcpxml_114_valid"], true);
    assert_eq!(resp["data"]["t35_roundtrip_ok"], true);
    assert!(resp["data"]["t35_bytes_len"].as_u64().unwrap_or(0) > 7);
    assert_eq!(resp["data"]["target_nits"], 1000.0);

    let df = cstr(&json!({"title": "DF_TEST", "drop_frame": true, "target_nits": 4000.0}).to_string());
    let df_resp = take_json(unsafe { capstudio_edl_hdr10plus_json(df.as_ptr()) });
    assert_eq!(df_resp["ok"], true, "{df_resp}");
    assert_eq!(df_resp["data"]["edl_roundtrip_ok"], true);

    let bad_nits = cstr(&json!({"target_nits": 20000.0}).to_string());
    assert_err(&take_json(unsafe { capstudio_edl_hdr10plus_json(bad_nits.as_ptr()) }), "hdr:bad_nits");
}
