// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use std::ffi::{CStr, CString};

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::{capstudio_c2pa_sign_verify_json, capstudio_dynamic_eq_isolate_json};

#[test]
fn ffi_rejects_non_ascii_seed_and_zero_sample_rate_without_panic() {
    let mut bad_seed = String::from("a\u{00e9}");
    bad_seed.push_str(&"a".repeat(61));
    assert_eq!(bad_seed.len(), 64);
    let c2pa_req = format!(
        r#"{{"use_sample_mp4":true,"title":"t","signer_seed_hex":"{bad_seed}","require_prod_key":false}}"#
    );
    let c_req = CString::new(c2pa_req).expect("valid cstr");
    // SAFETY: c_req is a valid NUL-terminated C string.
    let raw = unsafe { capstudio_c2pa_sign_verify_json(c_req.as_ptr()) };
    assert!(!raw.is_null());
    // SAFETY: raw was allocated by capstudio-bridge.
    let text = unsafe { CStr::from_ptr(raw) }.to_string_lossy().into_owned();
    // SAFETY: freeing pointer returned by capstudio-bridge.
    unsafe { capstudio_string_free(raw) };
    assert!(text.contains(r#""ok":false"#), "expected error JSON: {text}");
    assert!(!text.contains("panic"), "must return clean validation error, not panic: {text}");

    let eq_req = CString::new(r#"{"sample_rate_hz":0}"#).expect("valid cstr");
    // SAFETY: eq_req is a valid NUL-terminated C string.
    let eq_raw = unsafe { capstudio_dynamic_eq_isolate_json(eq_req.as_ptr()) };
    assert!(!eq_raw.is_null());
    // SAFETY: eq_raw was allocated by capstudio-bridge.
    let eq_text = unsafe { CStr::from_ptr(eq_raw) }.to_string_lossy().into_owned();
    // SAFETY: freeing pointer returned by capstudio-bridge.
    unsafe { capstudio_string_free(eq_raw) };
    assert!(eq_text.contains(r#""ok":false"#), "sample_rate_hz=0 must fail closed: {eq_text}");
}

#[test]
fn ffi_accepts_valid_ascii_seed_and_sample_rate() {
    let valid_seed = "ab".repeat(32);
    let c2pa_req = format!(
        r#"{{"use_sample_mp4":true,"title":"t","signer_seed_hex":"{valid_seed}","require_prod_key":false}}"#
    );
    let c_req = CString::new(c2pa_req).expect("valid cstr");
    // SAFETY: c_req is a valid NUL-terminated C string.
    let raw = unsafe { capstudio_c2pa_sign_verify_json(c_req.as_ptr()) };
    assert!(!raw.is_null());
    // SAFETY: raw was allocated by capstudio-bridge.
    let text = unsafe { CStr::from_ptr(raw) }.to_string_lossy().into_owned();
    // SAFETY: freeing pointer returned by capstudio-bridge.
    unsafe { capstudio_string_free(raw) };
    assert!(text.contains(r#""ok":true"#), "expected valid C2PA sign/verify response: {text}");
}
