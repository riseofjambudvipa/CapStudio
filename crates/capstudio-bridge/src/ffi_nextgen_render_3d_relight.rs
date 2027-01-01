// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI `#176` export for Real-Time 3D/4D Gaussian Splatting Virtual Studio
//! Relighting & Parabolic Fly-Through (`capstudio_render_3d_splat_relight_json`).

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_render_3d::splat_relight::{
    SplatStudioRelightRequest, evaluate_splat_studio_relight,
};
use serde_json::{Value, json};

use crate::ffi_abi::{error_json, into_c_string};

const MAX_FFI_JSON_BYTES: usize = 4 * 1024 * 1024;

fn finite_f32(args: &Value, key: &str, default: f32) -> Result<f32, String> {
    let Some(v) = args.get(key) else {
        return Ok(default);
    };
    if v.is_null() {
        return Ok(default);
    }
    let raw = v
        .as_f64()
        .ok_or_else(|| format!("{key} must be a finite number"))?;
    let f = raw as f32;
    if !f.is_finite() {
        return Err(format!("{key} must be a finite f32"));
    }
    Ok(f)
}

fn eval_render_3d_splat_relight_inner(raw: &str) -> Result<Value, String> {
    let args: Value =
        serde_json::from_str(raw).map_err(|e| format!("invalid 3DGS relight JSON: {e}"))?;
    let cutaway_plane_x = match args.get("cutaway_plane_x") {
        None | Some(Value::Null) => None,
        Some(_) => Some(finite_f32(&args, "cutaway_plane_x", 0.0)?),
    };
    let req = SplatStudioRelightRequest {
        model_id: args
            .get("model_id")
            .and_then(Value::as_str)
            .unwrap_or("gsplat-webgpu-v1")
            .to_owned(),
        license: args
            .get("license")
            .and_then(Value::as_str)
            .unwrap_or("Apache-2.0")
            .to_owned(),
        estimated_vram_mib: args
            .get("estimated_vram_mib")
            .and_then(Value::as_u64)
            .and_then(|v| u32::try_from(v).ok())
            .unwrap_or(96),
        splat_count: args
            .get("splat_count")
            .and_then(Value::as_u64)
            .and_then(|v| u32::try_from(v).ok())
            .unwrap_or(64),
        frame_count: args
            .get("frame_count")
            .and_then(Value::as_u64)
            .and_then(|v| u32::try_from(v).ok())
            .unwrap_or(12),
        fps: finite_f32(&args, "fps", 60.0)?,
        arc_height: finite_f32(&args, "arc_height", 2.5)?,
        key_light_intensity: finite_f32(&args, "key_light_intensity", 0.90)?,
        key_azimuth_deg: finite_f32(&args, "key_azimuth_deg", 45.0)?,
        key_kelvin: finite_f32(&args, "key_kelvin", 5600.0)?,
        fill_light_intensity: finite_f32(&args, "fill_light_intensity", 0.35)?,
        rim_light_intensity: finite_f32(&args, "rim_light_intensity", 0.40)?,
        cutaway_plane_x,
        bypass: args.get("bypass").and_then(Value::as_bool).unwrap_or(false),
    };

    let report = evaluate_splat_studio_relight(&req).map_err(|e| e.to_string())?;
    serde_json::to_value(&report)
        .map_err(|e| format!("serialize 3DGS relight report failed: {e}"))
}

/// `#176` Evaluates 3D/4D Gaussian Splatting virtual studio 3-point relighting and
/// parabolic `flyTo` camera trajectory (`gsplat` Apache-2.0, `<= 128 MiB` VRAM, `0-LSB` bypass).
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_render_3d_splat_relight_json(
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
        match eval_render_3d_splat_relight_inner(raw) {
            Ok(data) => into_c_string(&json!({"ok": true, "data": data}).to_string()),
            Err(msg) => error_json(&msg),
        }
    }));

    match result {
        Ok(ptr) => ptr,
        Err(_) => error_json("panic caught in capstudio_render_3d_splat_relight_json"),
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::{CStr, CString};

    use super::capstudio_render_3d_splat_relight_json;
    use crate::ffi_abi::capstudio_string_free;

    fn call_json(payload: &str) -> serde_json::Value {
        let c_req = CString::new(payload).expect("valid CString");
        // SAFETY: valid NUL-terminated C string; pointer freed below.
        let ptr = unsafe { capstudio_render_3d_splat_relight_json(c_req.as_ptr()) };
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
    fn ffi_render_3d_splat_relight_positive_bypass_and_firewall() {
        let ok = call_json(r#"{"splat_count":128,"frame_count":6,"cutaway_plane_x":0.0}"#);
        assert_eq!(ok["ok"], true);
        assert_eq!(ok["data"]["meets_100fps_budget"], true);
        assert_eq!(ok["data"]["vram_within_mobile_cap"], true);
        assert_eq!(ok["data"]["is_zero_lsb_bypass"], false);

        let bypass = call_json(r#"{"bypass":true}"#);
        assert_eq!(bypass["ok"], true);
        assert_eq!(bypass["data"]["is_zero_lsb_bypass"], true);

        let blocked = call_json(r#"{"model_id":"inria-3dgs","license":"Apache-2.0"}"#);
        assert_eq!(blocked["ok"], false);
    }
}
