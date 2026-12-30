// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::ffi_m27_pro::capstudio_marker_chapter_sync_json;
use capstudio_bridge::ffi_nextgen_3d_lipsync::{
    capstudio_dubbing_lipsync_localize_json, capstudio_musetalk_lipsync_json,
};
use serde_json::Value;
use std::ffi::{CStr, CString};

unsafe fn call_json(
    func: unsafe extern "C" fn(*const std::os::raw::c_char) -> *mut std::os::raw::c_char,
    req: &str,
) -> Value {
    let c = CString::new(req).expect("valid CString");
    let ptr = unsafe { func(c.as_ptr()) };
    assert!(!ptr.is_null());
    let text = unsafe { CStr::from_ptr(ptr) }.to_str().expect("utf8").to_owned();
    unsafe { capstudio_string_free(ptr) };
    serde_json::from_str(&text).expect("valid json")
}

#[test]
fn marker_chapter_sync_rejects_i64_multiplication_overflow() {
    let bad = unsafe {
        call_json(
            capstudio_marker_chapter_sync_json,
            r#"{"fps_num":24,"fps_den":1000000,"edit_start_frames":9223372036854775807,"ripple_delta_frames":1}"#,
        )
    };
    assert_eq!(bad["ok"], false, "overflowing frames * fps_den must return ok=false");

    let good = unsafe {
        call_json(
            capstudio_marker_chapter_sync_json,
            r#"{"fps_num":24,"fps_den":1,"edit_start_frames":240,"ripple_delta_frames":48}"#,
        )
    };
    assert_eq!(good["ok"], true, "valid ripple edit should succeed");
}

#[test]
fn lipsync_ffi_handles_small_4x4_roi_and_rejects_sub_minimum_frames() {
    let ok_ls = unsafe {
        call_json(capstudio_musetalk_lipsync_json, r#"{"width":4,"height":4}"#)
    };
    assert_eq!(ok_ls["ok"], true, "4x4 frame should clamp MouthRoiBox cleanly");

    let bad_ls = unsafe {
        call_json(capstudio_musetalk_lipsync_json, r#"{"width":2,"height":2}"#)
    };
    assert_eq!(bad_ls["ok"], false, "< 4x4 frame must be rejected cleanly");

    let ok_dub = unsafe {
        call_json(capstudio_dubbing_lipsync_localize_json, r#"{"width":4,"height":4}"#)
    };
    assert_eq!(ok_dub["ok"], true, "4x4 dubbing frame should clamp MouthRoiBox cleanly");

    let bad_dub = unsafe {
        call_json(capstudio_dubbing_lipsync_localize_json, r#"{"width":1,"height":2}"#)
    };
    assert_eq!(bad_dub["ok"], false, "< 4x4 dubbing frame must be rejected cleanly");
}
