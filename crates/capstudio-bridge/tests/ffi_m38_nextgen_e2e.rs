// SPDX-License-Identifier: Apache-2.0

//! Milestone 38.5 — End-to-End C-ABI FFI Tests for Symbols `#147–#150`.

use std::ffi::{CStr, CString};

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::{
    capstudio_adm_ear_bt2446_qc_json, capstudio_dotlottie_reactive_graph_json,
    capstudio_music_retarget_ambience_json, capstudio_review_loop_sync_json,
};
use serde_json::Value;

fn call_json(
    func: extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_char,
    payload: &str,
) -> Value {
    let cstr = CString::new(payload).expect("valid cstr");
    let raw = func(cstr.as_ptr());
    assert!(!raw.is_null());
    let text = unsafe { CStr::from_ptr(raw) }.to_str().expect("utf8").to_owned();
    unsafe { capstudio_string_free(raw) };
    serde_json::from_str(&text).expect("valid json")
}

#[test]
fn m38_ffi_symbols_147_to_150_succeed_and_fail_closed_on_null() {
    let r147 = call_json(capstudio_review_loop_sync_json, "{}");
    assert_eq!(r147["ok"], true);
    assert_eq!(r147["data"]["peers_converged"], true);
    assert_eq!(r147["data"]["remaining_unresolved"], 0);
    assert_eq!(r147["data"]["otio_marker_count"], 1);
    assert_eq!(r147["data"]["frameio_v4_count"], 1);

    let r148 = call_json(capstudio_dotlottie_reactive_graph_json, r#"{"bass":0.8,"onset":0.5}"#);
    assert_eq!(r148["ok"], true);
    assert_eq!(r148["data"]["manifest_version"], "2.0");
    assert_eq!(r148["data"]["oklab_roundtrip"], "#FF6B00");
    assert_eq!(r148["data"]["fsm_next_animation"], "beat_pulse");
    assert_eq!(r148["data"]["wgsl_valid"], true);

    let r149 = call_json(capstudio_music_retarget_ambience_json, r#"{"target_duration_secs":5.05}"#);
    assert_eq!(r149["ok"], true);
    assert_eq!(r149["data"]["intro_preserved"], true);
    assert_eq!(r149["data"]["outro_preserved"], true);
    assert_eq!(r149["data"]["undo_restored_original"], true);

    let r150 = call_json(capstudio_adm_ear_bt2446_qc_json, "{}");
    assert_eq!(r150["ok"], true);
    assert_eq!(r150["data"]["adm_all_passed"], true);
    assert_eq!(r150["data"]["bt2446_wgsl_valid"], true);
    assert_eq!(r150["data"]["delta_e_itp_passed"], true);

    let r150_inv = call_json(capstudio_adm_ear_bt2446_qc_json, r#"{"invert_phase":true}"#);
    assert_eq!(r150_inv["ok"], true);
    assert_eq!(r150_inv["data"]["adm_all_passed"], false);

    for func in [
        capstudio_review_loop_sync_json,
        capstudio_dotlottie_reactive_graph_json,
        capstudio_music_retarget_ambience_json,
        capstudio_adm_ear_bt2446_qc_json,
    ] {
        let null_ptr = func(std::ptr::null());
        let err_text = unsafe { CStr::from_ptr(null_ptr) }.to_str().expect("utf8").to_owned();
        unsafe { capstudio_string_free(null_ptr) };
        assert!(err_text.contains(r#""ok":false"#));
    }
}
