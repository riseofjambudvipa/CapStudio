// SPDX-License-Identifier: Apache-2.0

//! C-ABI entry points for Flutter `SurfaceProducer` / `TextureRegistry` GPU texture lifecycle
//! operations backed by a mutex-guarded global [`SurfaceProducerRegistry`].

use std::ffi::c_char;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Mutex, OnceLock};

use serde_json::json;

use crate::error::BridgeResult;
use crate::ffi_abi::{error_json, into_c_string};
use crate::surface_lifecycle::{
    MAX_SURFACE_RGBA_BYTES, SurfaceDescriptor, SurfacePixelFormat, SurfaceProducerRegistry,
};

static GLOBAL_SURFACE_REGISTRY: OnceLock<Mutex<SurfaceProducerRegistry>> = OnceLock::new();

fn global_registry() -> &'static Mutex<SurfaceProducerRegistry> {
    GLOBAL_SURFACE_REGISTRY.get_or_init(|| Mutex::new(SurfaceProducerRegistry::new()))
}

fn run_surface_ffi<F>(panic_msg: &str, f: F) -> *mut c_char
where
    F: FnOnce(&mut SurfaceProducerRegistry) -> BridgeResult<SurfaceDescriptor>,
{
    catch_unwind(AssertUnwindSafe(|| {
        let Ok(mut registry) = global_registry().lock() else {
            return error_json("surface registry lock poisoned");
        };
        match f(&mut registry) {
            Ok(desc) => into_c_string(&json!({ "ok": true, "surface": desc }).to_string()),
            Err(err) => error_json(&err.to_string()),
        }
    }))
    .unwrap_or_else(|_| error_json(panic_msg))
}

/// Registers an external Flutter `SurfaceProducer` / `TextureRegistry` GPU texture handle.
/// `pixel_format_code`: `0` = `Rgba8UnormSrgb`, `1` = `Bgra8UnormSrgb`, `2` = `Rgba16Float`.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_surface_register(
    flutter_texture_id: i64,
    width: u32,
    height: u32,
    pixel_format_code: u32,
) -> *mut c_char {
    catch_unwind(AssertUnwindSafe(|| {
        let Some(pixel_format) = SurfacePixelFormat::from_ffi_code(pixel_format_code) else {
            return error_json(&format!("unsupported pixel_format_code {pixel_format_code}"));
        };
        run_surface_ffi("internal panic during surface registration", |reg| {
            reg.register_texture(flutter_texture_id, width, height, pixel_format)
        })
    }))
    .unwrap_or_else(|_| error_json("internal panic during surface registration"))
}

/// Resizes an active external GPU texture surface by `surface_id`.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_surface_resize(
    surface_id: u64,
    width: u32,
    height: u32,
) -> *mut c_char {
    run_surface_ffi("internal panic during surface resize", |reg| {
        reg.resize_texture(surface_id, width, height)
    })
}

/// Presents an RGBA8 frame buffer onto an active external GPU texture surface.
///
/// # Safety
/// `rgba_ptr` must be null or point to at least `rgba_len` readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_surface_present_rgba(
    surface_id: u64,
    rgba_ptr: *const u8,
    rgba_len: usize,
    timestamp_ms: u64,
) -> *mut c_char {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if rgba_ptr.is_null() {
            return error_json("null rgba_ptr pointer");
        }
        if rgba_len == 0 || rgba_len > MAX_SURFACE_RGBA_BYTES || rgba_len > isize::MAX as usize {
            return error_json(&format!(
                "invalid rgba_len {rgba_len}: must be in 1..={MAX_SURFACE_RGBA_BYTES}"
            ));
        }
        // SAFETY: Non-null pointer and bounded length validated above; caller guarantees readable bytes.
        let pixels = unsafe { std::slice::from_raw_parts(rgba_ptr, rgba_len) };
        run_surface_ffi("internal panic during surface frame presentation", |reg| {
            reg.present_frame_rgba(surface_id, pixels, timestamp_ms)
        })
    })) {
        Ok(ptr) => ptr,
        Err(_) => error_json("internal panic during surface frame presentation"),
    }
}

/// Releases an external GPU texture surface by `surface_id` and reclaims its buffer.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_surface_release(surface_id: u64) -> *mut c_char {
    run_surface_ffi("internal panic during surface release", |reg| {
        reg.release_texture(surface_id)
    })
}
