// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI `#177` export for Streaming `< 200 ms` Multi-Speaker Diarized
//! Speech-to-FTS5 Transcript Indexing (`capstudio_realtime_diarized_index_json`).

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_ai_offline::realtime_diarized_transcript::{
    RealtimeDiarizedIndexRequest, evaluate_realtime_diarized_index,
};
use serde_json::{Value, json};

use crate::ffi_abi::{error_json, into_c_string};

const MAX_FFI_JSON_BYTES: usize = 4 * 1024 * 1024;

fn strict_u32(args: &Value, key: &str, default: u32) -> Result<u32, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => v
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| format!("{key} must be a non-negative 32-bit integer")),
    }
}

fn strict_u8(args: &Value, key: &str, default: u8) -> Result<u8, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => v
            .as_u64()
            .and_then(|n| u8::try_from(n).ok())
            .ok_or_else(|| format!("{key} must be an integer in 0..=255")),
    }
}

fn finite_f32(args: &Value, key: &str, default: f32) -> Result<f32, String> {
    let Some(v) = args.get(key) else {
        return Ok(default);
    };
    if v.is_null() {
        return Ok(default);
    }
    let raw = v
        .as_f64()
        .ok_or_else(|| format!("{key} must be a finite number"))?;
    let f = raw as f32;
    if !f.is_finite() {
        return Err(format!("{key} must be a finite f32"));
    }
    Ok(f)
}

fn eval_diarized_index_inner(raw: &str) -> Result<Value, String> {
    let args: Value =
        serde_json::from_str(raw).map_err(|e| format!("invalid diarized index JSON: {e}"))?;
    let req = RealtimeDiarizedIndexRequest {
        model_id: args
            .get("model_id")
            .and_then(Value::as_str)
            .unwrap_or("voxtral-mini-4b-realtime-int8")
            .to_owned(),
        license: args
            .get("license")
            .and_then(Value::as_str)
            .unwrap_or("Apache-2.0")
            .to_owned(),
        estimated_ram_mib: strict_u32(&args, "estimated_ram_mib", 118)?,
        chunk_ms: strict_u32(&args, "chunk_ms", 80)?,
        chunk_count: strict_u32(&args, "chunk_count", 8)?,
        max_speakers: strict_u8(&args, "max_speakers", 2)?,
        language_tag: args
            .get("language_tag")
            .and_then(Value::as_str)
            .unwrap_or("en")
            .to_owned(),
        speech_activity_ratio: finite_f32(&args, "speech_activity_ratio", 0.75)?,
        bypass: args.get("bypass").and_then(Value::as_bool).unwrap_or(false),
    };

    let report = evaluate_realtime_diarized_index(&req).map_err(|e| e.to_string())?;
    serde_json::to_value(&report)
        .map_err(|e| format!("serialize diarized index report failed: {e}"))
}

/// `#177` Evaluates streaming `< 200 ms` multi-speaker diarized speech-to-FTS5 indexing
/// (`Voxtral Mini 4B Realtime` Apache-2.0 / `Whisper Large-v3-Turbo` MIT, `<= 128 MiB` RAM).
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_realtime_diarized_index_json(
    request_json: *const c_char,
) -> *mut c_char {
    if request_json.is_null() {
        return error_json("request_json pointer is null");
    }
    let result = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: Non-null checked above; caller guarantees NUL-terminated C string.
        let cstr = unsafe { CStr::from_ptr(request_json) };
        if cstr.to_bytes().len() > MAX_FFI_JSON_BYTES {
            return error_json("request_json exceeds 4 MiB FFI payload cap");
        }
        let Ok(raw) = cstr.to_str() else {
            return error_json("request_json is not valid UTF-8");
        };
        match eval_diarized_index_inner(raw) {
            Ok(data) => into_c_string(&json!({"ok": true, "data": data}).to_string()),
            Err(msg) => error_json(&msg),
        }
    }));

    match result {
        Ok(ptr) => ptr,
        Err(_) => error_json("panic caught in capstudio_realtime_diarized_index_json"),
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::{CStr, CString};

    use super::capstudio_realtime_diarized_index_json;
    use crate::ffi_abi::capstudio_string_free;

    fn call_json(payload: &str) -> serde_json::Value {
        let c_req = CString::new(payload).expect("valid CString");
        // SAFETY: valid NUL-terminated C string; pointer freed below.
        let ptr = unsafe { capstudio_realtime_diarized_index_json(c_req.as_ptr()) };
        assert!(!ptr.is_null());
        // SAFETY: allocated by `into_c_string` or `error_json`.
        let text = unsafe { CStr::from_ptr(ptr) }
            .to_str()
            .expect("UTF-8")
            .to_owned();
        // SAFETY: allocated by this bridge.
        unsafe { capstudio_string_free(ptr) };
        serde_json::from_str(&text).expect("valid JSON")
    }

    #[test]
    fn ffi_diarized_index_positive_bypass_and_firewall() {
        let ok = call_json(r#"{"chunk_ms":80,"chunk_count":6,"max_speakers":3,"language_tag":"hi"}"#);
        assert_eq!(ok["ok"], true);
        assert_eq!(ok["data"]["meets_sub_200ms_sla"], true);
        assert_eq!(ok["data"]["ram_within_mobile_cap"], true);
        assert_eq!(ok["data"]["is_zero_lsb_bypass"], false);

        let bypass = call_json(r#"{"bypass":true}"#);
        assert_eq!(bypass["ok"], true);
        assert_eq!(bypass["data"]["is_zero_lsb_bypass"], true);

        let blocked = call_json(r#"{"model_id":"voxtral-nc-4b","license":"Apache-2.0"}"#);
        assert_eq!(blocked["ok"], false);
    }
}
