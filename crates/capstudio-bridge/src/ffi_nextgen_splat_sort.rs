// SPDX-License-Identifier: Apache-2.0

//! Panic-safe C-ABI FFI export `#167` (`capstudio_gaussian_splat_sort_json`) for
//! WebGPU compute bitonic depth-sorting of 3D/4D Gaussian splats (`gsplat` Apache-2.0).

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_shaders::{
    GAUSSIAN_SORT_WORKGROUP_SIZE, GaussianSplat3D, GaussianSplatCamera, MAX_SORT_SPLATS,
    MOBILE_3DGS_VRAM_CAP_BYTES, run_bitonic_depth_sort_cpu_oracle,
    validate_gaussian_splat_license, validate_gaussian_splat_sort_wgsl,
};
use serde_json::{Value, json};

use crate::ffi_abi::{error_json, into_c_string};
use crate::ffi_contract::MAX_FFI_PAYLOAD_BYTES;

const MAX_PREVIEW_INDICES: usize = 32;

// SAFETY: Caller must pass either null or a valid, NUL-terminated C string pointer.
unsafe fn read_input(raw: *const c_char) -> Result<Value, String> {
    if raw.is_null() {
        return Err("null request_json pointer".to_owned());
    }
    // SAFETY: `raw` is non-null and guaranteed NUL-terminated by the C-ABI caller contract.
    let bytes = unsafe { CStr::from_ptr(raw) }.to_bytes();
    if bytes.is_empty() {
        return Err("empty request_json payload".to_owned());
    }
    if bytes.len() > MAX_FFI_PAYLOAD_BYTES {
        return Err("request_json exceeds 4 MiB limit".to_owned());
    }
    let text = std::str::from_utf8(bytes).map_err(|_| "invalid UTF-8 request_json".to_owned())?;
    serde_json::from_str::<Value>(text).map_err(|e| format!("malformed JSON: {e}"))
}

// SAFETY: Caller must pass either null or a valid, NUL-terminated C string pointer.
unsafe fn run_guarded<F>(request_json: *const c_char, f: F) -> *mut c_char
where
    F: FnOnce(Value) -> Result<Value, String>,
{
    match catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: Caller upholds `request_json` C-ABI pointer validity contract.
        let input = unsafe { read_input(request_json) }?;
        let data = f(input)?;
        Ok::<Value, String>(json!({ "ok": true, "data": data }))
    })) {
        Ok(Ok(payload)) => into_c_string(&payload.to_string()),
        Ok(Err(msg)) => error_json(&msg),
        Err(_) => error_json("panic trapped across Gaussian splat bitonic sort FFI boundary"),
    }
}

fn f32_field(v: &Value, key: &str, default: f32) -> Result<f32, String> {
    match v.get(key) {
        None => Ok(default),
        Some(val) => {
            let n = val.as_f64().ok_or_else(|| format!("{key} must be a number"))? as f32;
            if !n.is_finite() {
                return Err(format!("{key} must be finite"));
            }
            Ok(n)
        }
    }
}

fn usize_field(v: &Value, key: &str, default: usize) -> Result<usize, String> {
    match v.get(key) {
        None => Ok(default),
        Some(val) => {
            let raw = val
                .as_u64()
                .ok_or_else(|| format!("{key} must be a non-negative integer"))?;
            usize::try_from(raw).map_err(|_| format!("{key} exceeds usize::MAX"))
        }
    }
}

fn build_splats(input: &Value) -> Result<Vec<GaussianSplat3D>, String> {
    if let Some(arr) = input.get("depths").and_then(Value::as_array) {
        if arr.len() > MAX_SORT_SPLATS {
            return Err(format!("depths length {} exceeds maximum {MAX_SORT_SPLATS}", arr.len()));
        }
        let mut splats = Vec::with_capacity(arr.len());
        for (idx, val) in arr.iter().enumerate() {
            let z = val
                .as_f64()
                .ok_or_else(|| format!("depths[{idx}] must be a number"))? as f32;
            if !z.is_finite() {
                return Err(format!("depths[{idx}] must be finite"));
            }
            let vz = match input.get("velocities_z") {
                None | Some(Value::Null) => 0.0_f32,
                Some(Value::Array(vs)) => match vs.get(idx) {
                    None => 0.0_f32,
                    Some(v) => v
                        .as_f64()
                        .ok_or_else(|| format!("velocities_z[{idx}] must be a number"))?
                        as f32,
                },
                Some(_) => return Err("velocities_z must be an array of numbers".to_owned()),
            };
            if !vz.is_finite() {
                return Err(format!("velocities_z[{idx}] must be finite"));
            }
            splats.push(GaussianSplat3D {
                position: [0.0, 0.0, z],
                velocity_4d: [0.0, 0.0, vz],
                scale: [0.2, 0.2, 0.2],
                rotation_quat: [0.0, 0.0, 0.0, 1.0],
                opacity: 0.9,
                color_rgb: [0.7, 0.8, 0.9],
            });
        }
        return Ok(splats);
    }

    let splat_count = usize_field(input, "splat_count", 8)?;
    if splat_count > MAX_SORT_SPLATS {
        return Err(format!("splat_count {splat_count} exceeds maximum {MAX_SORT_SPLATS}"));
    }
    let mut splats = Vec::with_capacity(splat_count);
    for i in 0..splat_count {
        let base_z = 2.0 + ((i * 7 + 3) % 19) as f32 * 0.5;
        let vz = if i % 2 == 0 { 0.75 } else { -0.5 };
        splats.push(GaussianSplat3D {
            position: [0.0, 0.0, base_z],
            velocity_4d: [0.0, 0.0, vz],
            scale: [0.2, 0.2, 0.2],
            rotation_quat: [0.0, 0.0, 0.0, 1.0],
            opacity: 0.9,
            color_rgb: [0.7, 0.8, 0.9],
        });
    }
    Ok(splats)
}

/// `#167`: Plans and executes WebGPU bitonic depth sorting (with deterministic CPU oracle)
/// for 3D/4D Gaussian Splatting (`gsplat` Apache-2.0) under the `<= 128 MiB` mobile VRAM cap.
///
/// # Safety
/// `request_json` must be either null or a valid, NUL-terminated UTF-8 C string pointer.
/// The returned pointer must be freed exactly once with `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_gaussian_splat_sort_json(
    request_json: *const c_char,
) -> *mut c_char {
    // SAFETY: Caller upholds C-ABI pointer validity contract.
    unsafe {
        run_guarded(request_json, |input| {
            let model_id = input
                .get("model_id")
                .and_then(Value::as_str)
                .unwrap_or("gsplat-webgpu-v1");
            let license = input
                .get("license")
                .and_then(Value::as_str)
                .unwrap_or("Apache-2.0");
            validate_gaussian_splat_license(model_id, license).map_err(|e| e.to_string())?;
            validate_gaussian_splat_sort_wgsl().map_err(|e| e.to_string())?;

            let time_sec = f32_field(&input, "time_sec", 0.0)?;
            let camera_z = f32_field(&input, "camera_z", 0.0)?;
            let near_plane = f32_field(&input, "near_plane", 0.1)?;
            let far_plane = f32_field(&input, "far_plane", 500.0)?;

            let camera = GaussianSplatCamera {
                position: [0.0, 0.0, camera_z],
                focal_px: 512.0,
                near_plane,
                far_plane,
            };
            let splats = build_splats(&input)?;
            let (sorted_indices, report) =
                run_bitonic_depth_sort_cpu_oracle(&splats, &camera, time_sec)
                    .map_err(|e| e.to_string())?;

            let preview: Vec<usize> =
                sorted_indices.iter().copied().take(MAX_PREVIEW_INDICES).collect();
            Ok(json!({
                "wgsl_valid": true,
                "wgsl_workgroup_size": GAUSSIAN_SORT_WORKGROUP_SIZE,
                "input_splats": report.input_splats,
                "visible_splats": report.visible_splats,
                "padded_count": report.padded_count,
                "pass_count": report.pass_count,
                "comparisons": report.comparisons,
                "vram_bytes": report.vram_bytes,
                "vram_within_mobile_cap": report.vram_bytes <= MOBILE_3DGS_VRAM_CAP_BYTES,
                "sorted_indices_preview": preview,
                "model_id": model_id,
                "license": license,
            }))
        })
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::CString;

    use super::*;
    use crate::ffi_abi::capstudio_string_free;

    fn call(payload: &str) -> Value {
        let c = CString::new(payload).expect("valid cstr");
        // SAFETY: `c` is a valid NUL-terminated C string; pointer freed once below.
        let ptr = unsafe { capstudio_gaussian_splat_sort_json(c.as_ptr()) };
        assert!(!ptr.is_null());
        // SAFETY: `ptr` was allocated by `into_c_string`.
        let text = unsafe { CStr::from_ptr(ptr) }.to_string_lossy().into_owned();
        // SAFETY: Freed exactly once.
        unsafe { capstudio_string_free(ptr) };
        serde_json::from_str(&text).expect("valid JSON response")
    }

    #[test]
    fn bitonic_sort_ffi_sorts_back_to_front_and_respects_4d_velocity() {
        let t0 = call(
            r#"{"depths":[2.0, 9.0, 4.5, 0.05],"velocities_z":[4.0, -3.0, 0.0, 0.0],"time_sec":0.0}"#,
        );
        assert_eq!(t0["ok"], true);
        assert_eq!(t0["data"]["wgsl_valid"], true);
        assert_eq!(t0["data"]["visible_splats"], 3);
        assert_eq!(t0["data"]["sorted_indices_preview"], json!([1, 2, 0]));
        assert_eq!(t0["data"]["vram_within_mobile_cap"], true);

        let t2 = call(
            r#"{"depths":[2.0, 9.0, 4.5, 0.05],"velocities_z":[4.0, -3.0, 0.0, 0.0],"time_sec":2.0}"#,
        );
        assert_eq!(t2["ok"], true);
        assert_eq!(t2["data"]["sorted_indices_preview"], json!([0, 2, 1]));
    }

    #[test]
    fn bitonic_sort_ffi_blocks_non_commercial_license_and_invalid_inputs() {
        let gpl = call(r#"{"splat_count":4,"model_id":"inria-3dgs-research","license":"Non-Commercial"}"#);
        assert_eq!(gpl["ok"], false);

        let bad_planes = call(r#"{"splat_count":4,"near_plane":10.0,"far_plane":5.0}"#);
        assert_eq!(bad_planes["ok"], false);

        let malformed = call("{not-json");
        assert_eq!(malformed["ok"], false);

        // SAFETY: Null pointer is explicitly handled by `read_input`.
        let null_ptr = unsafe { capstudio_gaussian_splat_sort_json(std::ptr::null()) };
        let null_text = unsafe { CStr::from_ptr(null_ptr) }.to_string_lossy().into_owned();
        unsafe { capstudio_string_free(null_ptr) };
        let null_val: Value = serde_json::from_str(&null_text).expect("valid JSON");
        assert_eq!(null_val["ok"], false);
    }
}
