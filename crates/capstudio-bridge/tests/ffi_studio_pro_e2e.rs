// SPDX-License-Identifier: Apache-2.0

//! End-to-end C-ABI FFI tests for `ffi_studio_pro.rs` covering positive & negative paths
//! for `capstudio_enhance_voice_preview_json`, `capstudio_analyze_retention_json`, and
//! `capstudio_frame_cache_probe_json`.

use std::f32::consts::TAU;
use std::ffi::{CStr, CString, c_char};
use std::ptr;

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::ffi_studio_pro::{
    capstudio_analyze_retention_json, capstudio_enhance_voice_preview_json,
    capstudio_frame_cache_probe_json,
};
use serde_json::{Value, json};

unsafe fn take_json(ptr: *mut c_char) -> Value {
    assert!(!ptr.is_null(), "FFI response pointer must not be null");
    // SAFETY: `ptr` was allocated by `capstudio-bridge` FFI and freed right after parsing.
    let text = unsafe { CStr::from_ptr(ptr) }
        .to_str()
        .expect("FFI JSON must be valid UTF-8")
        .to_owned();
    unsafe { capstudio_string_free(ptr) };
    serde_json::from_str(&text).expect("FFI response must be valid JSON")
}

#[test]
fn voice_enhance_ffi_processes_real_pcm_and_rejects_invalid_inputs() {
    let sr = 16_000usize;
    let samples: Vec<f32> = (0usize..2_048)
        .map(|i| {
            let t = i as f32 / sr as f32;
            let voice = 0.28 * (TAU * 320.0 * t).sin();
            let rumble = 0.20 * (TAU * 35.0 * t).sin();
            let hiss = if i.is_multiple_of(2) { 0.012 } else { -0.012 };
            voice + rumble + hiss
        })
        .collect();

    let payload = CString::new(
        json!({
            "preset": "shorts_crisp",
            "sample_rate_hz": sr,
            "samples": samples,
            "include_output_samples": true
        })
        .to_string(),
    )
    .expect("valid cstring");

    let resp = unsafe { take_json(capstudio_enhance_voice_preview_json(payload.as_ptr())) };
    assert_eq!(resp["ok"], json!(true), "voice enhance FFI failed: {resp}");
    assert_eq!(resp["brickwall_safe"], json!(true));
    assert_eq!(resp["report"]["samples_processed"], json!(2_048));
    assert!(resp["report"]["peak_dbfs"].as_f64().unwrap() <= 0.001);
    assert_eq!(resp["output_samples"].as_array().unwrap().len(), 2_048);

    // Negative: null pointer fails closed.
    let null_resp = unsafe { take_json(capstudio_enhance_voice_preview_json(ptr::null())) };
    assert_eq!(null_resp["ok"], json!(false));

    // Negative: empty samples & out-of-range sample rate fail closed.
    let bad_req = CString::new(
        json!({
            "preset": "podcast_warm",
            "sample_rate_hz": 1_000,
            "samples": [0.1, 0.2]
        })
        .to_string(),
    )
    .expect("valid cstring");
    let bad_resp = unsafe { take_json(capstudio_enhance_voice_preview_json(bad_req.as_ptr())) };
    assert_eq!(bad_resp["ok"], json!(false));
}

#[test]
fn retention_analyzer_ffi_scores_timeline_and_rejects_malformed_specs() {
    let payload = CString::new(
        json!({
            "duration_ms": 12_000,
            "platform": "YoutubeShorts",
            "words": [
                { "text": "Wait", "start_ms": 1_600, "end_ms": 2_000, "has_emoji": false, "has_sfx": false },
                { "text": "watch", "start_ms": 2_100, "end_ms": 2_500, "has_emoji": false, "has_sfx": false },
                { "text": "this", "start_ms": 5_800, "end_ms": 6_200, "has_emoji": false, "has_sfx": false }
            ],
            "events": [
                { "timestamp_ms": 8_500, "kind": "Cut" }
            ]
        })
        .to_string(),
    )
    .expect("valid cstring");

    let resp = unsafe { take_json(capstudio_analyze_retention_json(payload.as_ptr())) };
    assert_eq!(resp["ok"], json!(true), "retention FFI failed: {resp}");
    assert!(resp["report"]["dead_air_ms"].as_u64().unwrap() >= 3_000);
    let suggestions = resp["report"]["suggestions"].as_array().unwrap();
    assert!(!suggestions.is_empty(), "expected actionable pacing fixes");
    for pair in suggestions.windows(2) {
        let prev_end = pair[0]["end_ms"].as_u64().unwrap();
        let next_start = pair[1]["start_ms"].as_u64().unwrap();
        assert!(prev_end <= next_start, "suggestions must be non-overlapping");
    }

    // Negative: null pointer and zero duration fail closed.
    let null_resp = unsafe { take_json(capstudio_analyze_retention_json(ptr::null())) };
    assert_eq!(null_resp["ok"], json!(false));

    let zero_dur = CString::new(
        json!({
            "duration_ms": 0,
            "platform": "TikTok",
            "words": [],
            "events": []
        })
        .to_string(),
    )
    .expect("valid cstring");
    let zero_resp = unsafe { take_json(capstudio_analyze_retention_json(zero_dur.as_ptr())) };
    assert_eq!(zero_resp["ok"], json!(false));
}

#[test]
fn frame_cache_probe_ffi_enforces_budget_platform_handles_and_surface_pause() {
    let positive = CString::new(
        json!({
            "platform": "Linux",
            "velocity_x": 1.0,
            "playhead_frame": 10,
            "clip_id": "clip-uhd",
            "pts_num": 10,
            "pts_den": 60,
            "submission_id": 7,
            "admissions": [{
                "key": {
                    "clip_id": "clip-uhd",
                    "pts_num": 10,
                    "pts_den": 60,
                    "tier": "Playback4k"
                },
                "width": 3840,
                "height": 2160,
                "format": "Nv12Biplanar8",
                "handle": {
                    "VaApiDmaBuf": {
                        "dma_buf_fd": 12,
                        "va_surface_id": 4,
                        "drm_modifier": 0,
                        "y_stride": 3840,
                        "uv_stride": 3840
                    }
                },
                "frame_index": 10,
                "is_keyframe": true,
                "submission_id": 7
            }]
        })
        .to_string(),
    )
    .expect("valid cstring");

    let resp = unsafe { take_json(capstudio_frame_cache_probe_json(positive.as_ptr())) };
    assert_eq!(resp["ok"], json!(true), "frame cache probe failed: {resp}");
    assert_eq!(resp["within_128mib_budget"], json!(true));
    assert_eq!(resp["outcome"]["cache_hit"], json!(true));
    assert_eq!(resp["outcome"]["decision"]["mode"], json!("RealtimePlayback4k"));
    assert_eq!(resp["stats"]["playback_4k_slots"], json!(1));

    // Negative 1: cross-platform handle mismatch (VideoToolbox IOSurface on Windows) fails closed.
    let mismatch = CString::new(
        json!({
            "platform": "Windows",
            "velocity_x": 1.0,
            "playhead_frame": 0,
            "clip_id": "clip-x",
            "pts_num": 0,
            "pts_den": 60,
            "admissions": [{
                "key": {
                    "clip_id": "clip-x",
                    "pts_num": 0,
                    "pts_den": 60,
                    "tier": "Playback4k"
                },
                "width": 1920,
                "height": 1080,
                "format": "Nv12Biplanar8",
                "handle": {
                    "VideoToolboxIoSurface": {
                        "cv_pixel_buffer_ptr": 1234,
                        "iosurface_id": 9,
                        "y_stride": 1920,
                        "uv_stride": 1920
                    }
                },
                "frame_index": 0,
                "is_keyframe": true,
                "submission_id": 1
            }]
        })
        .to_string(),
    )
    .expect("valid cstring");
    let mismatch_resp = unsafe { take_json(capstudio_frame_cache_probe_json(mismatch.as_ptr())) };
    assert_eq!(mismatch_resp["ok"], json!(false));

    // Negative 2: surface paused blocks scrub_lookup fail-closed.
    let paused = CString::new(
        json!({
            "platform": "Android",
            "velocity_x": 3.5,
            "playhead_frame": 20,
            "clip_id": "clip-android",
            "pts_num": 20,
            "pts_den": 60,
            "simulate_surface_pause": true
        })
        .to_string(),
    )
    .expect("valid cstring");
    let paused_resp = unsafe { take_json(capstudio_frame_cache_probe_json(paused.as_ptr())) };
    assert_eq!(paused_resp["ok"], json!(false));

    // Negative 3: null pointer fails closed.
    let null_resp = unsafe { take_json(capstudio_frame_cache_probe_json(ptr::null())) };
    assert_eq!(null_resp["ok"], json!(false));
}
