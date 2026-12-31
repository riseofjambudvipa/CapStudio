// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI `#170` (`capstudio_cine_focus_rack_json`):
//! Keyframed CineFocus rack-focus pull & 3x3 Sobel depth-normal virtual
//! relighting (`Video Depth Anything Small` / `Depth Anything V2 Small`
//! Apache-2.0) with `<= 32 MiB` mobile VRAM verification, `0-LSB` bypass,
//! and Naga WGSL parity.

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_shaders::{
    CineFocusRackConfig, CineFocusRackKeyframe, DEFAULT_CINE_FOCUS_MODEL_ID,
    MAX_CINE_FOCUS_RACK_FRAMES, evaluate_cine_focus_rack,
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

fn eval_cine_focus_rack_inner(raw: &str) -> Result<Value, String> {
    if raw.len() > MAX_FFI_JSON_BYTES {
        return Err("request_json exceeds 4 MiB payload limit".to_owned());
    }
    let input: Value =
        serde_json::from_str(raw).map_err(|e| format!("invalid cine focus rack json: {e}"))?;
    if !input.is_object() {
        return Err("request_json must be a JSON object".to_owned());
    }

    let model_id = input
        .get("model_id")
        .and_then(Value::as_str)
        .unwrap_or(DEFAULT_CINE_FOCUS_MODEL_ID)
        .to_owned();
    let license = input
        .get("license")
        .and_then(Value::as_str)
        .unwrap_or("Apache-2.0")
        .to_owned();
    let width = u32_field(&input, "width", 1920)?;
    let height = u32_field(&input, "height", 1080)?;
    let fps = u32_field(&input, "fps", 30)?;
    let frame_count = u32_field(&input, "frame_count", 12)? as usize;
    if frame_count == 0 || frame_count > MAX_CINE_FOCUS_RACK_FRAMES {
        return Err(format!(
            "frame_count must be within 1..={MAX_CINE_FOCUS_RACK_FRAMES}"
        ));
    }
    let start_focus_depth = f32_field(&input, "start_focus_depth", 0.25)?;
    let end_focus_depth = f32_field(&input, "end_focus_depth", 0.78)?;
    let aperture_fstop = f32_field(&input, "aperture_fstop", 2.0)?;
    let start_azimuth_deg = f32_field(&input, "start_azimuth_deg", 35.0)?;
    let end_azimuth_deg = f32_field(&input, "end_azimuth_deg", 115.0)?;
    let relight_intensity = f32_field(&input, "relight_intensity", 0.55)?;
    let focal_length_mm = f32_field(&input, "focal_length_mm", 50.0)?;
    let max_coc_px = f32_field(&input, "max_coc_px", 12.0)?;
    let bypass = input.get("bypass").and_then(Value::as_bool).unwrap_or(false);
    let scene_cut_end = input
        .get("scene_cut_reset")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let duration_ms = ((frame_count as u32).saturating_mul(1000) / fps.max(1)).max(100);
    let cfg = CineFocusRackConfig {
        model_id,
        license,
        width,
        height,
        fps,
        frame_count,
        focal_length_mm,
        max_coc_px,
        bypass,
        keyframes: vec![
            CineFocusRackKeyframe {
                time_ms: 0,
                focus_depth: start_focus_depth,
                aperture_fstop,
                light_azimuth_deg: start_azimuth_deg,
                relight_intensity,
                scene_cut_reset: false,
            },
            CineFocusRackKeyframe {
                time_ms: duration_ms,
                focus_depth: end_focus_depth,
                aperture_fstop,
                light_azimuth_deg: end_azimuth_deg,
                relight_intensity,
                scene_cut_reset: scene_cut_end,
            },
        ],
    };

    let report = evaluate_cine_focus_rack(&cfg).map_err(|e| e.to_string())?;
    let first_coc = report.samples.first().map_or(0.0, |s| s.background_coc_px);
    let last_coc = report.samples.last().map_or(0.0, |s| s.background_coc_px);
    Ok(json!({
        "model_id": report.model_id,
        "spdx_license": report.spdx_license,
        "frame_count": report.samples.len(),
        "vram_bytes": report.vram_bytes,
        "vram_within_mobile_cap": report.vram_within_mobile_cap,
        "wgsl_validated": report.wgsl_validated,
        "all_frames_zero_lsb_bypass": report.all_frames_zero_lsb_bypass,
        "scene_cut_resets": report.scene_cut_resets,
        "first_background_coc_px": first_coc,
        "last_background_coc_px": last_coc,
        "samples": report.samples
    }))
}

/// Panic-safe C-ABI `#170`: evaluates keyframed CineFocus rack-focus pull and
/// Sobel depth-normal virtual relighting (`Video Depth Anything Small` /
/// `Depth Anything V2 Small` Apache-2.0) with `<= 32 MiB` VRAM cap & `0-LSB` bypass.
///
/// # Safety
/// - `req_json` must be a valid NUL-terminated UTF-8 C string (non-null).
/// - Caller must release the returned C string with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_cine_focus_rack_json(req_json: *const c_char) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        if req_json.is_null() {
            return Err("req_json pointer is null".to_owned());
        }
        // SAFETY: Caller guarantees `req_json` points to a valid NUL-terminated C string.
        let bytes = unsafe { CStr::from_ptr(req_json) }.to_bytes();
        if bytes.len() > MAX_FFI_JSON_BYTES {
            return Err("request_json exceeds 4 MiB payload limit".to_owned());
        }
        let raw = std::str::from_utf8(bytes)
            .map_err(|_| "req_json is not valid UTF-8".to_owned())?;
        eval_cine_focus_rack_inner(raw)
    }));

    match result {
        Ok(Ok(val)) => into_c_string(&val.to_string()),
        Ok(Err(msg)) => error_json(&format!("CINE_FOCUS_RACK_INVALID: {msg}")),
        Err(_) => error_json("INTERNAL_PANIC: capstudio_cine_focus_rack_json panicked"),
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::CString;

    use super::*;
    use crate::ffi_abi::capstudio_string_free;

    #[test]
    fn cine_focus_rack_ffi_evaluates_smooth_pull_and_blocks_noncommercial() {
        let ok_req = CString::new(
            json!({
                "model_id": "video-depth-anything-small-int8",
                "license": "Apache-2.0",
                "frame_count": 8,
                "start_focus_depth": 0.2,
                "end_focus_depth": 0.8,
                "aperture_fstop": 2.0,
                "relight_intensity": 0.6
            })
            .to_string(),
        )
        .expect("cstring");
        // SAFETY: valid CString pointer freed via `capstudio_string_free`.
        let out_ptr = unsafe { capstudio_cine_focus_rack_json(ok_req.as_ptr()) };
        assert!(!out_ptr.is_null());
        let text = unsafe { CStr::from_ptr(out_ptr) }
            .to_str()
            .expect("utf8")
            .to_owned();
        unsafe { capstudio_string_free(out_ptr) };
        let parsed: Value = serde_json::from_str(&text).expect("json");
        assert_eq!(parsed["frame_count"], 8);
        assert_eq!(parsed["wgsl_validated"], true);
        assert_eq!(parsed["vram_within_mobile_cap"], true);
        assert_eq!(parsed["all_frames_zero_lsb_bypass"], false);

        let blocked_req = CString::new(
            json!({
                "model_id": "depth-anything-v2-large",
                "license": "CC-BY-NC-4.0"
            })
            .to_string(),
        )
        .expect("cstring");
        let err_ptr = unsafe { capstudio_cine_focus_rack_json(blocked_req.as_ptr()) };
        let err_text = unsafe { CStr::from_ptr(err_ptr) }
            .to_str()
            .expect("utf8")
            .to_owned();
        unsafe { capstudio_string_free(err_ptr) };
        assert!(err_text.contains("CINE_FOCUS_RACK_INVALID"));
    }
}
