// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end positive and negative tests for Milestone 17.5 C-ABI exports:
//! - `capstudio_compute_video_scopes_json`
//! - `capstudio_detect_beats_json`
//! - `capstudio_multicam_autodirect_json`

use std::ffi::{CStr, CString, c_char};
use std::ptr;

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::{
    capstudio_compute_video_scopes_json, capstudio_detect_beats_json,
    capstudio_multicam_autodirect_json,
};
use serde_json::{Value, json};

fn take_json(ptr: *mut c_char) -> Value {
    assert!(!ptr.is_null(), "FFI returned null pointer");
    // SAFETY: Pointer was allocated by capstudio-bridge and is freed immediately below.
    let text = unsafe { CStr::from_ptr(ptr) }
        .to_str()
        .expect("FFI returned invalid UTF-8")
        .to_owned();
    unsafe { capstudio_string_free(ptr) };
    serde_json::from_str(&text).expect("FFI returned invalid JSON")
}

fn call_scopes(spec: &Value) -> Value {
    let raw = CString::new(spec.to_string()).expect("valid CString");
    take_json(unsafe { capstudio_compute_video_scopes_json(raw.as_ptr()) })
}

fn call_beats(spec: &Value) -> Value {
    let raw = CString::new(spec.to_string()).expect("valid CString");
    take_json(unsafe { capstudio_detect_beats_json(raw.as_ptr()) })
}

fn call_multicam(spec: &Value) -> Value {
    let raw = CString::new(spec.to_string()).expect("valid CString");
    take_json(unsafe { capstudio_multicam_autodirect_json(raw.as_ptr()) })
}

#[test]
fn compute_video_scopes_smpte_bars_and_explicit_rgba8_roundtrip() {
    let smpte = call_scopes(&json!({
        "width": 56,
        "height": 16,
        "use_smpte_bars": true,
        "color_space": "rec709",
        "columns": 28,
        "bins": 64
    }));
    assert_eq!(smpte["ok"], true, "smpte failed: {smpte}");
    let data = &smpte["data"];
    assert_eq!(data["width"], 56);
    assert_eq!(data["height"], 16);
    assert_eq!(data["color_space"], "rec709");
    assert_eq!(data["luma_waveform"].as_array().map(Vec::len), Some(28));
    assert_eq!(data["rgb_parade"]["r"].as_array().map(Vec::len), Some(28));
    assert_eq!(data["histogram"]["bins"], 64);
    assert_eq!(data["gamut_stats"]["broadcast_safe"], true);
    assert!(data["vectorscope"]["peak_saturation"].as_f64().unwrap_or(0.0) > 0.4);

    // Explicit 4x4 pure green RGBA8 frame in BT.2020.
    let mut green_rgba = Vec::with_capacity(4 * 4 * 4);
    for _ in 0..16 {
        green_rgba.extend_from_slice(&[0_u8, 255, 0, 255]);
    }
    let explicit = call_scopes(&json!({
        "width": 4,
        "height": 4,
        "rgba_bytes": green_rgba,
        "color_space": "bt2020",
        "columns": 16,
        "bins": 32
    }));
    assert_eq!(explicit["ok"], true, "explicit failed: {explicit}");
    assert_eq!(explicit["data"]["color_space"], "bt2020");
    assert!(explicit["data"]["gamut_stats"]["avg_luma_ire"].as_f64().unwrap_or(0.0) > 65.0);
}

#[test]
fn compute_video_scopes_fails_closed_on_null_bad_json_and_out_of_bounds() {
    let null_resp = take_json(unsafe { capstudio_compute_video_scopes_json(ptr::null()) });
    assert_eq!(null_resp["ok"], false);

    let bad_json = CString::new("{not valid json").expect("valid CString");
    let bad_resp = take_json(unsafe { capstudio_compute_video_scopes_json(bad_json.as_ptr()) });
    assert_eq!(bad_resp["ok"], false);

    let zero_dims = call_scopes(&json!({
        "width": 0,
        "height": 16,
        "use_smpte_bars": true
    }));
    assert_eq!(zero_dims["ok"], false);

    let oversized = call_scopes(&json!({
        "width": 512,
        "height": 512,
        "use_smpte_bars": true
    }));
    assert_eq!(oversized["ok"], false);

    let bad_cs = call_scopes(&json!({
        "width": 16,
        "height": 16,
        "use_smpte_bars": true,
        "color_space": "aces_cg"
    }));
    assert_eq!(bad_cs["ok"], false);

    let mismatched_len = call_scopes(&json!({
        "width": 4,
        "height": 4,
        "rgba_bytes": [255, 0, 0, 255]
    }));
    assert_eq!(mismatched_len["ok"], false);
}

#[test]
fn detect_beats_synthetic_bpm_and_cut_snapping_roundtrip() {
    let resp = call_beats(&json!({
        "sample_rate": 48_000,
        "min_bpm": 80.0,
        "max_bpm": 160.0,
        "sensitivity": 1.0,
        "beats_per_bar": 4,
        "synthetic_bpm": 120.0,
        "duration_ms": 4_000,
        "candidate_cuts_ms": [480, 1_960, 3_020]
    }));
    assert_eq!(resp["ok"], true, "beats failed: {resp}");
    let grid = &resp["data"]["beat_grid"];
    let bpm = grid["estimated_bpm"].as_f64().unwrap_or(0.0);
    assert!(
        (bpm - 120.0).abs() <= 4.0,
        "expected ~120 BPM, got {bpm}"
    );
    assert!(grid["confidence"].as_f64().unwrap_or(0.0) > 0.2);
    assert!(grid["beats"].as_array().map_or(0, Vec::len) >= 6);

    let cuts = resp["data"]["snapped_cuts"]
        .as_array()
        .expect("snapped_cuts array");
    assert_eq!(cuts.len(), 3);
    assert!(cuts.iter().any(|c| c["snapped_to_beat"] == true));
}

#[test]
fn detect_beats_fails_closed_on_null_bad_json_and_out_of_bounds() {
    let null_resp = take_json(unsafe { capstudio_detect_beats_json(ptr::null()) });
    assert_eq!(null_resp["ok"], false);

    let bad_json = CString::new("not-json").expect("valid CString");
    let bad_resp = take_json(unsafe { capstudio_detect_beats_json(bad_json.as_ptr()) });
    assert_eq!(bad_resp["ok"], false);

    let missing_source = call_beats(&json!({
        "sample_rate": 48_000
    }));
    assert_eq!(missing_source["ok"], false);

    let bad_bpm_range = call_beats(&json!({
        "sample_rate": 48_000,
        "min_bpm": 180.0,
        "max_bpm": 90.0,
        "synthetic_bpm": 120.0,
        "duration_ms": 2_000
    }));
    assert_eq!(bad_bpm_range["ok"], false);

    let huge_duration = call_beats(&json!({
        "sample_rate": 48_000,
        "synthetic_bpm": 120.0,
        "duration_ms": 120_000
    }));
    assert_eq!(huge_duration["ok"], false);

    let unsorted_cuts = call_beats(&json!({
        "sample_rate": 48_000,
        "synthetic_bpm": 120.0,
        "duration_ms": 2_000,
        "candidate_cuts_ms": [1_500, 500]
    }));
    assert_eq!(unsorted_cuts["ok"], false);
}

#[test]
fn multicam_autodirect_plans_contiguous_cuts_with_overlap_and_silence_wide() {
    let resp = call_multicam(&json!({
        "total_duration_ms": 12_000,
        "min_shot_duration_ms": 1_500,
        "wide_shot_on_overlap": true,
        "wide_shot_on_silence": true,
        "angles": [
            {
                "angle_id": "cam_wide",
                "label": "Wide Two-Shot",
                "media_uri": "asset://cam_wide.mp4",
                "speaker_id": null,
                "is_wide_shot": true,
                "sync_offset_ms": 0
            },
            {
                "angle_id": "cam_host",
                "label": "Host Close-Up",
                "media_uri": "asset://cam_host.mp4",
                "speaker_id": "host",
                "is_wide_shot": false,
                "sync_offset_ms": 12
            },
            {
                "angle_id": "cam_guest",
                "label": "Guest Close-Up",
                "media_uri": "asset://cam_guest.mp4",
                "speaker_id": "guest",
                "is_wide_shot": false,
                "sync_offset_ms": -8
            }
        ],
        "segments": [
            { "speaker_id": "host", "start_ms": 0, "end_ms": 4_000, "energy_db": -14.0 },
            { "speaker_id": "host", "start_ms": 4_000, "end_ms": 6_000, "energy_db": -16.0 },
            { "speaker_id": "guest", "start_ms": 4_000, "end_ms": 6_000, "energy_db": -15.0 },
            { "speaker_id": "guest", "start_ms": 6_000, "end_ms": 10_000, "energy_db": -13.5 }
        ]
    }));
    assert_eq!(resp["ok"], true, "multicam failed: {resp}");
    let data = &resp["data"];
    assert_eq!(data["total_duration_ms"], 12_000);
    let cuts = data["cuts"].as_array().expect("cuts array");
    assert_eq!(cuts.len(), 4);
    assert_eq!(cuts[0]["angle_id"], "cam_host");
    assert_eq!(cuts[1]["angle_id"], "cam_wide"); // overlap wide shot
    assert_eq!(cuts[2]["angle_id"], "cam_guest");
    assert_eq!(cuts[3]["angle_id"], "cam_wide"); // silence wide shot
    assert_eq!(cuts.first().unwrap()["start_ms"], 0);
    assert_eq!(cuts.last().unwrap()["end_ms"], 12_000);
}

#[test]
fn multicam_autodirect_fails_closed_on_null_bad_json_and_invalid_inputs() {
    let null_resp = take_json(unsafe { capstudio_multicam_autodirect_json(ptr::null()) });
    assert_eq!(null_resp["ok"], false);

    let bad_json = CString::new("{broken").expect("valid CString");
    let bad_resp = take_json(unsafe { capstudio_multicam_autodirect_json(bad_json.as_ptr()) });
    assert_eq!(bad_resp["ok"], false);

    let empty_angles = call_multicam(&json!({
        "total_duration_ms": 5_000,
        "angles": [],
        "segments": []
    }));
    assert_eq!(empty_angles["ok"], false);

    let zero_duration = call_multicam(&json!({
        "total_duration_ms": 0,
        "angles": [
            {
                "angle_id": "cam_a",
                "label": "Cam A",
                "media_uri": "asset://a.mp4",
                "speaker_id": "host",
                "is_wide_shot": false,
                "sync_offset_ms": 0
            }
        ],
        "segments": []
    }));
    assert_eq!(zero_duration["ok"], false);
}
