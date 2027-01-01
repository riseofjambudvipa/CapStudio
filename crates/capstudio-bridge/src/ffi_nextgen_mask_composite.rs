// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI `#175` export for Prompt-to-Mask Behind-Subject Text &
//! Selective Subject/Background Grade Compositor (`capstudio_prompt_mask_composite_json`).

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_vfx::prompt_mask_composite::{
    PromptMaskCompositeRequest, composite_behind_subject_rgba8,
};
use serde_json::{Value, json};

use crate::ffi_abi::{error_json, into_c_string};

const MAX_FFI_JSON_BYTES: usize = 4 * 1024 * 1024;


fn finite_f32(args: &Value, key: &str, default: f32) -> Result<f32, String> {
    let Some(v) = args.get(key) else { return Ok(default); };
    if v.is_null() { return Ok(default); }
    let raw = v.as_f64().ok_or_else(|| format!("{key} must be a finite number"))?;
    let f = raw as f32;
    if !f.is_finite() { return Err(format!("{key} must be a finite f32")); }
    Ok(f)
}

fn eval_mask_composite_inner(raw: &str) -> Result<Value, String> {
    let args: Value =
        serde_json::from_str(raw).map_err(|e| format!("invalid mask composite JSON: {e}"))?;
    let width = args
        .get("width")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(16);
    let height = args
        .get("height")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(16);
    let req = PromptMaskCompositeRequest {
        model_id: args
            .get("model_id")
            .and_then(Value::as_str)
            .unwrap_or("sam2.1-hiera-tiny-int8")
            .to_owned(),
        license: args
            .get("license")
            .and_then(Value::as_str)
            .unwrap_or("Apache-2.0")
            .to_owned(),
        estimated_ram_mib: args
            .get("estimated_ram_mib")
            .and_then(Value::as_u64)
            .and_then(|v| u32::try_from(v).ok())
            .unwrap_or(96),
        width,
        height,
        bg_desaturate: finite_f32(&args, "bg_desaturate", 0.35)?,
        bg_gain: finite_f32(&args, "bg_gain", 0.85)?,
        subject_gain: finite_f32(&args, "subject_gain", 1.05)?,
        caption_opacity: finite_f32(&args, "caption_opacity", 0.90)?,
        feather_radius: args
            .get("feather_radius")
            .and_then(Value::as_u64)
            .and_then(|v| u8::try_from(v).ok())
            .unwrap_or(1),
        bypass: args.get("bypass").and_then(Value::as_bool).unwrap_or(false),
    };

    let pixels = (width as usize)
        .checked_mul(height as usize)
        .ok_or_else(|| "frame dimensions overflow".to_owned())?;
    let rgba_len = pixels
        .checked_mul(4)
        .ok_or_else(|| "RGBA length overflow".to_owned())?;
    if pixels == 0 || pixels > 65_536 {
        return Err("FFI preview probe width*height must be in 1..=65536".to_owned());
    }
    let mut frame = vec![0u8; rgba_len];
    let mut matte = vec![0u8; pixels];
    let mut caption = vec![0u8; rgba_len];
    for i in 0..pixels {
        let x = i % (width as usize);
        frame[i * 4] = 180;
        frame[i * 4 + 1] = 80;
        frame[i * 4 + 2] = 60;
        frame[i * 4 + 3] = 255;
        matte[i] = if x < (width as usize) / 2 { 255 } else { 0 };
        caption[i * 4] = 245;
        caption[i * 4 + 1] = 245;
        caption[i * 4 + 2] = 250;
        caption[i * 4 + 3] = 255;
    }

    let report = composite_behind_subject_rgba8(&req, &frame, &matte, &caption)
        .map_err(|e| e.to_string())?;
    serde_json::to_value(&report).map_err(|e| format!("serialize mask composite report failed: {e}"))
}

/// `#175` Evaluates Prompt-to-Mask Behind-Subject Text & Selective Grade compositing
/// (`SAM 2.1 Hiera-Tiny` Apache-2.0, `<= 128 MiB` RAM cap, exact `0-LSB` bypass).
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_prompt_mask_composite_json(
    request_json: *const c_char,
) -> *mut c_char {
    if request_json.is_null() {
        return error_json("request_json pointer is null");
    }
    let result = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: Non-null checked above; caller guarantees NUL-terminated C string.
        let cstr = unsafe { CStr::from_ptr(request_json) };
        if cstr.to_bytes().len() > MAX_FFI_JSON_BYTES {
            return error_json("request_json exceeds 4 MiB FFI payload cap");
        }
        let Ok(raw) = cstr.to_str() else {
            return error_json("request_json is not valid UTF-8");
        };
        match eval_mask_composite_inner(raw) {
            Ok(data) => into_c_string(&json!({"ok": true, "data": data}).to_string()),
            Err(msg) => error_json(&msg),
        }
    }));

    match result {
        Ok(ptr) => ptr,
        Err(_) => error_json("panic caught in capstudio_prompt_mask_composite_json"),
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::{CStr, CString};

    use super::capstudio_prompt_mask_composite_json;
    use crate::ffi_abi::capstudio_string_free;

    fn call_json(payload: &str) -> serde_json::Value {
        let c_req = CString::new(payload).expect("valid CString");
        // SAFETY: valid NUL-terminated C string; pointer freed below.
        let ptr = unsafe { capstudio_prompt_mask_composite_json(c_req.as_ptr()) };
        assert!(!ptr.is_null());
        // SAFETY: allocated by `into_c_string` or `error_json`.
        let text = unsafe { CStr::from_ptr(ptr) }
            .to_str()
            .expect("UTF-8")
            .to_owned();
        // SAFETY: allocated by this bridge.
        unsafe { capstudio_string_free(ptr) };
        serde_json::from_str(&text).expect("valid JSON")
    }

    #[test]
    fn ffi_mask_composite_positive_bypass_and_firewall() {
        let ok = call_json(r#"{"width":8,"height":8,"bg_desaturate":0.5,"caption_opacity":0.9}"#);
        assert_eq!(ok["ok"], true);
        assert_eq!(ok["data"]["is_zero_lsb_bypass"], false);
        assert_eq!(ok["data"]["ram_within_mobile_cap"], true);

        let bypass = call_json(r#"{"width":8,"height":8,"bypass":true}"#);
        assert_eq!(bypass["ok"], true);
        assert_eq!(bypass["data"]["is_zero_lsb_bypass"], true);

        let blocked = call_json(r#"{"model_id":"edgesam-int8","license":"Apache-2.0"}"#);
        assert_eq!(blocked["ok"], false);
    }
}
