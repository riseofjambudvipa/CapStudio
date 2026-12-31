// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI `#171` (`capstudio_prompt_mask_track_json`):
//! Prompt-to-Mask temporal object tracking & SHA-256 content-addressed R8 alpha
//! strip cache (`SAM 2.1 Hiera-Tiny` Apache-2.0) with `<= 128 MiB` mobile RAM
//! verification, scene-cut auto-rekeyframing, and exact `0-LSB` bypass.

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_vfx::{
    DEFAULT_PROMPT_MASK_MODEL_ID, MAX_PROMPT_MASK_TRACK_FRAMES, PromptMaskTrackConfig,
    evaluate_prompt_mask_track,
};
use serde_json::{Value, json};

use crate::ffi_abi::{error_json, into_c_string};

const MAX_FFI_JSON_BYTES: usize = 4 * 1024 * 1024;

fn u32_field(input: &Value, key: &str, default: u32) -> Result<u32, String> {
    match input.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => {
            let raw = v
                .as_u64()
                .ok_or_else(|| format!("{key} must be a non-negative integer"))?;
            u32::try_from(raw).map_err(|_| format!("{key} exceeds u32::MAX"))
        }
    }
}

fn f32_field(input: &Value, key: &str, default: f32) -> Result<f32, String> {
    let val = match input.get(key) {
        None | Some(Value::Null) => default,
        Some(v) => {
            let raw = v
                .as_f64()
                .ok_or_else(|| format!("{key} must be a finite number"))?;
            raw as f32
        }
    };
    if !val.is_finite() {
        return Err(format!("{key} must be finite"));
    }
    Ok(val)
}

fn eval_prompt_mask_track_inner(raw: &str) -> Result<Value, String> {
    if raw.len() > MAX_FFI_JSON_BYTES {
        return Err("request_json exceeds 4 MiB payload limit".to_owned());
    }
    let input: Value =
        serde_json::from_str(raw).map_err(|e| format!("invalid prompt mask track json: {e}"))?;
    if !input.is_object() {
        return Err("request_json must be a JSON object".to_owned());
    }

    let model_id = input
        .get("model_id")
        .and_then(Value::as_str)
        .unwrap_or(DEFAULT_PROMPT_MASK_MODEL_ID)
        .to_owned();
    let license = input
        .get("license")
        .and_then(Value::as_str)
        .unwrap_or("Apache-2.0")
        .to_owned();
    let width = u32_field(&input, "width", 1280)?;
    let height = u32_field(&input, "height", 720)?;
    let frame_count = u32_field(&input, "frame_count", 16)? as usize;
    if frame_count == 0 || frame_count > MAX_PROMPT_MASK_TRACK_FRAMES {
        return Err(format!(
            "frame_count must be within 1..={MAX_PROMPT_MASK_TRACK_FRAMES}"
        ));
    }
    let point_x_norm = f32_field(&input, "point_x_norm", 0.5)?;
    let point_y_norm = f32_field(&input, "point_y_norm", 0.5)?;
    let positive_prompt = input
        .get("positive_prompt")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let occlusion_reinvoke_ratio = f32_field(&input, "occlusion_reinvoke_ratio", 0.15)?;
    let guided_radius = u32_field(&input, "guided_radius", 4)?;
    let scene_cut_reset = input
        .get("scene_cut_reset")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let bypass = input.get("bypass").and_then(Value::as_bool).unwrap_or(false);

    let cfg = PromptMaskTrackConfig {
        model_id,
        license,
        width,
        height,
        frame_count,
        point_x_norm,
        point_y_norm,
        positive_prompt,
        occlusion_reinvoke_ratio,
        guided_radius,
        scene_cut_reset,
        bypass,
    };

    let report = evaluate_prompt_mask_track(&cfg).map_err(|e| e.to_string())?;
    let first_cov = report
        .frames
        .first()
        .map_or(0.0, |f| f.foreground_coverage);
    Ok(json!({
        "model_id": report.model_id,
        "spdx_license": report.spdx_license,
        "width": report.width,
        "height": report.height,
        "frame_count": report.frame_count,
        "oracle_frames_evaluated": report.oracle_frames_evaluated,
        "decoder_invocations": report.decoder_invocations,
        "scene_cut_resets": report.scene_cut_resets,
        "cache_hits_on_replay": report.cache_hits_on_replay,
        "zero_lsb_bypass": report.zero_lsb_bypass,
        "estimated_ram_bytes": report.estimated_ram_bytes,
        "ram_within_128mib": report.ram_within_128mib,
        "root_alpha_sha256": report.root_alpha_sha256,
        "first_frame_coverage": first_cov
    }))
}

/// Panic-safe C-ABI `#171`: evaluates Prompt-to-Mask temporal object tracking
/// and SHA-256 content-addressed R8 alpha strip caching (`SAM 2.1 Hiera-Tiny`).
///
/// # Safety
/// - `request_json` must be either null or a valid, NUL-terminated UTF-8 C string.
/// - Returned pointer must be freed via `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_prompt_mask_track_json(
    request_json: *const c_char,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        if request_json.is_null() {
            return Err("request_json pointer is null".to_owned());
        }
        // SAFETY: Caller guarantees `request_json` is a valid NUL-terminated C string.
        let bytes = unsafe { CStr::from_ptr(request_json) }.to_bytes();
        if bytes.len() > MAX_FFI_JSON_BYTES {
            return Err("request_json exceeds 4 MiB payload limit".to_owned());
        }
        let raw = std::str::from_utf8(bytes)
            .map_err(|_| "request_json is not valid UTF-8".to_owned())?;
        eval_prompt_mask_track_inner(raw)
    }));

    match result {
        Ok(Ok(data)) => into_c_string(&json!({ "ok": true, "data": data }).to_string()),
        Ok(Err(msg)) => error_json(&msg),
        Err(_) => error_json("panic caught in capstudio_prompt_mask_track_json"),
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::CString;

    use super::*;
    use crate::ffi_abi::capstudio_string_free;

    fn call_ffi(payload: &str) -> Value {
        let cstr = CString::new(payload).expect("valid cstr");
        // SAFETY: `cstr` is NUL-terminated UTF-8; return pointer freed via `capstudio_string_free`.
        let ptr = unsafe { capstudio_prompt_mask_track_json(cstr.as_ptr()) };
        assert!(!ptr.is_null());
        // SAFETY: `ptr` is valid until `capstudio_string_free`.
        let text = unsafe { CStr::from_ptr(ptr) }
            .to_str()
            .expect("valid utf8")
            .to_owned();
        // SAFETY: `ptr` was allocated by `into_c_string`.
        unsafe { capstudio_string_free(ptr) };
        serde_json::from_str(&text).expect("valid response json")
    }

    #[test]
    fn ffi_prompt_mask_track_evaluates_sam21_cache_and_bypass() {
        let out = call_ffi(
            r#"{"model_id":"sam2.1-hiera-tiny-int8","license":"Apache-2.0","frame_count":8,"scene_cut_reset":true}"#,
        );
        assert_eq!(out["ok"], true);
        assert_eq!(out["data"]["frame_count"], 8);
        assert_eq!(out["data"]["cache_hits_on_replay"], 8);
        assert_eq!(out["data"]["ram_within_128mib"], true);
        assert_eq!(out["data"]["zero_lsb_bypass"], false);

        let bypass = call_ffi(r#"{"bypass":true,"frame_count":6}"#);
        assert_eq!(bypass["ok"], true);
        assert_eq!(bypass["data"]["zero_lsb_bypass"], true);
        assert_eq!(bypass["data"]["decoder_invocations"], 0);
    }

    #[test]
    fn ffi_prompt_mask_track_blocks_edgesam_noncommercial_and_null() {
        let blocked = call_ffi(r#"{"model_id":"EdgeSAM-Tiny","license":"Apache-2.0"}"#);
        assert_eq!(blocked["ok"], false);

        let blocked_lic = call_ffi(r#"{"model_id":"sam2.1-hiera-tiny","license":"S-Lab-1.0"}"#);
        assert_eq!(blocked_lic["ok"], false);

        // SAFETY: Passing null is explicitly guarded.
        let null_ptr = unsafe { capstudio_prompt_mask_track_json(std::ptr::null()) };
        // SAFETY: Valid pointer returned by `error_json`.
        let null_text = unsafe { CStr::from_ptr(null_ptr) }
            .to_str()
            .expect("utf8")
            .to_owned();
        // SAFETY: Free pointer.
        unsafe { capstudio_string_free(null_ptr) };
        let null_val: Value = serde_json::from_str(&null_text).expect("json");
        assert_eq!(null_val["ok"], false);
    }
}
