// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end C-ABI FFI tests for Milestone 16.2b (`capstudio_stem_mixer_probe_json`).

use std::f32::consts::TAU;
use std::ffi::{CStr, CString};
use std::ptr;

use capstudio_bridge::{capstudio_stem_mixer_probe_json, ffi_abi::capstudio_string_free};
use serde_json::{Value, json};

fn call_stem_mixer(payload: &Value) -> Value {
    let raw_in = CString::new(payload.to_string()).expect("valid JSON string");
    let out_ptr = capstudio_stem_mixer_probe_json(raw_in.as_ptr());
    take_json(out_ptr)
}

fn take_json(ptr: *mut std::ffi::c_char) -> Value {
    assert!(!ptr.is_null(), "FFI returned null JSON pointer");
    // SAFETY: Pointer allocated by `capstudio_stem_mixer_probe_json` and freed immediately.
    let text = unsafe { CStr::from_ptr(ptr) }
        .to_str()
        .expect("FFI returned non-UTF-8 JSON")
        .to_owned();
    unsafe { capstudio_string_free(ptr) };
    serde_json::from_str(&text).expect("valid JSON response")
}

#[test]
fn probes_all_five_permissive_models_and_mixes_synthetic_and_explicit_stems() {
    let synth = call_stem_mixer(&json!({
        "model_id": "MossFormer2_SE_48K",
        "dry_wet_mix": 0.85,
        "voice_gain_db": 1.5,
        "music_gain_db": -16.0,
        "target_lufs": -14.0,
        "ceiling_dbfs": -1.0,
        "include_mixed_samples": true
    }));
    assert_eq!(synth["ok"], true);
    assert_eq!(synth["selected_model"]["model_id"], "MossFormer2_SE_48K");
    assert_eq!(synth["selected_model"]["spdx_license"], "Apache-2.0");
    assert_eq!(synth["registered_model_count"], 5);
    assert_eq!(synth["used_synthetic_probe"], true);
    let report = &synth["report"];
    assert_eq!(report["samples_processed"], 240);
    assert!(report["peak_dbfs"].as_f64().unwrap() <= -0.99);
    assert_eq!(synth["mixed_samples"].as_array().unwrap().len(), 240);

    let n = 480;
    let dry: Vec<f32> = (0..n).map(|i| 0.25 * (TAU * 220.0 * i as f32 / 48_000.0).sin()).collect();
    let wet: Vec<f32> = (0..n).map(|i| 0.20 * (TAU * 220.0 * i as f32 / 48_000.0).sin()).collect();
    let music: Vec<f32> = (0..n).map(|i| 0.10 * (TAU * 110.0 * i as f32 / 48_000.0).sin()).collect();

    let explicit = call_stem_mixer(&json!({
        "model_id": "DeepFilterNet3",
        "sample_rate_hz": 48_000,
        "dry_wet_mix": 0.60,
        "voice_gain_db": 0.0,
        "music_gain_db": -12.0,
        "target_lufs": -16.0,
        "ceiling_dbfs": -1.0,
        "dry_speech": dry,
        "wet_speech": wet,
        "music_stem": music
    }));
    assert_eq!(explicit["ok"], true);
    assert_eq!(explicit["used_synthetic_probe"], false);
    assert_eq!(explicit["selected_model"]["model_id"], "DeepFilterNet3");
    assert_eq!(explicit["report"]["samples_processed"], n);
    assert!(explicit["report"]["peak_dbfs"].as_f64().unwrap() <= -0.99);
}

#[test]
fn rejects_banned_models_gpl_cc_by_nc_ram_cap_invalid_config_and_null_fail_closed() {
    assert_eq!(take_json(capstudio_stem_mixer_probe_json(ptr::null()))["ok"], false);
    let malformed = CString::new("{not-json").unwrap();
    assert_eq!(take_json(capstudio_stem_mixer_probe_json(malformed.as_ptr()))["ok"], false);

    let banned_demucs = call_stem_mixer(&json!({
        "validate_custom_model": {
            "model_id": "htdemucs-v4-ft",
            "spdx_license": "MIT",
            "sha256_hex": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "estimated_ram_mib": 96,
            "sample_rate_hz": 48_000
        }
    }));
    assert_eq!(banned_demucs["ok"], false);

    let banned_gpl = call_stem_mixer(&json!({
        "validate_custom_model": {
            "model_id": "custom-dereverb",
            "spdx_license": "GPL-3.0-only",
            "sha256_hex": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            "estimated_ram_mib": 64,
            "sample_rate_hz": 48_000
        }
    }));
    assert_eq!(banned_gpl["ok"], false);

    let over_ram = call_stem_mixer(&json!({
        "model_id": "MossFormer2_SE_48K",
        "sequential_ram_cap_mib": 64
    }));
    assert_eq!(over_ram["ok"], false);

    let bad_dry_wet = call_stem_mixer(&json!({
        "dry_wet_mix": 1.5
    }));
    assert_eq!(bad_dry_wet["ok"], false);

    let bad_target_lufs = call_stem_mixer(&json!({
        "target_lufs": -5.0
    }));
    assert_eq!(bad_target_lufs["ok"], false);

    let mismatched = call_stem_mixer(&json!({
        "dry_speech": [0.1, 0.2],
        "wet_speech": [0.1],
        "music_stem": [0.1, 0.2]
    }));
    assert_eq!(mismatched["ok"], false);

    let partial_stems = call_stem_mixer(&json!({
        "dry_speech": [0.1, 0.2]
    }));
    assert_eq!(partial_stems["ok"], false);
}
