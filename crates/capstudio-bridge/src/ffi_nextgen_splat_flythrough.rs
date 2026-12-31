// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI `#168` (`capstudio_gaussian_splat_flythrough_json`):
//! Real-time 3D/4D Gaussian Splatting (`gsplat` Apache-2.0) Catmull-Rom camera
//! fly-through evaluator, frustum culling, WebGPU bitonic depth-sort planning,
//! and `100+ FPS` / `<= 128 MiB` mobile VRAM verification.

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_shaders::{
    CameraKeyframe3D, FlythroughConfig, GaussianSplat3D, MAX_FLYTHROUGH_FRAMES, MAX_SORT_SPLATS,
    evaluate_gaussian_splat_flythrough,
};
use serde_json::{Value, json};

use crate::ffi_abi::{error_json, into_c_string};

const MAX_FFI_JSON_BYTES: usize = 4 * 1024 * 1024;

fn f32_field(input: &Value, key: &str, default: f32) -> Result<f32, String> {
    match input.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => {
            let val = v
                .as_f64()
                .ok_or_else(|| format!("{key} must be a finite number"))? as f32;
            if !val.is_finite() {
                return Err(format!("{key} must be finite"));
            }
            Ok(val)
        }
    }
}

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

fn default_keyframes(duration_sec: f32, camera_z_start: f32, camera_z_end: f32) -> Vec<CameraKeyframe3D> {
    let mid_z = 0.5 * (camera_z_start + camera_z_end);
    vec![
        CameraKeyframe3D {
            time_sec: 0.0,
            position: [0.0, 0.0, camera_z_start],
            look_at: [0.0, 0.0, camera_z_start + 5.0],
            fov_deg: 50.0,
        },
        CameraKeyframe3D {
            time_sec: (duration_sec * 0.5).max(0.05),
            position: [0.5, 0.2, mid_z],
            look_at: [0.0, 0.0, mid_z + 5.0],
            fov_deg: 46.0,
        },
        CameraKeyframe3D {
            time_sec: duration_sec.max(0.1),
            position: [0.0, 0.0, camera_z_end],
            look_at: [0.0, 0.0, camera_z_end + 5.0],
            fov_deg: 50.0,
        },
    ]
}

fn eval_flythrough_inner(raw: &str) -> Result<Value, String> {
    if raw.len() > MAX_FFI_JSON_BYTES {
        return Err("request_json exceeds 4 MiB payload limit".to_owned());
    }
    let input: Value =
        serde_json::from_str(raw).map_err(|e| format!("invalid flythrough json: {e}"))?;
    if !input.is_object() {
        return Err("request_json must be a JSON object".to_owned());
    }

    let width = u32_field(&input, "width", 1920)?;
    let height = u32_field(&input, "height", 1080)?;
    let fps = f32_field(&input, "fps", 60.0)?;
    let frame_count = u32_field(&input, "frame_count", 12)?;
    if frame_count == 0 || frame_count > MAX_FLYTHROUGH_FRAMES {
        return Err(format!("frame_count must be within 1..={MAX_FLYTHROUGH_FRAMES}"));
    }
    let splat_count = u32_field(&input, "splat_count", 64)? as usize;
    if splat_count == 0 || splat_count > MAX_SORT_SPLATS {
        return Err(format!("splat_count must be within 1..={MAX_SORT_SPLATS}"));
    }
    let near_plane = f32_field(&input, "near_plane", 0.1)?;
    let far_plane = f32_field(&input, "far_plane", 500.0)?;
    let key_light_intensity = f32_field(&input, "key_light_intensity", 0.85)?;
    let rim_light_intensity = f32_field(&input, "rim_light_intensity", 0.25)?;
    let camera_z_start = f32_field(&input, "camera_z_start", 0.0)?;
    let camera_z_end = f32_field(&input, "camera_z_end", 4.0)?;
    let bypass = input.get("bypass").and_then(Value::as_bool).unwrap_or(false);
    let model_id = input
        .get("model_id")
        .and_then(Value::as_str)
        .unwrap_or("gsplat-webgpu-v1")
        .to_owned();
    let license = input
        .get("license")
        .and_then(Value::as_str)
        .unwrap_or("Apache-2.0")
        .to_owned();

    let splats: Vec<GaussianSplat3D> = (0..splat_count)
        .map(|i| GaussianSplat3D {
            position: [(i % 8) as f32 * 0.2, 0.0, 2.0 + (i as f32) * 0.35],
            velocity_4d: [0.0, 0.0, 0.15],
            scale: [0.2, 0.2, 0.2],
            rotation_quat: [0.0, 0.0, 0.0, 1.0],
            opacity: 0.9,
            color_rgb: [0.7, 0.8, 0.9],
        })
        .collect();

    let duration_sec = (frame_count as f32) / fps.max(1.0);
    let keyframes = default_keyframes(duration_sec, camera_z_start, camera_z_end);
    let cfg = FlythroughConfig {
        width,
        height,
        fps,
        frame_count,
        near_plane,
        far_plane,
        key_light_intensity,
        rim_light_intensity,
        bypass,
        model_id,
        license,
    };

    let report =
        evaluate_gaussian_splat_flythrough(&splats, &keyframes, &cfg).map_err(|e| e.to_string())?;
    let first_visible = report.frames.first().map_or(0, |f| f.visible_splats);
    let last_visible = report.frames.last().map_or(0, |f| f.visible_splats);

    Ok(json!({
        "model_id": report.model_id,
        "spdx_license": report.spdx_license,
        "width": report.width,
        "height": report.height,
        "fps": report.fps,
        "frame_count": report.frame_count,
        "total_splats": report.total_splats,
        "vram_bytes": report.vram_bytes,
        "within_mobile_vram_cap": report.within_mobile_vram_cap,
        "estimated_peak_frame_ms": report.estimated_peak_frame_ms,
        "meets_100fps_target": report.meets_100fps_target,
        "bypass_zero_lsb": report.bypass_zero_lsb,
        "first_frame_visible_splats": first_visible,
        "last_frame_visible_splats": last_visible
    }))
}

/// Panic-safe C-ABI `#168`: evaluates a 3D/4D Gaussian Splatting (`gsplat` Apache-2.0)
/// Catmull-Rom camera fly-through with frustum culling, bitonic depth-sort planning,
/// and `100+ FPS` / `<= 128 MiB` VRAM verification.
///
/// # Safety
/// `request_json` must be null or a valid NUL-terminated UTF-8 C string.
/// Caller must free the returned pointer with [`crate::ffi_abi::capstudio_string_free`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_gaussian_splat_flythrough_json(
    request_json: *const c_char,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        if request_json.is_null() {
            return error_json("null request_json pointer");
        }
        // SAFETY: Non-null pointer validated above; caller guarantees NUL-terminated C string.
        let bytes = unsafe { CStr::from_ptr(request_json) }.to_bytes();
        if bytes.len() > MAX_FFI_JSON_BYTES {
            return error_json("request_json exceeds 4 MiB limit");
        }
        let raw = match std::str::from_utf8(bytes) {
            Ok(s) => s,
            Err(_) => return error_json("request_json is not valid UTF-8"),
        };
        match eval_flythrough_inner(raw) {
            Ok(data) => into_c_string(&json!({ "ok": true, "data": data }).to_string()),
            Err(err) => error_json(&err),
        }
    }));
    match result {
        Ok(ptr) => ptr,
        Err(_) => error_json("panic caught in capstudio_gaussian_splat_flythrough_json"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ffi_abi::capstudio_string_free;
    use std::ffi::CString;

    fn call(payload: &str) -> Value {
        let cstr = CString::new(payload).expect("cstr");
        // SAFETY: `cstr` is a valid NUL-terminated C string.
        let ptr = unsafe { capstudio_gaussian_splat_flythrough_json(cstr.as_ptr()) };
        assert!(!ptr.is_null());
        // SAFETY: `ptr` was allocated by CapStudio FFI.
        let s = unsafe { CStr::from_ptr(ptr) }.to_str().expect("utf8").to_owned();
        // SAFETY: Freeing CapStudio FFI string.
        unsafe { capstudio_string_free(ptr) };
        serde_json::from_str(&s).expect("json")
    }

    #[test]
    fn flythrough_ffi_evaluates_100fps_trajectory_and_blocks_noncommercial_models() {
        let ok = call(r#"{"splat_count":64,"frame_count":10,"fps":60.0}"#);
        assert_eq!(ok["ok"], true);
        assert_eq!(ok["data"]["spdx_license"], "Apache-2.0");
        assert_eq!(ok["data"]["meets_100fps_target"], true);
        assert_eq!(ok["data"]["within_mobile_vram_cap"], true);

        let blocked = call(r#"{"model_id":"inria-3dgs","license":"Apache-2.0"}"#);
        assert_eq!(blocked["ok"], false);

        // SAFETY: Null pointer must return structured error JSON without crashing.
        let null_ptr = unsafe { capstudio_gaussian_splat_flythrough_json(std::ptr::null()) };
        assert!(!null_ptr.is_null());
        // SAFETY: Freeing CapStudio FFI string.
        unsafe { capstudio_string_free(null_ptr) };
    }
}
