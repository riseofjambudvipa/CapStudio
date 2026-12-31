// SPDX-License-Identifier: Apache-2.0

use std::ffi::{CStr, CString};

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::{
    capstudio_fdn_reverb_json, capstudio_phase_vocoder_stretch_json,
    capstudio_wasm_execute_dry_run_json,
};
use serde_json::{Value, json};

fn call_ffi(
    func: unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_char,
    payload: Value,
) -> Value {
    let c_in = CString::new(payload.to_string()).expect("valid json cstr");
    // SAFETY: valid NUL-terminated CString; returned pointer freed below.
    let ptr = unsafe { func(c_in.as_ptr()) };
    assert!(!ptr.is_null());
    // SAFETY: non-null pointer returned by capstudio FFI.
    let out_str = unsafe { CStr::from_ptr(ptr) }
        .to_str()
        .expect("utf8 ffi response")
        .to_owned();
    // SAFETY: pointer came from capstudio FFI.
    unsafe { capstudio_string_free(ptr) };
    serde_json::from_str(&out_str).expect("valid json response")
}

#[test]
fn wasm_dry_run_rejects_elevated_or_zero_sandbox_overrides() {
    let wasm_bytes = vec![0x00_u8, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
    let elevated = json!({
        "manifest": {
            "plugin_id": "com.capstudio.test",
            "version": "1.0.0",
            "entry_export": "run",
            "wasm_sha256": "0".repeat(64)
        },
        "wasm_bytes": wasm_bytes,
        "auto_fill_sha256": true,
        "fuel_budget": u64::MAX
    });
    let resp = call_ffi(capstudio_wasm_execute_dry_run_json, elevated);
    assert_eq!(resp["ok"], false);

    let zero_mem = json!({
        "manifest": {
            "plugin_id": "com.capstudio.test",
            "version": "1.0.0",
            "entry_export": "run",
            "wasm_sha256": "0".repeat(64)
        },
        "wasm_bytes": [0, 97, 115, 109, 1, 0, 0, 0],
        "auto_fill_sha256": true,
        "max_memory_bytes": 0
    });
    let resp_zero = call_ffi(capstudio_wasm_execute_dry_run_json, zero_mem);
    assert_eq!(resp_zero["ok"], false);
}

#[test]
fn phase_vocoder_and_fdn_ffi_reject_oversized_or_odd_samples_and_accept_defaults() {
    let pv_ok = call_ffi(
        capstudio_phase_vocoder_stretch_json,
        json!({ "sample_rate_hz": 48000, "stretch_ratio": 1.1 }),
    );
    assert_eq!(pv_ok["ok"], true);

    let fdn_odd = call_ffi(
        capstudio_fdn_reverb_json,
        json!({ "preset": "concert_hall", "samples": [0.1, 0.2, 0.3] }),
    );
    assert_eq!(fdn_odd["ok"], false);

    let fdn_ok = call_ffi(capstudio_fdn_reverb_json, json!({ "preset": "concert_hall" }));
    assert_eq!(fdn_ok["ok"], true);
}
