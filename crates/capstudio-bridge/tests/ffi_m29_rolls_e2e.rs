// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end C-ABI tests for Milestone 29.2 (`capstudio_multi_roll_plan_json`, `#112`).

use std::ffi::{CStr, CString};

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::capstudio_multi_roll_plan_json;
use serde_json::Value;

fn call_ffi(payload: &str) -> Value {
    let c_in = CString::new(payload).expect("valid cstr");
    // SAFETY: valid NUL-terminated input string; returned string freed immediately below.
    let ptr = unsafe { capstudio_multi_roll_plan_json(c_in.as_ptr()) };
    assert!(!ptr.is_null());
    let text = unsafe { CStr::from_ptr(ptr) }
        .to_str()
        .expect("utf8")
        .to_owned();
    unsafe { capstudio_string_free(ptr) };
    serde_json::from_str(&text).expect("valid json")
}

#[test]
fn multi_roll_ffi_plans_all_five_rolls_for_viral_short_default() {
    let out = call_ffi(r#"{"title":"Creator Growth Hook","preset":"viral_short"}"#);
    assert_eq!(out["ok"], true);
    assert_eq!(out["schema_version"], 1);
    assert_eq!(out["plan"]["aspect_ratio"], "9:16");
    let placements = out["plan"]["placements"].as_array().expect("placements array");
    assert!(placements.len() >= 6);
    assert!(out["plan"]["stats"]["retention_score_0_100"].as_u64().unwrap_or(0) >= 80);
}

#[test]
fn multi_roll_ffi_rejects_invalid_preset_fail_closed() {
    let out = call_ffi(r#"{"preset":"unknown_mode"}"#);
    assert_eq!(out["ok"], false);
    assert!(out["error"]
        .as_str()
        .unwrap_or_default()
        .contains("unsupported multi-roll preset"));
}
