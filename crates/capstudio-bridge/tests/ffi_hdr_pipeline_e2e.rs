// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end C-ABI tests for `capstudio_hdr_pipeline_probe_json` (`M16.3b`).

use std::ffi::{CStr, CString};

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::ffi_hdr_pipeline::capstudio_hdr_pipeline_probe_json;
use serde_json::{Value, json};

fn call_hdr_probe(payload: &str) -> Value {
    let c_in = CString::new(payload).expect("valid CString");
    let raw = unsafe { capstudio_hdr_pipeline_probe_json(c_in.as_ptr()) };
    assert!(!raw.is_null());
    let text = unsafe { CStr::from_ptr(raw) }.to_str().expect("valid utf8").to_string();
    unsafe { capstudio_string_free(raw) };
    serde_json::from_str(&text).expect("valid JSON response")
}

#[test]
fn probes_all_working_spaces_tone_mappers_and_explicit_pixels() {
    for ws in ["sdr_bt709", "hdr_rec2100_pq", "hdr_rec2100_hlg"] {
        for tm in ["ag_x", "ag_x_punchy", "aces2_jmh", "reinhard_extended", "hable_filmic"] {
            let req = json!({
                "width": 1920,
                "height": 1080,
                "working_space": ws,
                "tone_mapper": tm,
                "target_peak_nits": 1000.0,
                "exposure_ev": 0.25,
                "saturation": 1.05,
                "tier": "desktop_standard"
            });
            let res = call_hdr_probe(&req.to_string());
            assert_eq!(res["ok"], true, "failed for {ws}/{tm}: {res}");
            assert_eq!(res["report"]["wgsl_validated"], true);
            assert_eq!(res["report"]["within_vram_budget"], true);
            assert_eq!(res["report"]["rgba16f_vram_bytes"], 1920 * 1080 * 8);
            assert_eq!(res["report"]["p010_bytes"], 1920 * 1080 * 3);
        }
    }

    let explicit = json!({
        "width": 2,
        "height": 2,
        "working_space": "hdr_rec2100_pq",
        "tone_mapper": "aces2_jmh",
        "target_peak_nits": 1000.0,
        "rgba16f_pixels": [
            [0.5, 0.5, 0.5, 1.0],
            [0.5, 0.5, 0.5, 1.0],
            [0.5, 0.5, 0.5, 1.0],
            [0.5, 0.5, 0.5, 1.0]
        ]
    });
    let res = call_hdr_probe(&explicit.to_string());
    assert_eq!(res["ok"], true);
    assert_eq!(res["report"]["uv_neutral_delta_max"], 0);
}

#[test]
fn rejects_null_malformed_odd_dims_vram_overflow_and_bad_nits_fail_closed() {
    let raw_null = unsafe { capstudio_hdr_pipeline_probe_json(std::ptr::null()) };
    assert!(!raw_null.is_null());
    let text_null = unsafe { CStr::from_ptr(raw_null) }.to_str().unwrap().to_string();
    unsafe { capstudio_string_free(raw_null) };
    let v_null: Value = serde_json::from_str(&text_null).unwrap();
    assert_eq!(v_null["ok"], false);

    assert_eq!(call_hdr_probe("")["ok"], false);
    assert_eq!(call_hdr_probe("{bad json")["ok"], false);

    let odd = json!({"width": 1921, "height": 1080});
    assert_eq!(call_hdr_probe(&odd.to_string())["ok"], false);

    let oom = json!({"width": 7680, "height": 4320, "tier": "mobile_low_ram"});
    assert_eq!(call_hdr_probe(&oom.to_string())["ok"], false);

    let bad_nits = json!({"width": 64, "height": 64, "target_peak_nits": 20.0});
    assert_eq!(call_hdr_probe(&bad_nits.to_string())["ok"], false);
}
