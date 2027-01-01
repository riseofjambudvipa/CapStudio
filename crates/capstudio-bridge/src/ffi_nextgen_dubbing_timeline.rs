// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI `#178` export for Batch Multilingual Dubbing & MuseTalk
//! Lip-Sync Timeline Scheduling (`capstudio_dubbing_timeline_plan_json`).

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_vfx::{
    DEFAULT_DUBBING_BATCH_LICENSE, DEFAULT_DUBBING_BATCH_MODEL_ID, DubbingBatchPlanRequest,
    DubbingBatchShotKind, DubbingSegmentSpec, MAX_DUBBING_BATCH_SEGMENTS,
    plan_dubbing_timeline_timeline,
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

fn finite_f64(args: &Value, key: &str, default: f64) -> Result<f64, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => {
            let n = v
                .as_f64()
                .ok_or_else(|| format!("{key} must be a finite number"))?;
            if !n.is_finite() {
                return Err(format!("{key} must be finite"));
            }
            Ok(n)
        }
    }
}

fn parse_shot(raw: &str) -> Result<DubbingBatchShotKind, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "close_up" | "closeup" => Ok(DubbingBatchShotKind::CloseUp),
        "medium_wide" | "mediumwide" => Ok(DubbingBatchShotKind::MediumWide),
        "voice_over" | "voiceover" => Ok(DubbingBatchShotKind::VoiceOver),
        other => Err(format!("unsupported shot_type '{other}'")),
    }
}

fn eval_dubbing_timeline_inner(raw: &str) -> Result<Value, String> {
    let args: Value =
        serde_json::from_str(raw).map_err(|e| format!("invalid dubbing batch JSON: {e}"))?;

    let target_locales: Vec<String> = match args.get("target_locales") {
        None | Some(Value::Null) => vec!["hi-IN".to_owned(), "es-ES".to_owned()],
        Some(Value::Array(arr)) => {
            let mut out = Vec::with_capacity(arr.len());
            for item in arr {
                let s = item
                    .as_str()
                    .ok_or_else(|| "target_locales entries must be strings".to_owned())?;
                out.push(s.to_owned());
            }
            out
        }
        Some(_) => return Err("target_locales must be an array".to_owned()),
    };

    let segment_count = strict_u32(&args, "segment_count", 4)?;
    if segment_count == 0 || (segment_count as usize) > MAX_DUBBING_BATCH_SEGMENTS {
        return Err(format!(
            "segment_count must be in 1..={MAX_DUBBING_BATCH_SEGMENTS}"
        ));
    }
    let avg_source_ms = finite_f64(&args, "avg_source_ms", 2_000.0)?;
    let avg_target_ms = finite_f64(&args, "avg_target_ms", 2_100.0)?;
    let blend_strength = finite_f64(&args, "blend_strength", 0.85)? as f32;
    let shot_type = parse_shot(
        args.get("shot_type")
            .and_then(Value::as_str)
            .unwrap_or("close_up"),
    )?;
    let fps = finite_f64(&args, "fps", 30.0)? as f32;
    let step_ms = avg_source_ms.round().max(10.0) as u64;

    let mut segments = Vec::with_capacity(segment_count as usize);
    for idx in 0..segment_count {
        segments.push(DubbingSegmentSpec {
            segment_id: format!("seg_{idx}"),
            start_ms: u64::from(idx).saturating_mul(step_ms),
            source_duration_ms: avg_source_ms,
            target_duration_ms: avg_target_ms,
            shot_type,
            blend_strength,
        });
    }

    let req = DubbingBatchPlanRequest {
        model_id: args
            .get("model_id")
            .and_then(Value::as_str)
            .unwrap_or(DEFAULT_DUBBING_BATCH_MODEL_ID)
            .to_owned(),
        license: args
            .get("license")
            .and_then(Value::as_str)
            .unwrap_or(DEFAULT_DUBBING_BATCH_LICENSE)
            .to_owned(),
        estimated_ram_mib: strict_u32(&args, "estimated_ram_mib", 118)?,
        target_locales,
        segments,
        fps,
        bypass: args.get("bypass").and_then(Value::as_bool).unwrap_or(false),
    };

    let report = plan_dubbing_timeline_timeline(&req).map_err(|e| e.to_string())?;
    serde_json::to_value(&report)
        .map_err(|e| format!("serialize dubbing batch plan report failed: {e}"))
}

/// `#178` Evaluates batch multilingual dubbing & MuseTalk lip-sync timeline scheduling
/// (`MuseTalk 1.5` Apache-2.0, `<= 128 MiB` mobile RAM ceiling, `0-LSB` bypass).
///
/// # Safety
/// `request_json` must be null or point to a valid NUL-terminated UTF-8 C string.
/// The returned pointer must be freed by the caller via `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_dubbing_timeline_plan_json(
    request_json: *const c_char,
) -> *mut c_char {
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        if request_json.is_null() {
            return Err("request_json must not be null".to_owned());
        }
        // SAFETY: Caller guarantees valid NUL-terminated C string when non-null.
        let raw_bytes = unsafe { CStr::from_ptr(request_json) }.to_bytes();
        if raw_bytes.len() > MAX_FFI_JSON_BYTES {
            return Err("request_json exceeds 4 MiB cap".to_owned());
        }
        let raw = std::str::from_utf8(raw_bytes)
            .map_err(|_| "request_json must be valid UTF-8".to_owned())?;
        eval_dubbing_timeline_inner(raw)
    }));

    match outcome {
        Ok(Ok(data)) => into_c_string(&json!({ "ok": true, "data": data }).to_string()),
        Ok(Err(err)) => error_json(&err),
        Err(_) => error_json("panic trapped in capstudio_dubbing_timeline_plan_json"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ffi_abi::capstudio_string_free;
    use std::ffi::CString;

    unsafe fn call_json(payload: &str) -> Value {
        let c = CString::new(payload).expect("valid cstr");
        let ptr = unsafe { capstudio_dubbing_timeline_plan_json(c.as_ptr()) };
        assert!(!ptr.is_null());
        let text = unsafe { CStr::from_ptr(ptr) }
            .to_str()
            .expect("utf8")
            .to_owned();
        unsafe { capstudio_string_free(ptr) };
        serde_json::from_str(&text).expect("valid json")
    }

    #[test]
    fn ffi_dubbing_timeline_plans_multilocale_and_blocks_wav2lip() {
        let ok = unsafe {
            call_json(
                r#"{"model_id":"musetalk-1.5-int8","license":"Apache-2.0","estimated_ram_mib":118,"target_locales":["hi-IN","es-ES"],"segment_count":3,"avg_source_ms":2000,"avg_target_ms":2050,"fps":30}"#,
            )
        };
        assert_eq!(ok["ok"], true);
        assert_eq!(ok["data"]["segment_count"], 3);
        assert_eq!(ok["data"]["total_lipsync_frames"], 360);

        let blocked =
            unsafe { call_json(r#"{"model_id":"wav2lip-gan","license":"Apache-2.0"}"#) };
        assert_eq!(blocked["ok"], false);
    }
}
