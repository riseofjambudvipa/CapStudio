// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI `#174` (`capstudio_nextgen_onnx_plan_json`):
//! Unified Next-Gen 2027 & Post-2027 ONNX Sequential LRU Mobile Pipeline
//! Orchestrator (`SigLIP 2`, `SAM 2.1 Hiera-Tiny`, `Video Depth Anything Small`,
//! `HTDemucs`, `Voxtral Mini 4B Realtime`, `gsplat`, `MuseTalk 1.5`) under
//! `<= 128 MiB` mobile RAM ceiling and exact `0-LSB` bypass.

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_ai_offline::nextgen_onnx_orchestrator::{
    NEXTGEN_ONNX_RAM_CEILING_MIB, NextGenOnnxPlanRequest, NextGenOnnxStageSpec,
    plan_nextgen_onnx_pipeline,
};
use serde_json::{Value, json};

use crate::ffi_abi::{error_json, into_c_string};

const MAX_FFI_JSON_BYTES: usize = 4 * 1024 * 1024;

fn eval_nextgen_onnx_plan_inner(raw: &str) -> Result<Value, String> {
    let input: Value =
        serde_json::from_str(raw).map_err(|e| format!("invalid nextgen onnx plan json: {e}"))?;
    if !input.is_object() {
        return Err("request_json must be a JSON object".to_owned());
    }

    let ram_ceiling_mib = match input.get("ram_ceiling_mib") {
        None | Some(Value::Null) => NEXTGEN_ONNX_RAM_CEILING_MIB,
        Some(v) => {
            let n = v
                .as_u64()
                .ok_or_else(|| "ram_ceiling_mib must be a non-negative integer".to_owned())?;
            u32::try_from(n).map_err(|_| "ram_ceiling_mib exceeds u32::MAX".to_owned())?
        }
    };
    let bypass = input.get("bypass").and_then(Value::as_bool).unwrap_or(false);

    let stages: Vec<NextGenOnnxStageSpec> = match input.get("stages") {
        None | Some(Value::Null) => NextGenOnnxPlanRequest::default().stages,
        Some(v) => serde_json::from_value(v.clone())
            .map_err(|e| format!("invalid stages array: {e}"))?,
    };

    let req = NextGenOnnxPlanRequest {
        stages,
        ram_ceiling_mib,
        bypass,
    };
    let report = plan_nextgen_onnx_pipeline(&req).map_err(|e| e.to_string())?;
    serde_json::to_value(&report).map_err(|e| format!("serialize nextgen onnx report failed: {e}"))
}

/// `#174` Plans a sequential LRU mobile ONNX execution schedule across commercial-safe
/// 2027 & Post-2027 models (`<= 128 MiB` RAM ceiling, `0-LSB` bypass, strict Zero-GPL firewall).
///
/// # Safety
/// `request_json` must be a valid NUL-terminated UTF-8 C string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_nextgen_onnx_plan_json(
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
        match eval_nextgen_onnx_plan_inner(raw) {
            Ok(data) => into_c_string(&json!({"ok": true, "data": data}).to_string()),
            Err(msg) => error_json(&msg),
        }
    }));

    match result {
        Ok(ptr) => ptr,
        Err(_) => error_json("panic caught in capstudio_nextgen_onnx_plan_json"),
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::{CStr, CString};

    use super::capstudio_nextgen_onnx_plan_json;
    use crate::ffi_abi::capstudio_string_free;

    fn call_json(payload: &str) -> serde_json::Value {
        let c_req = CString::new(payload).expect("valid CString");
        // SAFETY: valid NUL-terminated C string; pointer freed below.
        let ptr = unsafe { capstudio_nextgen_onnx_plan_json(c_req.as_ptr()) };
        assert!(!ptr.is_null());
        // SAFETY: allocated by `into_c_string`.
        let text = unsafe { CStr::from_ptr(ptr) }
            .to_str()
            .expect("UTF-8")
            .to_owned();
        // SAFETY: freed once with matching allocator.
        unsafe { capstudio_string_free(ptr) };
        serde_json::from_str(&text).expect("valid JSON")
    }

    #[test]
    fn ffi_nextgen_onnx_plan_positive_bypass_and_firewall() {
        let ok = call_json(r#"{"ram_ceiling_mib":128}"#);
        assert_eq!(ok["ok"], serde_json::json!(true));
        assert_eq!(ok["data"]["within_mobile_ram_cap"], serde_json::json!(true));
        assert_eq!(ok["data"]["total_evictions"], serde_json::json!(2));

        let bypass = call_json(r#"{"bypass":true}"#);
        assert_eq!(bypass["ok"], serde_json::json!(true));
        assert_eq!(bypass["data"]["zero_lsb_bypass"], serde_json::json!(true));
        assert_eq!(bypass["data"]["peak_ram_mib"], serde_json::json!(0));

        let blocked = call_json(
            r#"{"stages":[{"model_id":"apple/mobileclip-s2","license":"Apache-2.0"}]}"#,
        );
        assert_eq!(blocked["ok"], serde_json::json!(false));

        // SAFETY: null pointer is explicitly handled fail-closed.
        let null_ptr = unsafe { capstudio_nextgen_onnx_plan_json(std::ptr::null()) };
        assert!(!null_ptr.is_null());
        // SAFETY: freed once with matching allocator.
        unsafe { capstudio_string_free(null_ptr) };
    }
}
