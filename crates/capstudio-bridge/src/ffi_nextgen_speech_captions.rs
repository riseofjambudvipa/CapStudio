// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI `#169` (`capstudio_realtime_speech_captions_json`):
//! Sub-200ms streaming speech transcription & live `.srt`/`.vtt` captioning
//! (`Voxtral Mini 4B Realtime` Apache-2.0 / `Whisper Large-v3-Turbo` MIT),
//! `<= 128 MiB` mobile RAM verification, and `0-LSB` silence/bypass gating.

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_ai_offline::{
    MAX_CAPTION_STREAM_CHUNKS, RealtimeCaptionFormat, RealtimeSpeechCaptionConfig,
    evaluate_realtime_speech_captions,
};
use serde_json::{Value, json};

use crate::ffi_abi::{error_json, into_c_string};

const MAX_FFI_JSON_BYTES: usize = 4 * 1024 * 1024;

fn u32_field(input: &Value, key: &str, default: u32) -> Result<u32, String> {
    match input.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => {
            let raw = v
                .as_u64()
                .ok_or_else(|| format!("{key} must be a non-negative integer"))?;
            u32::try_from(raw).map_err(|_| format!("{key} exceeds u32::MAX"))
        }
    }
}

fn eval_speech_captions_inner(raw: &str) -> Result<Value, String> {
    if raw.len() > MAX_FFI_JSON_BYTES {
        return Err("request_json exceeds 4 MiB payload limit".to_owned());
    }
    let input: Value =
        serde_json::from_str(raw).map_err(|e| format!("invalid speech captions json: {e}"))?;
    if !input.is_object() {
        return Err("request_json must be a JSON object".to_owned());
    }

    let model_id = input
        .get("model_id")
        .and_then(Value::as_str)
        .unwrap_or("voxtral-mini-4b-realtime-int8")
        .to_owned();
    let license = input
        .get("license")
        .and_then(Value::as_str)
        .unwrap_or("Apache-2.0")
        .to_owned();
    let chunk_ms = u32_field(&input, "chunk_ms", 80)?;
    let chunk_count = u32_field(&input, "chunk_count", 6)? as usize;
    if chunk_count == 0 || chunk_count > MAX_CAPTION_STREAM_CHUNKS {
        return Err(format!(
            "chunk_count must be within 1..={MAX_CAPTION_STREAM_CHUNKS}"
        ));
    }
    let max_chars_per_line = u32_field(&input, "max_chars_per_line", 42)? as usize;
    let language_code = input
        .get("language_code")
        .and_then(Value::as_str)
        .unwrap_or("en")
        .to_owned();
    let format = match input
        .get("format")
        .and_then(Value::as_str)
        .unwrap_or("srt")
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "srt" => RealtimeCaptionFormat::Srt,
        "web_vtt" | "vtt" => RealtimeCaptionFormat::WebVtt,
        other => return Err(format!("unsupported caption format: {other}")),
    };
    let bypass = input.get("bypass").and_then(Value::as_bool).unwrap_or(false);

    let cfg = RealtimeSpeechCaptionConfig {
        model_id,
        license,
        chunk_ms,
        language_code,
        max_chars_per_line,
        format,
        bypass,
        ..Default::default()
    };

    let active_pcm = vec![0.12_f32; 1280];
    let silent_pcm = vec![0.0_f32; 1280];
    let mut chunks: Vec<&[f32]> = Vec::with_capacity(chunk_count);
    for idx in 0..chunk_count {
        if idx % 4 < 2 {
            chunks.push(&active_pcm);
        } else {
            chunks.push(&silent_pcm);
        }
    }

    let report = evaluate_realtime_speech_captions(&chunks, &cfg).map_err(|e| e.to_string())?;
    Ok(json!({
        "model_id": report.model_id,
        "spdx_license": report.spdx_license,
        "language_code": report.language_code,
        "end_to_end_latency_ms": report.end_to_end_latency_ms,
        "meets_sub200ms_target": report.meets_sub200ms_target,
        "estimated_ram_mib": report.estimated_ram_mib,
        "within_mobile_ram_cap": report.within_mobile_ram_cap,
        "bypass_zero_lsb": report.bypass_zero_lsb,
        "cue_count": report.cue_count,
        "formatted_captions": report.formatted_captions
    }))
}

/// Panic-safe C-ABI `#169`: evaluates `< 200 ms` realtime streaming speech into
/// timed `.srt` or `.vtt` live captions (`Voxtral Mini 4B Realtime` Apache-2.0 /
/// `Whisper Large-v3-Turbo` MIT) with `<= 128 MiB` RAM cap and `0-LSB` bypass.
///
/// # Safety
/// `request_json` must be null or a valid NUL-terminated UTF-8 C string.
/// Caller must free the returned pointer with [`crate::ffi_abi::capstudio_string_free`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_realtime_speech_captions_json(
    request_json: *const c_char,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        if request_json.is_null() {
            return error_json("null request_json pointer");
        }
        // SAFETY: Non-null pointer validated above; caller guarantees NUL-terminated C string.
        let bytes = unsafe { CStr::from_ptr(request_json) }.to_bytes();
        if bytes.len() > MAX_FFI_JSON_BYTES {
            return error_json("request_json exceeds 4 MiB limit");
        }
        let raw = match std::str::from_utf8(bytes) {
            Ok(s) => s,
            Err(_) => return error_json("request_json is not valid UTF-8"),
        };
        match eval_speech_captions_inner(raw) {
            Ok(data) => into_c_string(&json!({ "ok": true, "data": data }).to_string()),
            Err(err) => error_json(&err),
        }
    }));
    match result {
        Ok(ptr) => ptr,
        Err(_) => error_json("panic caught in capstudio_realtime_speech_captions_json"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ffi_abi::capstudio_string_free;
    use std::ffi::CString;

    fn call(payload: &str) -> Value {
        let cstr = CString::new(payload).expect("cstr");
        // SAFETY: `cstr` is a valid NUL-terminated C string.
        let ptr = unsafe { capstudio_realtime_speech_captions_json(cstr.as_ptr()) };
        assert!(!ptr.is_null());
        // SAFETY: `ptr` was allocated by CapStudio FFI.
        let s = unsafe { CStr::from_ptr(ptr) }.to_str().expect("utf8").to_owned();
        // SAFETY: Freeing CapStudio FFI string.
        unsafe { capstudio_string_free(ptr) };
        serde_json::from_str(&s).expect("json")
    }

    #[test]
    fn speech_captions_ffi_emits_sub200ms_cues_and_blocks_noncommercial() {
        let ok = call(r#"{"chunk_ms":80,"chunk_count":6,"language_code":"hi","format":"web_vtt"}"#);
        assert_eq!(ok["ok"], true);
        assert_eq!(ok["data"]["spdx_license"], "Apache-2.0");
        assert_eq!(ok["data"]["meets_sub200ms_target"], true);
        assert_eq!(ok["data"]["within_mobile_ram_cap"], true);
        assert!(ok["data"]["formatted_captions"].as_str().expect("vtt").starts_with("WEBVTT"));

        let blocked = call(r#"{"model_id":"mmaudio-v2","license":"Apache-2.0"}"#);
        assert_eq!(blocked["ok"], false);

        // SAFETY: Null pointer must return structured error JSON without crashing.
        let null_ptr = unsafe { capstudio_realtime_speech_captions_json(std::ptr::null()) };
        assert!(!null_ptr.is_null());
        // SAFETY: Freeing CapStudio FFI string.
        unsafe { capstudio_string_free(null_ptr) };
    }
}
