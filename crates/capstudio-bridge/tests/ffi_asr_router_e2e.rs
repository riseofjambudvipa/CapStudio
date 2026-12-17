// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end C-ABI FFI tests for Milestone 16.1b (`capstudio_asr_route_json`).
//!
//! Verifies live streaming Indic ASR routing, sequential RAM caps, Devanagari /
//! Roman Hinglish / AutoCodeSwitch normalization, and fail-closed Zero-GPL firewall
//! enforcement across the FFI boundary.

use std::ffi::{CStr, CString, c_char};
use std::ptr;

use capstudio_bridge::{capstudio_asr_route_json, ffi_abi::capstudio_string_free};
use serde_json::{Value, json};

fn call_asr_route(payload: &Value) -> Value {
    let raw_in = CString::new(payload.to_string()).expect("valid JSON CString");
    let out_ptr = capstudio_asr_route_json(raw_in.as_ptr());
    take_json(out_ptr)
}

fn take_json(ptr_out: *mut c_char) -> Value {
    assert!(!ptr_out.is_null(), "FFI must return non-null JSON pointer");
    // SAFETY: Pointer allocated by `capstudio_asr_route_json` and freed immediately.
    let s = unsafe { CStr::from_ptr(ptr_out) }
        .to_str()
        .expect("valid UTF-8 JSON")
        .to_owned();
    unsafe { capstudio_string_free(ptr_out) };
    serde_json::from_str(&s).expect("valid JSON response")
}

#[test]
fn routes_indic_streaming_offline_and_mobile_ram_cap_deterministically() {
    // 1. Streaming Hindi/Hinglish -> SraVaani-1.0 (MIT, 380 MiB)
    let streaming_resp = call_asr_route(&json!({
        "language_tag": "hinglish",
        "ram_budget_mib": 512,
        "streaming_required": true,
        "script_mode": "AutoCodeSwitch",
    }));
    assert_eq!(streaming_resp["ok"], true, "resp={streaming_resp}");
    assert_eq!(streaming_resp["engine"], "sra_vaani1");
    assert_eq!(streaming_resp["model_id"], "sravaani-1.0-tdt-int8");
    assert_eq!(streaming_resp["license_spdx"], "MIT");
    assert_eq!(streaming_resp["supports_streaming"], true);
    assert_eq!(streaming_resp["supports_devanagari"], true);
    assert_eq!(streaming_resp["script_mode"], "auto_code_switch");
    assert_eq!(streaming_resp["available_models"].as_array().map(Vec::len), Some(5));

    // 2. Non-streaming Hindi -> IndicConformer-600M-Multi (MIT, 320 MiB)
    let offline_resp = call_asr_route(&json!({
        "language_tag": "hi-IN",
        "ram_budget_mib": 512,
        "streaming_required": false,
        "script_mode": "Devanagari",
    }));
    assert_eq!(offline_resp["ok"], true, "resp={offline_resp}");
    assert_eq!(offline_resp["engine"], "indic_conformer600_m_multi");
    assert_eq!(offline_resp["model_id"], "indic-conformer-600m-multi-int8");
    assert_eq!(offline_resp["script_mode"], "devanagari");

    // 3. Mobile <= 128 MiB tier -> Moonshine v2 Streaming (MIT, 64 MiB)
    let mobile_resp = call_asr_route(&json!({
        "language_tag": "hinglish",
        "ram_budget_mib": 128,
        "streaming_required": true,
        "script_mode": "RomanHinglish",
    }));
    assert_eq!(mobile_resp["ok"], true, "resp={mobile_resp}");
    assert_eq!(mobile_resp["engine"], "moonshine_v2_streaming");
    assert_eq!(mobile_resp["estimated_ram_mib"], 64);
    assert_eq!(mobile_resp["mobile_ram_cap_mib"], 128);

    // 4. Explicit preferred engine override succeeds when within budget.
    let explicit_resp = call_asr_route(&json!({
        "language_tag": "en-US",
        "ram_budget_mib": 512,
        "streaming_required": false,
        "script_mode": "Latin",
        "preferred_engine": "parakeet_tdt_v3",
    }));
    assert_eq!(explicit_resp["ok"], true, "resp={explicit_resp}");
    assert_eq!(explicit_resp["engine"], "parakeet_tdt_v3");
    assert_eq!(explicit_resp["license_spdx"], "CC-BY-4.0");
}

#[test]
fn normalizes_devanagari_roman_hinglish_and_auto_code_switch_tokens() {
    let tokens = json!([
        {"text": "नमस्ते", "start_ms": 0, "end_ms": 420, "confidence": 0.98},
        {"text": "dosto", "start_ms": 430, "end_ms": 820, "confidence": 0.96},
        {"text": "CapStudio", "start_ms": 830, "end_ms": 1300, "confidence": 0.99},
    ]);

    // AutoCodeSwitch preserves Devanagari + tags Roman Hinglish & Latin English.
    let auto_resp = call_asr_route(&json!({
        "language_tag": "hinglish",
        "ram_budget_mib": 512,
        "streaming_required": true,
        "script_mode": "AutoCodeSwitch",
        "tokens": tokens,
    }));
    assert_eq!(auto_resp["ok"], true);
    assert_eq!(auto_resp["normalized_token_count"], 3);
    assert_eq!(auto_resp["normalized_tokens"][0]["text"], "नमस्ते");
    assert_eq!(auto_resp["normalized_tokens"][0]["script"], "devanagari");
    assert_eq!(auto_resp["normalized_tokens"][1]["script"], "roman_hinglish");
    assert_eq!(auto_resp["normalized_tokens"][2]["script"], "latin_english");

    // RomanHinglish transliterates Devanagari token into Roman script.
    let roman_resp = call_asr_route(&json!({
        "language_tag": "hinglish",
        "ram_budget_mib": 512,
        "streaming_required": true,
        "script_mode": "RomanHinglish",
        "tokens": tokens,
    }));
    assert_eq!(roman_resp["ok"], true);
    assert_eq!(roman_resp["normalized_tokens"][0]["script"], "roman_hinglish");
    let translit = roman_resp["normalized_tokens"][0]["text"]
        .as_str()
        .expect("transliterated text");
    assert!(translit.is_ascii(), "expected Roman ASCII output, got `{translit}`");
    assert!(!translit.is_empty());
}

#[test]
fn rejects_null_malformed_banned_licenses_overbudget_and_invalid_tokens() {
    // 1. Null pointer and malformed JSON fail closed.
    assert_eq!(take_json(capstudio_asr_route_json(ptr::null()))["ok"], false);
    let bad = CString::new("{broken").unwrap();
    assert_eq!(take_json(capstudio_asr_route_json(bad.as_ptr()))["ok"], false);

    // 2. Zero-GPL / non-commercial license firewall rejects banned models/licenses.
    for (model_id, license_spdx) in [
        ("sensevoice-small-onnx", "MIT"),
        ("moonshine-community-tiny", "MIT"),
        ("seamlessm4t-large", "Apache-2.0"),
        ("custom-asr-model", "CC-BY-NC-4.0"),
        ("custom-asr-model", "GPL-3.0"),
    ] {
        let resp = call_asr_route(&json!({
            "language_tag": "hinglish",
            "ram_budget_mib": 512,
            "validate_model": {"model_id": model_id, "license_spdx": license_spdx},
        }));
        assert_eq!(resp["ok"], false, "expected rejection for {model_id}/{license_spdx}");
    }

    // 3. Invalid script_mode, zero RAM budget, unknown engine, over-budget engine.
    assert_eq!(call_asr_route(&json!({"script_mode": "klingon"}))["ok"], false);
    assert_eq!(call_asr_route(&json!({"ram_budget_mib": 0}))["ok"], false);
    assert_eq!(call_asr_route(&json!({"preferred_engine": "unknown_asr"}))["ok"], false);
    assert_eq!(
        call_asr_route(&json!({
            "ram_budget_mib": 128,
            "preferred_engine": "sravaani_1",
        }))["ok"],
        false
    );

    // 4. Non-monotonic / inverted token timestamps fail closed.
    let bad_tokens = call_asr_route(&json!({
        "language_tag": "hinglish",
        "ram_budget_mib": 512,
        "script_mode": "AutoCodeSwitch",
        "tokens": [
            {"text": "Namaste", "start_ms": 500, "end_ms": 400, "confidence": 0.9},
        ],
    }));
    assert_eq!(bad_tokens["ok"], false);
}
