// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI FFI surface for SQLite WAL `app_settings` persistence
//! backed by `capstudio-storage` Schema v2.
//!
//! Every exported function returns a newly allocated UTF-8 JSON C string using
//! `{"ok": true, "data": ...}` on success or `{"ok": false, "error": "..."}` on
//! failure. Callers must release returned pointers via
//! [`crate::ffi_abi::capstudio_string_free`].

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::{SystemTime, UNIX_EPOCH};

use capstudio_storage::ProjectStore;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::ffi_abi::{error_json, into_c_string};
use crate::ffi_storage::validate_safe_db_path;

#[derive(Debug, Deserialize)]
struct SetSettingRequest {
    db_path: String,
    key: String,
    value_json: String,
    #[serde(default)]
    updated_at_ms: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct GetSettingRequest {
    db_path: String,
    #[serde(default)]
    key: Option<String>,
}

fn ok_json(data: Value) -> *mut c_char {
    into_c_string(&json!({ "ok": true, "data": data }).to_string())
}

// SAFETY: FFI pointer invariants (non-null, alignment, lifetime) are validated before dereference.
unsafe fn parse_c_json<T: for<'de> Deserialize<'de>>(
    ptr: *const c_char,
    field: &str,
) -> Result<T, String> {
    if ptr.is_null() {
        return Err(format!("null {field} pointer"));
    }
    // SAFETY: Caller guarantees `ptr` is a valid NUL-terminated C string when non-null.
    let bytes = unsafe { CStr::from_ptr(ptr) }.to_bytes();
    if bytes.len() > 4 * 1024 * 1024 {
        return Err(format!("{field} exceeds 4 MiB payload limit"));
    }
    let raw = std::str::from_utf8(bytes).map_err(|_| format!("{field} is not valid UTF-8"))?;
    if raw.trim().is_empty() {
        return Err(format!("{field} must not be empty"));
    }
    serde_json::from_str::<T>(raw).map_err(|e| format!("invalid {field} json: {e}"))
}

fn current_epoch_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Atomically upserts a validated JSON setting into `app_settings` inside the
/// SQLite WAL database at `db_path`.
///
/// Request JSON: `{"db_path": "...", "key": "...", "value_json": "...", "updated_at_ms": 12345}`.
/// `updated_at_ms` is optional and defaults to current UTC epoch milliseconds.
///
/// Returns `{"ok": true, "data": {"key": ..., "value_json": ..., "updated_at_ms": ..., "journal_mode": "wal", "schema_version": 2}}`
/// or `{"ok": false, "error": "..."}`.
/// Caller must release the returned pointer via [`crate::ffi_abi::capstudio_string_free`].
///
/// # Safety
/// `req_json` must be null or a valid NUL-terminated UTF-8 JSON C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_storage_set_setting_json(
    req_json: *const c_char,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: FFI pointer invariants (non-null, alignment, lifetime) are validated before dereference.
        let req: SetSettingRequest = match unsafe { parse_c_json(req_json, "req_json") } {
            Ok(r) => r,
            Err(e) => return error_json(&e),
        };
        let validated_path = match validate_safe_db_path(&req.db_path) {
            Ok(p) => p,
            Err(e) => return error_json(&e),
        };
        let updated_at_ms = req.updated_at_ms.unwrap_or_else(current_epoch_ms);
        let store = match ProjectStore::open(&validated_path) {
            Ok(s) => s,
            Err(e) => return error_json(&format!("failed to open project store: {e}")),
        };
        if let Err(e) = store.set_setting(&req.key, &req.value_json, updated_at_ms) {
            return error_json(&format!("failed to set setting: {e}"));
        }
        let journal_mode = store.journal_mode().unwrap_or_else(|_| "unknown".to_string());
        let schema_version = store.schema_version().unwrap_or(0);
        ok_json(json!({
            "key": req.key,
            "value_json": req.value_json,
            "updated_at_ms": updated_at_ms,
            "journal_mode": journal_mode,
            "schema_version": schema_version,
        }))
    }));
    result.unwrap_or_else(|_| error_json("internal panic in capstudio_storage_set_setting_json"))
}

/// Reads either a single setting (`key` provided) or all persisted settings as a
/// map (`key` omitted) from `app_settings` in the SQLite WAL database at `db_path`.
///
/// Request JSON: `{"db_path": "...", "key": "..."}` or `{"db_path": "..."}`.
///
/// When `key` is provided:
/// `{"ok": true, "data": {"key": ..., "found": true|false, "value_json": "..."|null}}`
/// When `key` is omitted:
/// `{"ok": true, "data": {"count": N, "settings": { "<key>": "<value_json>", ... }, "entries": [{"key": ..., "value_json": ..., "updated_at_ms": ...}]}}`
///
/// Caller must release the returned pointer via [`crate::ffi_abi::capstudio_string_free`].
///
/// # Safety
/// `req_json` must be null or a valid NUL-terminated UTF-8 JSON C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_storage_get_setting_json(
    req_json: *const c_char,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: FFI pointer invariants (non-null, alignment, lifetime) are validated before dereference.
        let req: GetSettingRequest = match unsafe { parse_c_json(req_json, "req_json") } {
            Ok(r) => r,
            Err(e) => return error_json(&e),
        };
        let validated_path = match validate_safe_db_path(&req.db_path) {
            Ok(p) => p,
            Err(e) => return error_json(&e),
        };
        let store = match ProjectStore::open(&validated_path) {
            Ok(s) => s,
            Err(e) => return error_json(&format!("failed to open project store: {e}")),
        };

        match req.key {
            Some(key) => {
                let value = match store.get_setting(&key) {
                    Ok(v) => v,
                    Err(e) => return error_json(&format!("failed to get setting: {e}")),
                };
                ok_json(json!({
                    "key": key,
                    "found": value.is_some(),
                    "value_json": value,
                }))
            }
            None => {
                let entries = match store.list_settings() {
                    Ok(list) => list,
                    Err(e) => return error_json(&format!("failed to list settings: {e}")),
                };
                let mut settings_map = Map::with_capacity(entries.len());
                let mut entry_list = Vec::with_capacity(entries.len());
                for (key, value_json, updated_at_ms) in entries {
                    settings_map.insert(key.clone(), Value::String(value_json.clone()));
                    entry_list.push(json!({
                        "key": key,
                        "value_json": value_json,
                        "updated_at_ms": updated_at_ms,
                    }));
                }
                ok_json(json!({
                    "count": entry_list.len(),
                    "settings": Value::Object(settings_map),
                    "entries": entry_list,
                }))
            }
        }
    }));
    result.unwrap_or_else(|_| error_json("internal panic in capstudio_storage_get_setting_json"))
}

#[cfg(test)]
mod tests {
    use std::ffi::CString;
    use std::path::PathBuf;
    use std::ptr;
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::*;
    use crate::ffi_abi::capstudio_string_free;

    static SETTINGS_DIR_SEQ: AtomicU64 = AtomicU64::new(1);

    struct TempSettingsDir(PathBuf);

    impl TempSettingsDir {
        fn new(label: &str) -> Self {
            let seq = SETTINGS_DIR_SEQ.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "capstudio_ffi_settings_{label}_{}_{}",
                std::process::id(),
                seq
            ));
            std::fs::create_dir_all(&dir).expect("create temp dir");
            Self(dir)
        }
    }

    impl Drop for TempSettingsDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn take_json(ptr: *mut c_char) -> Value {
        assert!(!ptr.is_null(), "FFI returned null JSON pointer");
        let text = unsafe { CStr::from_ptr(ptr) }
            .to_str()
            .expect("valid utf-8 json")
            .to_owned();
        unsafe { capstudio_string_free(ptr) };
        serde_json::from_str(&text).expect("parse FFI JSON")
    }

    #[test]
    fn set_get_and_list_settings_roundtrip_over_c_abi() {
        let dir = TempSettingsDir::new("roundtrip");
        let db_path = dir.0.join("nested").join("settings.db");
        let db_str = db_path.to_string_lossy().into_owned();

        let req_1 = CString::new(
            json!({
                "db_path": db_str,
                "key": "ui.theme",
                "value_json": "\"dark\"",
                "updated_at_ms": 1_765_900_000_000_i64
            })
            .to_string(),
        )
        .unwrap();
        let set_1 = take_json(unsafe { capstudio_storage_set_setting_json(req_1.as_ptr()) });
        assert_eq!(set_1["ok"], true, "set_1 failed: {set_1}");
        assert_eq!(set_1["data"]["journal_mode"], "wal");
        assert_eq!(set_1["data"]["schema_version"], 3);

        // Omit updated_at_ms to verify automatic epoch ms fallback.
        let req_2 = CString::new(
            json!({
                "db_path": db_str,
                "key": "export.default_fps",
                "value_json": "60"
            })
            .to_string(),
        )
        .unwrap();
        let set_2 = take_json(unsafe { capstudio_storage_set_setting_json(req_2.as_ptr()) });
        assert_eq!(set_2["ok"], true, "set_2 failed: {set_2}");
        assert!(set_2["data"]["updated_at_ms"].as_i64().unwrap() > 0);

        let get_one_req =
            CString::new(json!({ "db_path": db_str, "key": "ui.theme" }).to_string()).unwrap();
        let got_one =
            take_json(unsafe { capstudio_storage_get_setting_json(get_one_req.as_ptr()) });
        assert_eq!(got_one["ok"], true);
        assert_eq!(got_one["data"]["found"], true);
        assert_eq!(got_one["data"]["value_json"], "\"dark\"");

        let get_missing_req =
            CString::new(json!({ "db_path": db_str, "key": "missing.key" }).to_string()).unwrap();
        let got_missing =
            take_json(unsafe { capstudio_storage_get_setting_json(get_missing_req.as_ptr()) });
        assert_eq!(got_missing["ok"], true);
        assert_eq!(got_missing["data"]["found"], false);
        assert!(got_missing["data"]["value_json"].is_null());

        // Omitting `key` returns the complete settings map.
        let get_all_req = CString::new(json!({ "db_path": db_str }).to_string()).unwrap();
        let got_all =
            take_json(unsafe { capstudio_storage_get_setting_json(get_all_req.as_ptr()) });
        assert_eq!(got_all["ok"], true);
        assert_eq!(got_all["data"]["count"], 2);
        assert_eq!(got_all["data"]["settings"]["ui.theme"], "\"dark\"");
        assert_eq!(got_all["data"]["settings"]["export.default_fps"], "60");
    }

    #[test]
    fn rejects_null_traversal_uri_and_invalid_setting_payloads() {
        let dir = TempSettingsDir::new("negatives");
        let db_str = dir.0.join("safe.db").to_string_lossy().into_owned();

        for resp in [
            take_json(unsafe { capstudio_storage_set_setting_json(ptr::null()) }),
            take_json(unsafe { capstudio_storage_get_setting_json(ptr::null()) }),
        ] {
            assert_eq!(resp["ok"], false);
            assert!(resp["error"].as_str().unwrap_or("").contains("null"));
        }

        for bad_path in [
            "../escape.db",
            "nested/../../escape.db",
            "nested\\..\\escape.db",
            ":memory:",
            "file:memdb1?mode=memory",
        ] {
            let set_req = CString::new(
                json!({ "db_path": bad_path, "key": "k", "value_json": "true" }).to_string(),
            )
            .unwrap();
            let set_resp =
                take_json(unsafe { capstudio_storage_set_setting_json(set_req.as_ptr()) });
            assert_eq!(set_resp["ok"], false, "expected rejection for {bad_path}");

            let get_req = CString::new(json!({ "db_path": bad_path }).to_string()).unwrap();
            let get_resp =
                take_json(unsafe { capstudio_storage_get_setting_json(get_req.as_ptr()) });
            assert_eq!(get_resp["ok"], false, "expected rejection for {bad_path}");
        }

        let bad_json_val = CString::new(
            json!({ "db_path": db_str, "key": "ui.theme", "value_json": "{broken" }).to_string(),
        )
        .unwrap();
        let bad_val_resp =
            take_json(unsafe { capstudio_storage_set_setting_json(bad_json_val.as_ptr()) });
        assert_eq!(bad_val_resp["ok"], false);

        let empty_key = CString::new(
            json!({ "db_path": db_str, "key": "   ", "value_json": "true" }).to_string(),
        )
        .unwrap();
        let bad_key_resp =
            take_json(unsafe { capstudio_storage_set_setting_json(empty_key.as_ptr()) });
        assert_eq!(bad_key_resp["ok"], false);
    }
}
