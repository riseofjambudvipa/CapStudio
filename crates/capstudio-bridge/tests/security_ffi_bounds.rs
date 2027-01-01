// SPDX-License-Identifier: Apache-2.0
// Positive & negative regression tests for FFI non-finite float & zero sample-rate guards.

use std::ffi::{CStr, CString};

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::{capstudio_neural_stem_six_json, capstudio_prompt_mask_composite_json};

fn call_and_free(ptr: *mut std::os::raw::c_char) -> String {
    assert!(!ptr.is_null());
    // SAFETY: pointer was freshly allocated by capstudio-bridge FFI.
    let text = unsafe { CStr::from_ptr(ptr) }.to_string_lossy().into_owned();
    // SAFETY: matching free for capstudio-bridge FFI string.
    unsafe { capstudio_string_free(ptr) };
    text
}

#[test]
fn mask_composite_ffi_rejects_f32_overflow_values() {
    let bad = CString::new(r#"{"bypass":false,"bg_desaturate":1e308}"#).expect("cstr");
    // SAFETY: valid NUL-terminated C string.
    let out = call_and_free(unsafe { capstudio_prompt_mask_composite_json(bad.as_ptr()) });
    assert!(out.contains(r#""ok":false"#), "expected rejection, got {out}");
}

#[test]
fn stem_six_ffi_rejects_zero_sample_rate_and_accepts_valid_rate() {
    // Negative: sample_rate_hz == 0 must be rejected (prevents NaN/Inf division).
    let bad = CString::new(r#"{"sample_rate_hz":0,"samples":[0.1,0.2]}"#).expect("cstr");
    // SAFETY: valid NUL-terminated C string.
    let bad_out = call_and_free(unsafe { capstudio_neural_stem_six_json(bad.as_ptr()) });
    assert!(bad_out.contains(r#""ok":false"#), "expected rejection, got {bad_out}");

    // Positive: valid 48 kHz bypass request succeeds.
    let good = CString::new(r#"{"bypass":true,"sample_rate_hz":48000,"samples":[0.1,0.2]}"#).expect("cstr");
    // SAFETY: valid NUL-terminated C string.
    let good_out = call_and_free(unsafe { capstudio_neural_stem_six_json(good.as_ptr()) });
    assert!(good_out.contains(r#""ok":true"#), "expected ok, got {good_out}");
}
