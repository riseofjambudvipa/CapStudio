// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI `#173` (`capstudio_semantic_broll_plan_json`):
//! IntelliSearch Semantic Auto-B-Roll Cutaway Planner (`SigLIP 2` `Apache-2.0`
//! INT8 + SQLite FTS5 BM25 Hybrid RRF, beat-grid snapping, `<= 128 MiB` RAM
//! verification, and exact `0-LSB` bypass).

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_storage::semantic_broll_plan::{
    BrollCandidate, BrollCueWindow, BrollPlanConfig, DEFAULT_SIGLIP2_LICENSE,
    DEFAULT_SIGLIP2_MODEL_ID, DEFAULT_SIGLIP2_RAM_MIB, plan_semantic_broll_cutaways,
};
use serde_json::{Value, json};

use crate::ffi_abi::{error_json, into_c_string};

const MAX_FFI_JSON_BYTES: usize = 4 * 1024 * 1024;

fn u64_field(input: &Value, key: &str, default: u64) -> Result<u64, String> {
    match input.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => v
            .as_u64()
            .ok_or_else(|| format!("{key} must be a non-negative integer")),
    }
}

fn default_oracle_cues() -> Vec<BrollCueWindow> {
    vec![
        BrollCueWindow {
            cue_id: "cue_01".to_owned(),
            start_ms: 1_000,
            end_ms: 4_500,
            query_text: "golden hour mountain drone".to_owned(),
        },
        BrollCueWindow {
            cue_id: "cue_02".to_owned(),
            start_ms: 5_200,
            end_ms: 9_000,
            query_text: "espresso pour closeup".to_owned(),
        },
    ]
}

fn default_oracle_candidates() -> Vec<BrollCandidate> {
    vec![
        BrollCandidate {
            media_id: "broll_mountain_01".to_owned(),
            cue_id: "cue_01".to_owned(),
            clip_in_ms: 400,
            clip_duration_ms: 4_000,
            visual_cosine: 0.91,
            bm25_score: 7.5,
        },
        BrollCandidate {
            media_id: "broll_espresso_02".to_owned(),
            cue_id: "cue_02".to_owned(),
            clip_in_ms: 200,
            clip_duration_ms: 3_600,
            visual_cosine: 0.87,
            bm25_score: 8.1,
        },
    ]
}

fn eval_semantic_broll_plan_inner(raw: &str) -> Result<Value, String> {
    let input: Value =
        serde_json::from_str(raw).map_err(|e| format!("invalid semantic b-roll json: {e}"))?;
    if !input.is_object() {
        return Err("request_json must be a JSON object".to_owned());
    }

    let model_id = input
        .get("model_id")
        .and_then(Value::as_str)
        .unwrap_or(DEFAULT_SIGLIP2_MODEL_ID)
        .to_owned();
    let spdx_license = input
        .get("license")
        .and_then(Value::as_str)
        .unwrap_or(DEFAULT_SIGLIP2_LICENSE)
        .to_owned();
    let estimated_ram_mib =
        u32::try_from(u64_field(&input, "estimated_ram_mib", u64::from(DEFAULT_SIGLIP2_RAM_MIB))?)
            .map_err(|_| "estimated_ram_mib exceeds u32::MAX".to_owned())?;
    let min_cutaway_ms = u64_field(&input, "min_cutaway_ms", 1_200)?;
    let max_cutaway_ms = u64_field(&input, "max_cutaway_ms", 4_500)?;
    let min_gap_ms = u64_field(&input, "min_gap_ms", 500)?;
    let snap_tolerance_ms = u64_field(&input, "snap_tolerance_ms", 180)?;
    let max_cutaways = usize::try_from(u64_field(&input, "max_cutaways", 16)?)
        .map_err(|_| "max_cutaways exceeds usize::MAX".to_owned())?;
    let allow_repeat_media = input
        .get("allow_repeat_media")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let bypass = input.get("bypass").and_then(Value::as_bool).unwrap_or(false);

    let cues: Vec<BrollCueWindow> = match input.get("cues") {
        None | Some(Value::Null) => default_oracle_cues(),
        Some(v) => serde_json::from_value(v.clone())
            .map_err(|e| format!("invalid cues array: {e}"))?,
    };
    let candidates: Vec<BrollCandidate> = match input.get("candidates") {
        None | Some(Value::Null) => default_oracle_candidates(),
        Some(v) => serde_json::from_value(v.clone())
            .map_err(|e| format!("invalid candidates array: {e}"))?,
    };
    let beats_ms: Vec<u64> = match input.get("beats_ms") {
        None | Some(Value::Null) => vec![1_080, 5_120, 8_000],
        Some(v) => serde_json::from_value(v.clone())
            .map_err(|e| format!("invalid beats_ms array: {e}"))?,
    };

    let cfg = BrollPlanConfig {
        model_id,
        spdx_license,
        estimated_ram_mib,
        min_cutaway_ms,
        max_cutaway_ms,
        min_gap_ms,
        snap_tolerance_ms,
        max_cutaways,
        allow_repeat_media,
        bypass,
        ..BrollPlanConfig::default()
    };

    let report = plan_semantic_broll_cutaways(&cues, &candidates, &beats_ms, &cfg)
        .map_err(|e| e.to_string())?;
    serde_json::to_value(report).map_err(|e| format!("serialize b-roll report failed: {e}"))
}

/// Panic-safe C-ABI `#173` evaluating IntelliSearch Semantic Auto-B-Roll
/// cutaway planning (`SigLIP 2` `Apache-2.0` INT8 + FTS5 BM25 Hybrid RRF).
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string (or null).
/// The returned pointer must be freed via `capstudio_string_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_semantic_broll_plan_json(
    request_json: *const c_char,
) -> *mut c_char {
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        if request_json.is_null() {
            return error_json("request_json pointer is null");
        }
        // SAFETY: caller guarantees NUL-terminated C string.
        let cstr = unsafe { CStr::from_ptr(request_json) };
        let bytes = cstr.to_bytes();
        if bytes.len() > MAX_FFI_JSON_BYTES {
            return error_json("request_json exceeds 4 MiB payload limit");
        }
        let raw = match std::str::from_utf8(bytes) {
            Ok(s) => s,
            Err(_) => return error_json("request_json must be valid UTF-8"),
        };
        match eval_semantic_broll_plan_inner(raw) {
            Ok(data) => into_c_string(&json!({ "ok": true, "data": data }).to_string()),
            Err(msg) => error_json(&msg),
        }
    }));

    match outcome {
        Ok(ptr) => ptr,
        Err(_) => error_json("panic caught in capstudio_semantic_broll_plan_json"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ffi_abi::capstudio_string_free;
    use std::ffi::CString;

    fn call_ffi(payload: &str) -> Value {
        let c_req = CString::new(payload).expect("valid cstr");
        // SAFETY: valid CString pointer; freed via capstudio_string_free.
        let ptr = unsafe { capstudio_semantic_broll_plan_json(c_req.as_ptr()) };
        assert!(!ptr.is_null());
        let out_str = unsafe { CStr::from_ptr(ptr) }
            .to_str()
            .expect("utf8")
            .to_owned();
        unsafe { capstudio_string_free(ptr) };
        serde_json::from_str(&out_str).expect("valid json")
    }

    #[test]
    fn ffi_semantic_broll_plan_and_firewall_behave_cleanly() {
        let ok = call_ffi(r#"{"snap_tolerance_ms":180,"min_gap_ms":500}"#);
        assert_eq!(ok["ok"], true);
        assert_eq!(ok["data"]["cutaways"].as_array().map(Vec::len), Some(2));
        assert_eq!(ok["data"]["beat_snapped_count"], 2);
        assert_eq!(ok["data"]["bypassed_zero_lsb"], false);

        let bypassed = call_ffi(r#"{"bypass":true}"#);
        assert_eq!(bypassed["ok"], true);
        assert_eq!(bypassed["data"]["bypassed_zero_lsb"], true);
        assert_eq!(bypassed["data"]["cutaways"].as_array().map(Vec::len), Some(0));

        let blocked = call_ffi(r#"{"model_id":"apple/MobileCLIP-S2","license":"Apache-2.0"}"#);
        assert_eq!(blocked["ok"], false);

        // SAFETY: null pointer must fail closed cleanly.
        let null_ptr = unsafe { capstudio_semantic_broll_plan_json(std::ptr::null()) };
        assert!(!null_ptr.is_null());
        let null_out = unsafe { CStr::from_ptr(null_ptr) }.to_str().expect("utf8").to_owned();
        unsafe { capstudio_string_free(null_ptr) };
        let parsed: Value = serde_json::from_str(&null_out).expect("json");
        assert_eq!(parsed["ok"], false);
    }
}
