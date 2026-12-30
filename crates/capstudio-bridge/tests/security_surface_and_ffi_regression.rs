// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use std::ffi::{CStr, CString};

use capstudio_bridge::desktop_zero_copy::DesktopZeroCopyAdapter;
use capstudio_bridge::desktop_zero_copy_descriptors::{DesktopZeroCopyDescriptor, IoSurfaceDescriptor};
use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::ffi_media_params::validate_safe_mp4_path;
use capstudio_bridge::ffi_storage::validate_safe_db_path;
use capstudio_bridge::ffi_subtitles::validate_safe_subtitle_path;
use capstudio_bridge::{
    SurfacePixelFormat, SurfaceProducerRegistry, capstudio_gaussian_splat_sort_json,
    capstudio_intelli_search_json,
};
use serde_json::Value;

fn call_json(
    f: unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_char,
    payload: &str,
) -> Value {
    let cstr = CString::new(payload).expect("valid cstr");
    // SAFETY: `cstr` is a valid NUL-terminated UTF-8 C string for the duration of the call.
    let raw = unsafe { f(cstr.as_ptr()) };
    assert!(!raw.is_null());
    // SAFETY: `raw` was allocated by CapStudio FFI and is freed immediately below.
    let text = unsafe { CStr::from_ptr(raw) }.to_str().expect("utf8").to_owned();
    // SAFETY: `raw` came from CapStudio FFI string allocation.
    unsafe { capstudio_string_free(raw) };
    serde_json::from_str(&text).expect("valid json")
}

#[test]
fn surface_registry_enforces_active_cap_and_reclaims_destroyed_slots() {
    let mut reg = SurfaceProducerRegistry::new();
    let mut ids = Vec::new();
    for i in 0..64 {
        let d = reg
            .register_surface(i as i64, 64, 64, SurfacePixelFormat::Rgba8UnormSrgb)
            .expect("register");
        ids.push(d.surface_id);
    }
    assert!(reg.register_surface(999, 64, 64, SurfacePixelFormat::Rgba8UnormSrgb).is_err());
    let first = ids[0];
    reg.destroy_surface(first).expect("destroy");
    assert!(reg.swap_ring(first).is_err(), "destroyed surface slot must be reclaimed");
    assert!(reg.register_surface(1000, 64, 64, SurfacePixelFormat::Rgba8UnormSrgb).is_ok());
}

#[test]
fn path_validators_reject_del_control_and_symlinks_and_accept_valid_paths() {
    assert!(validate_safe_db_path("demo\x7f.db").is_err());
    assert!(validate_safe_subtitle_path("sub\x7f.srt").is_err());
    assert!(validate_safe_mp4_path("out\x7f.mp4", false).is_err());
    assert!(validate_safe_db_path("valid_project.db").is_ok());
    assert!(validate_safe_subtitle_path("valid_caption.srt").is_ok());
    assert!(validate_safe_mp4_path("valid_export.mp4", false).is_ok());

    #[cfg(unix)]
    {
        let base = std::env::temp_dir().join(format!("capstudio_sec_symlink_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).expect("mkdir");
        let real_file = base.join("target.mp4");
        std::fs::write(&real_file, b"mp4").expect("write");
        let link = base.join("link.mp4");
        std::os::unix::fs::symlink(&real_file, &link).expect("symlink");
        assert!(validate_safe_mp4_path(link.to_str().unwrap(), false).is_err());
        assert!(validate_safe_db_path(link.to_str().unwrap()).is_err());
        assert!(validate_safe_subtitle_path(link.to_str().unwrap()).is_err());
        let _ = std::fs::remove_dir_all(&base);
    }
}

#[test]
fn splat_sort_rejects_malformed_velocities_and_intelli_search_caps_query_len() {
    let bad_vel = call_json(
        capstudio_gaussian_splat_sort_json,
        r#"{"depths":[1.0,2.0],"velocities_z":["bad",0.0]}"#,
    );
    assert_eq!(bad_vel["ok"], false);

    let ok_vel = call_json(
        capstudio_gaussian_splat_sort_json,
        r#"{"depths":[1.0,2.0],"velocities_z":[0.1,-0.2]}"#,
    );
    assert_eq!(ok_vel["ok"], true);

    let long_q = "a".repeat(1025);
    let bad_q = call_json(
        capstudio_intelli_search_json,
        &format!(r#"{{"query":"{long_q}"}}"#),
    );
    assert_eq!(bad_q["ok"], false);

    let ok_q = call_json(capstudio_intelli_search_json, r#"{"query":"golden hour"}"#);
    assert_eq!(ok_q["ok"], true);
}

#[test]
fn desktop_zero_copy_rejects_duplicate_native_handles_and_accepts_distinct() {
    let mk = |id: u32| {
        DesktopZeroCopyDescriptor::MacOsIoSurface(IoSurfaceDescriptor {
            io_surface_id: id,
            bytes_per_row: 256,
            pixel_format: 0x4247_5241,
            width: 64,
            height: 64,
        })
    };
    assert!(DesktopZeroCopyAdapter::from_descriptors([mk(7), mk(7), mk(9)], true).is_err());
    assert!(DesktopZeroCopyAdapter::from_descriptors([mk(7), mk(8), mk(9)], true).is_ok());
}
