// SPDX-License-Identifier: Apache-2.0
//! Milestone 30.5 — End-to-End C-ABI Tests for Symbols `#115–#119`.

use std::ffi::{CStr, CString};

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::{
    capstudio_pro_transition_eval, capstudio_speed_ramp_eval, capstudio_sroll_foley_render,
    capstudio_voice_fx_apply, capstudio_vroll_safe_zone_layout,
};
use serde_json::Value;

fn call_json(
    func: unsafe extern "C" fn(*const std::os::raw::c_char) -> *mut std::os::raw::c_char,
    payload: &str,
) -> Value {
    let Ok(c_in) = CString::new(payload) else {
        panic!("invalid test cstring");
    };
    let ptr = unsafe { func(c_in.as_ptr()) };
    assert!(!ptr.is_null());
    let text = unsafe { CStr::from_ptr(ptr) }.to_string_lossy().into_owned();
    unsafe { capstudio_string_free(ptr) };
    match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(e) => panic!("invalid JSON response: {e}: {text}"),
    }
}

#[test]
fn all_five_m30_symbols_succeed_on_defaults_and_reject_invalid_inputs() {
    let t = call_json(capstudio_pro_transition_eval, r#"{"preset":"spin_swirl","t":0.5}"#);
    assert_eq!(t["ok"], true);
    assert_eq!(t["data"]["uniform_bytes"], 48);
    assert_eq!(t["data"]["identity_verified"], true);

    let r = call_json(capstudio_speed_ramp_eval, r#"{"preset":"boomerang","duration_ms":3000,"fps":30.0}"#);
    assert_eq!(r["ok"], true);
    assert_eq!(r["data"]["duration_preserved"], true);

    let v = call_json(capstudio_vroll_safe_zone_layout, r#"{"x":0.08,"y":0.72,"width":0.84,"height":0.16}"#);
    assert_eq!(v["ok"], true);
    assert_eq!(v["data"]["was_clamped"], true);
    assert_eq!(v["data"]["safe_zone_verified"], true);

    let fx = call_json(capstudio_voice_fx_apply, r#"{"preset":"robot_ring_mod","sample_rate_hz":48000}"#);
    assert_eq!(fx["ok"], true);
    assert!(fx["data"]["sample_count"].as_u64().unwrap_or(0) > 0);

    let foley = call_json(capstudio_sroll_foley_render, r#"{"duration_ms":1000,"sample_rate_hz":48000}"#);
    assert_eq!(foley["ok"], true);
    assert_eq!(foley["data"]["layers"], 3);

    // Fail-closed checks
    assert_eq!(call_json(capstudio_pro_transition_eval, r#"{"preset":"nope"}"#)["ok"], false);
    assert_eq!(call_json(capstudio_speed_ramp_eval, r#"{"duration_ms":0}"#)["ok"], false);
    assert_eq!(call_json(capstudio_voice_fx_apply, r#"{"sample_rate_hz":0}"#)["ok"], false);
    assert_eq!(call_json(capstudio_sroll_foley_render, r#"{"duration_ms":10}"#)["ok"], false);
}
