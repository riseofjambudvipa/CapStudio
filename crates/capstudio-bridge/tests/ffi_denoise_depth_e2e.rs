// SPDX-License-Identifier: Apache-2.0

//! End-to-end C-ABI FFI tests for `ffi_denoise_depth.rs` (Milestone 14.3):
//! - `capstudio_denoise_matting_probe_json`: permissive model registration/activation
//!   (`DeepFilterNet3`, `MediaPipe Selfie`), `SpdxModelLicenseFirewall` enforcement,
//!   banned model rejection (`RMBG-2.0`, `RobustVideoMatting`), RAM/weight/SHA-256
//!   tamper checks, and temporal EMA matte smoothing.
//! - `capstudio_depth_behind_subject_probe_json`: `DepthCompositeUniforms` validation,
//!   `naga` WGSL verification, 3-layer CPU parity compositing (`BG -> caption -> FG`),
//!   and fail-closed boundary checks.

use std::ffi::{CStr, CString, c_char};
use std::ptr;

use capstudio_ai_offline::sha256_hex;
use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::{
    capstudio_denoise_matting_probe_json, capstudio_depth_behind_subject_probe_json,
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

fn call_denoise_probe(body: &Value) -> Value {
    let raw = CString::new(body.to_string()).expect("valid cstring");
    unsafe { take_json(capstudio_denoise_matting_probe_json(raw.as_ptr())) }
}

fn call_depth_probe(body: &Value) -> Value {
    let raw = CString::new(body.to_string()).expect("valid cstring");
    unsafe { take_json(capstudio_depth_behind_subject_probe_json(raw.as_ptr())) }
}

#[test]
fn denoise_matting_ffi_accepts_permissive_models_and_runs_ema_probe() {
    // 1. Activate default DeepFilterNet3 (MIT) + EMA smoothing probe.
    let df_resp = call_denoise_probe(&json!({
        "device_tier": "mobile128_mb",
        "include_default_models": true,
        "activate_model_id": "deepfilternet3-48k-onnx",
        "activate_payload_utf8": "capstudio-m13-deepfilternet3-48k-onnx-v1",
        "sample_rate_hz_hint": 48_000,
        "matting_mode_hint": { "is_export": false, "is_object_cutout": false },
        "ema_probe": {
            "prev_matte": [0, 100, 200, 255],
            "curr_matte": [100, 200, 100, 255],
            "alpha": 0.5,
            "include_smoothed_matte": true
        }
    }));
    assert_eq!(df_resp["ok"], json!(true), "DeepFilterNet3 failed: {df_resp}");
    assert_eq!(df_resp["registered_model_count"], json!(5));
    assert_eq!(df_resp["active_model"]["model_id"], json!("deepfilternet3-48k-onnx"));
    assert_eq!(df_resp["active_model"]["license_spdx"], json!("MIT"));
    assert_eq!(df_resp["recommended_denoiser"], json!("deepfilternet3"));
    assert_eq!(df_resp["recommended_matting"], json!("mediapipe_selfie"));
    assert_eq!(df_resp["ema_result"]["pixel_count"], json!(4));
    assert_eq!(df_resp["ema_result"]["smoothed_matte"], json!([50, 150, 150, 255]));

    // 2. Activate default MediaPipe Selfie Segmentation (Apache-2.0).
    let mp_resp = call_denoise_probe(&json!({
        "device_tier": "mobile128_mb",
        "include_default_models": true,
        "activate_model_id": "mediapipe-selfie-seg-onnx",
        "activate_payload_utf8": "capstudio-m13-mediapipe-selfie-seg-onnx-v1",
        "sample_rate_hz_hint": 16_000,
        "matting_mode_hint": { "is_export": true, "is_object_cutout": false }
    }));
    assert_eq!(mp_resp["ok"], json!(true), "MediaPipe Selfie failed: {mp_resp}");
    assert_eq!(mp_resp["active_model"]["model_id"], json!("mediapipe-selfie-seg-onnx"));
    assert_eq!(mp_resp["active_model"]["license_spdx"], json!("Apache-2.0"));
    assert_eq!(mp_resp["recommended_denoiser"], json!("gtcrn_int8"));
    assert_eq!(mp_resp["recommended_matting"], json!("modnet_fp16"));

    // 3. Register and activate a custom BSD-3-Clause model with raw payload bytes.
    let custom_bytes = vec![10_u8, 20, 30, 40, 50];
    let custom_resp = call_denoise_probe(&json!({
        "device_tier": "mobile128_mb",
        "include_default_models": false,
        "custom_models": [{
            "model_id": "custom-clean-speech-int8",
            "task": "speech_denoise",
            "license_spdx": "BSD-3-Clause",
            "weight_mib": 12.5,
            "estimated_ram_mb": 48,
            "sha256_hex": sha256_hex(&custom_bytes),
            "sample_rate_hz": 48_000
        }],
        "activate_model_id": "custom-clean-speech-int8",
        "activate_payload_bytes": custom_bytes
    }));
    assert_eq!(custom_resp["ok"], json!(true), "custom model failed: {custom_resp}");
    assert_eq!(custom_resp["registered_model_count"], json!(1));
    assert_eq!(custom_resp["active_model"]["license_spdx"], json!("BSD-3-Clause"));
}

#[test]
fn denoise_matting_ffi_blocks_banned_gpl_nc_oversized_and_tampered_models() {
    let valid_hash = sha256_hex(b"dummy-weights");

    // 1. Banned model ID: RMBG-2.0 (even if claiming MIT).
    let rmbg_resp = call_denoise_probe(&json!({
        "include_default_models": false,
        "custom_models": [{
            "model_id": "RMBG-2.0",
            "task": "portrait_matting",
            "license_spdx": "MIT",
            "weight_mib": 20.0,
            "estimated_ram_mb": 64,
            "sha256_hex": valid_hash
        }]
    }));
    assert_eq!(rmbg_resp["ok"], json!(false));

    // 2. Banned model ID: RobustVideoMatting.
    let rvm_resp = call_denoise_probe(&json!({
        "include_default_models": false,
        "custom_models": [{
            "model_id": "RobustVideoMatting-mobilenetv3",
            "task": "portrait_matting",
            "license_spdx": "Apache-2.0",
            "weight_mib": 15.0,
            "estimated_ram_mb": 48,
            "sha256_hex": valid_hash
        }]
    }));
    assert_eq!(rvm_resp["ok"], json!(false));

    // 3. Disallowed SPDX licenses via SpdxModelLicenseFirewall (GPL-3.0, CC-BY-NC-4.0).
    for bad_license in ["GPL-3.0", "LGPL-2.1", "CC-BY-NC-4.0", "AGPL-3.0", ""] {
        let resp = call_denoise_probe(&json!({
            "include_default_models": false,
            "custom_models": [{
                "model_id": "clean-name-matting",
                "task": "portrait_matting",
                "license_spdx": bad_license,
                "weight_mib": 10.0,
                "estimated_ram_mb": 32,
                "sha256_hex": valid_hash
            }]
        }));
        assert_eq!(
            resp["ok"],
            json!(false),
            "license `{bad_license}` must fail closed"
        );
    }

    // 4. Oversized mobile weight (>50 MiB denoiser on mobile128_mb) fails closed.
    let heavy_weight_resp = call_denoise_probe(&json!({
        "device_tier": "mobile128_mb",
        "include_default_models": false,
        "custom_models": [{
            "model_id": "heavy-denoiser-onnx",
            "task": "speech_denoise",
            "license_spdx": "MIT",
            "weight_mib": 62.0,
            "estimated_ram_mb": 96,
            "sha256_hex": valid_hash
        }]
    }));
    assert_eq!(heavy_weight_resp["ok"], json!(false));

    // 5. Oversized mobile RAM (>128 MiB on mobile128_mb) fails closed.
    let heavy_ram_resp = call_denoise_probe(&json!({
        "device_tier": "mobile128_mb",
        "include_default_models": false,
        "custom_models": [{
            "model_id": "heavy-ram-matting-onnx",
            "task": "portrait_matting",
            "license_spdx": "Apache-2.0",
            "weight_mib": 24.0,
            "estimated_ram_mb": 256,
            "sha256_hex": valid_hash
        }]
    }));
    assert_eq!(heavy_ram_resp["ok"], json!(false));

    // 6. Tampered payload (SHA-256 mismatch) fails closed on activation.
    let tampered_resp = call_denoise_probe(&json!({
        "device_tier": "mobile128_mb",
        "include_default_models": true,
        "activate_model_id": "deepfilternet3-48k-onnx",
        "activate_payload_utf8": "tampered-onnx-weights-bytes"
    }));
    assert_eq!(tampered_resp["ok"], json!(false));

    // 7. Invalid EMA alpha and null pointer fail closed.
    let bad_ema_resp = call_denoise_probe(&json!({
        "ema_probe": {
            "prev_matte": [10, 20],
            "curr_matte": [30, 40],
            "alpha": 1.5
        }
    }));
    assert_eq!(bad_ema_resp["ok"], json!(false));

    let null_resp = unsafe { take_json(capstudio_denoise_matting_probe_json(ptr::null())) };
    assert_eq!(null_resp["ok"], json!(false));
}

#[test]
fn depth_behind_subject_ffi_validates_wgsl_and_composites_three_layers_with_parity() {
    // 2x1 frame:
    // - Pixel 0 (matte = 0): background [20, 40, 60, 255] + opaque yellow caption [250, 220, 10, 255]
    //   => caption is visible in front of BG because subject matte is 0.
    // - Pixel 1 (matte = 255): same BG + caption, foreground subject [10, 180, 90, 255]
    //   => foreground subject occludes caption ("depth behind subject").
    let resp = call_depth_probe(&json!({
        "width": 2,
        "height": 1,
        "uniforms": {
            "matte_threshold": 0.5,
            "edge_feather": 0.1,
            "spill_suppress": 0.25,
            "caption_opacity": 1.0
        },
        "bg_rgba": [20, 40, 60, 255, 20, 40, 60, 255],
        "caption_rgba": [250, 220, 10, 255, 250, 220, 10, 255],
        "fg_rgba": [10, 180, 90, 255, 10, 180, 90, 255],
        "matte_r8": [0, 255],
        "include_output_rgba": true
    }));

    assert_eq!(resp["ok"], json!(true), "depth probe failed: {resp}");
    assert_eq!(resp["wgsl_validated"], json!(true));
    assert_eq!(resp["wgsl_entry_point"], json!("main"));
    assert_eq!(resp["wgsl_workgroup_size"], json!([8, 8, 1]));
    assert!(resp["wgsl_bytes"].as_u64().unwrap() > 200);
    assert_eq!(resp["pixel_stats"]["pixel_count"], json!(2));
    assert_eq!(resp["pixel_stats"]["foreground_pixel_count"], json!(1));
    assert_eq!(resp["pixel_stats"]["background_pixel_count"], json!(1));
    assert_eq!(resp["pixel_stats"]["opaque_alpha_verified"], json!(true));
    assert_eq!(
        resp["pixel_stats"]["output_sha256_hex"]
            .as_str()
            .unwrap()
            .len(),
        64
    );
    // Exact 3-layer parity: pixel 0 is caption [250, 220, 10, 255], pixel 1 is FG [10, 180, 90, 255].
    assert_eq!(
        resp["output_rgba"],
        json!([250, 220, 10, 255, 10, 180, 90, 255])
    );
}

#[test]
fn depth_behind_subject_ffi_rejects_oversized_dims_invalid_uniforms_and_null_pointers() {
    // 1. Null pointer fails closed.
    let null_resp = unsafe { take_json(capstudio_depth_behind_subject_probe_json(ptr::null())) };
    assert_eq!(null_resp["ok"], json!(false));

    // 2. Oversized dimensions (>256) fail closed.
    let oversized_dim = call_depth_probe(&json!({
        "width": 512,
        "height": 512,
        "bg_rgba": [],
        "caption_rgba": [],
        "fg_rgba": [],
        "matte_r8": []
    }));
    assert_eq!(oversized_dim["ok"], json!(false));

    // 3. Oversized total pixel count (>16,384) fails closed even when each dim <= 256.
    let oversized_px = call_depth_probe(&json!({
        "width": 200,
        "height": 200,
        "bg_rgba": [],
        "caption_rgba": [],
        "fg_rgba": [],
        "matte_r8": []
    }));
    assert_eq!(oversized_px["ok"], json!(false));

    // 4. Invalid uniforms (matte_threshold out of [0.05, 0.95]) fail closed.
    let bad_uniform = call_depth_probe(&json!({
        "width": 1,
        "height": 1,
        "uniforms": {
            "matte_threshold": 0.01,
            "edge_feather": 0.1,
            "spill_suppress": 0.2,
            "caption_opacity": 1.0
        },
        "bg_rgba": [0, 0, 0, 255],
        "caption_rgba": [255, 255, 255, 255],
        "fg_rgba": [128, 128, 128, 255],
        "matte_r8": [255]
    }));
    assert_eq!(bad_uniform["ok"], json!(false));

    // 5. Buffer length mismatch fails closed.
    let bad_buf = call_depth_probe(&json!({
        "width": 2,
        "height": 1,
        "bg_rgba": [0, 0, 0, 255],
        "caption_rgba": [0, 0, 0, 255, 0, 0, 0, 255],
        "fg_rgba": [0, 0, 0, 255, 0, 0, 0, 255],
        "matte_r8": [0, 255]
    }));
    assert_eq!(bad_buf["ok"], json!(false));
}
