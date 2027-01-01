// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! C-ABI FFI surface for SQLite WAL project persistence backed by `capstudio-storage`.
//!
//! Every exported function returns a newly allocated UTF-8 JSON C string using the
//! envelope `{"ok": true, "data": ...}` on success or `{"ok": false, "error": "..."}`
//! on failure. Callers must release returned pointers via [`crate::ffi_abi::capstudio_string_free`].

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Component, Path, PathBuf};

use capstudio_storage::{ProjectRecord, ProjectStore};
use serde_json::{Value, json};

use crate::ffi_abi::{error_json, into_c_string};

fn ok_json(data: Value) -> *mut c_char {
    let payload = json!({
        "ok": true,
        "data": data,
    })
    .to_string();
    into_c_string(&payload)
}

const MAX_FFI_PAYLOAD_BYTES: usize = 4 * 1024 * 1024;
unsafe fn read_c_str<'a>(ptr: *const c_char, field: &str) -> Result<&'a str, String> { // SAFETY: Caller passes a valid non-null NUL-terminated C string pointer (checked before deref).
    if ptr.is_null() { return Err(format!("null {field} pointer")); }
    let bytes = unsafe { CStr::from_ptr(ptr) }.to_bytes();
    if bytes.len() > MAX_FFI_PAYLOAD_BYTES { return Err(format!("{field} exceeds {MAX_FFI_PAYLOAD_BYTES} byte limit")); }
    let s = std::str::from_utf8(bytes).map_err(|_| format!("{field} is not valid UTF-8"))?;
    Ok(s)
}

/// Validates that `raw_path` is a safe filesystem path for a SQLite WAL database
/// with no traversal segments, control characters, or in-memory/URI shortcuts.
pub fn validate_safe_db_path(raw_path: &str) -> Result<PathBuf, String> {
    let trimmed = raw_path.trim();
    if trimmed.is_empty() {
        return Err("db_path must not be empty".to_string());
    }
    if trimmed.bytes().any(|b| b == 0 || b < 0x20 || b == 0x7F) {
        return Err("db_path contains disallowed control characters".to_string());
    }
    if trimmed.eq_ignore_ascii_case(":memory:") || trimmed.to_ascii_lowercase().starts_with("file:")
    {
        return Err("db_path must be a local filesystem path, not a SQLite URI".to_string());
    }
    // Block both POSIX (`../`) and Windows (`..\`) traversal segments cross-platform.
    for segment in trimmed.split(['/', '\\']) {
        if segment == ".." {
            return Err("path traversal segment '..' is not allowed".to_string());
        }
    }

    let path = Path::new(trimmed);
    for component in path.components() {
        if matches!(component, Component::ParentDir) {
            return Err("path traversal component '..' is not allowed".to_string());
        }
    }

    let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
        return Err("db_path must include a valid file name".to_string());
    };
    if file_name.trim().is_empty() || file_name == "." || file_name == ".." {
        return Err("db_path must include a valid file name".to_string());
    }
    if std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err("db_path must not be a symbolic link".to_string());
    }
    if path.exists() && path.is_dir() {
        return Err("db_path points to a directory, expected a database file".to_string());
    }

    Ok(path.to_path_buf())
}

/// Atomically saves (inserts or updates) a JSON-encoded [`ProjectRecord`] into the
/// SQLite WAL database at `db_path`.
///
/// Returns `{"ok": true, "data": {"id": ..., "name": ..., "updated_at_epoch_ms": ..., "journal_mode": "wal", "schema_version": ...}}`
/// or `{"ok": false, "error": "..."}`.
/// Caller must release the returned pointer via [`crate::ffi_abi::capstudio_string_free`].
///
/// # Safety
/// `db_path` and `project_json` must be null or valid NUL-terminated UTF-8 C strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_storage_save_project_json(
    db_path: *const c_char,
    project_json: *const c_char,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let raw_db_path = match unsafe { read_c_str(db_path, "db_path") } { // SAFETY: Caller passes a valid non-null NUL-terminated C string pointer (checked before deref).
            Ok(s) => s,
            Err(e) => return error_json(&e),
        };
        let raw_project = match unsafe { read_c_str(project_json, "project_json") } { // SAFETY: Caller passes a valid non-null NUL-terminated C string pointer (checked before deref).
            Ok(s) => s,
            Err(e) => return error_json(&e),
        };

        let validated_path = match validate_safe_db_path(raw_db_path) {
            Ok(p) => p,
            Err(e) => return error_json(&e),
        };
        let record: ProjectRecord = match serde_json::from_str(raw_project) {
            Ok(r) => r,
            Err(e) => return error_json(&format!("invalid project json: {e}")),
        };

        let mut store = match ProjectStore::open(&validated_path) {
            Ok(s) => s,
            Err(e) => return error_json(&format!("failed to open project store: {e}")),
        };
        if let Err(e) = store.save_project(&record) {
            return error_json(&format!("failed to save project: {e}"));
        }
        let journal_mode = store.journal_mode().unwrap_or_else(|_| "unknown".to_string());
        let schema_version = store.schema_version().unwrap_or(0);

        ok_json(json!({
            "id": record.id,
            "name": record.name,
            "updated_at_epoch_ms": record.updated_at_epoch_ms,
            "journal_mode": journal_mode,
            "schema_version": schema_version,
        }))
    }));

    result.unwrap_or_else(|_| error_json("internal panic in capstudio_storage_save_project_json"))
}

/// Loads a full [`ProjectRecord`] by `project_id` from the SQLite WAL database at `db_path`.
///
/// Returns `{"ok": true, "data": <ProjectRecord>}` or `{"ok": false, "error": "..."}`.
/// Caller must release the returned pointer via [`crate::ffi_abi::capstudio_string_free`].
///
/// # Safety
/// `db_path` and `project_id` must be null or valid NUL-terminated UTF-8 C strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_storage_load_project_json(
    db_path: *const c_char,
    project_id: *const c_char,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let raw_db_path = match unsafe { read_c_str(db_path, "db_path") } { // SAFETY: Caller passes a valid non-null NUL-terminated C string pointer (checked before deref).
            Ok(s) => s,
            Err(e) => return error_json(&e),
        };
        let raw_id = match unsafe { read_c_str(project_id, "project_id") } { // SAFETY: Caller passes a valid non-null NUL-terminated C string pointer (checked before deref).
            Ok(s) => s,
            Err(e) => return error_json(&e),
        };

        let validated_path = match validate_safe_db_path(raw_db_path) {
            Ok(p) => p,
            Err(e) => return error_json(&e),
        };
        let store = match ProjectStore::open(&validated_path) {
            Ok(s) => s,
            Err(e) => return error_json(&format!("failed to open project store: {e}")),
        };
        let record = match store.load_project(raw_id) {
            Ok(r) => r,
            Err(e) => return error_json(&format!("failed to load project: {e}")),
        };

        match serde_json::to_value(&record) {
            Ok(data) => ok_json(data),
            Err(e) => error_json(&format!("failed to serialize project: {e}")),
        }
    }));

    result.unwrap_or_else(|_| error_json("internal panic in capstudio_storage_load_project_json"))
}

/// Lists all project summaries ordered from most recently updated to oldest from the
/// SQLite WAL database at `db_path`.
///
/// Returns `{"ok": true, "data": {"count": ..., "projects": [...]}}` or `{"ok": false, "error": "..."}`.
/// Caller must release the returned pointer via [`crate::ffi_abi::capstudio_string_free`].
///
/// # Safety
/// `db_path` must be null or a valid NUL-terminated UTF-8 C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_storage_list_projects_json(
    db_path: *const c_char,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let raw_db_path = match unsafe { read_c_str(db_path, "db_path") } { // SAFETY: Caller passes a valid non-null NUL-terminated C string pointer (checked before deref).
            Ok(s) => s,
            Err(e) => return error_json(&e),
        };
        let validated_path = match validate_safe_db_path(raw_db_path) {
            Ok(p) => p,
            Err(e) => return error_json(&e),
        };
        let store = match ProjectStore::open(&validated_path) {
            Ok(s) => s,
            Err(e) => return error_json(&format!("failed to open project store: {e}")),
        };
        let projects = match store.list_projects() {
            Ok(p) => p,
            Err(e) => return error_json(&format!("failed to list projects: {e}")),
        };

        ok_json(json!({
            "count": projects.len(),
            "projects": projects,
        }))
    }));

    result.unwrap_or_else(|_| error_json("internal panic in capstudio_storage_list_projects_json"))
}

/// Atomically deletes a project (and cascades recovery snapshots) by `project_id` from
/// the SQLite WAL database at `db_path`.
///
/// Returns `{"ok": true, "data": {"deleted": true, "project_id": ...}}` or `{"ok": false, "error": "..."}`.
/// Caller must release the returned pointer via [`crate::ffi_abi::capstudio_string_free`].
///
/// # Safety
/// `db_path` and `project_id` must be null or valid NUL-terminated UTF-8 C strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_storage_delete_project_json(
    db_path: *const c_char,
    project_id: *const c_char,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let raw_db_path = match unsafe { read_c_str(db_path, "db_path") } { // SAFETY: Caller passes a valid non-null NUL-terminated C string pointer (checked before deref).
            Ok(s) => s,
            Err(e) => return error_json(&e),
        };
        let raw_id = match unsafe { read_c_str(project_id, "project_id") } { // SAFETY: Caller passes a valid non-null NUL-terminated C string pointer (checked before deref).
            Ok(s) => s,
            Err(e) => return error_json(&e),
        };

        let validated_path = match validate_safe_db_path(raw_db_path) {
            Ok(p) => p,
            Err(e) => return error_json(&e),
        };
        let mut store = match ProjectStore::open(&validated_path) {
            Ok(s) => s,
            Err(e) => return error_json(&format!("failed to open project store: {e}")),
        };
        if let Err(e) = store.delete_project(raw_id) {
            return error_json(&format!("failed to delete project: {e}"));
        }

        ok_json(json!({
            "deleted": true,
            "project_id": raw_id,
        }))
    }));

    result.unwrap_or_else(|_| error_json("internal panic in capstudio_storage_delete_project_json"))
}

#[cfg(test)]
mod tests {
    use std::ffi::CString;
    use std::ptr;
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::*;
    use crate::ffi_abi::capstudio_string_free;

    static TEST_DIR_SEQ: AtomicU64 = AtomicU64::new(1);

    struct TempTestDir(PathBuf);

    impl TempTestDir {
        fn new(label: &str) -> Self {
            let seq = TEST_DIR_SEQ.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "capstudio_ffi_storage_{label}_{}_{}",
                std::process::id(),
                seq
            ));
            std::fs::create_dir_all(&dir).expect("create temp test dir");
            Self(dir)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempTestDir {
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
    fn sqlite_wal_save_list_load_delete_roundtrip() {
        let dir = TempTestDir::new("roundtrip");
        let db_file = dir.path().join("nested").join("projects.db");
        let db_c = CString::new(db_file.to_string_lossy().as_ref()).unwrap();

        let proj_1 = CString::new(
            json!({
                "id": "proj-alpha",
                "name": "Alpha Cut",
                "timeline_payload": { "fps": { "num": 30000, "den": 1001 }, "tracks": 2 },
                "updated_at_epoch_ms": 1_765_800_000_000_i64
            })
            .to_string(),
        )
        .unwrap();
        let proj_2 = CString::new(
            json!({
                "id": "proj-beta",
                "name": "Beta Trailer",
                "timeline_payload": { "fps": { "num": 60, "den": 1 }, "tracks": 4 },
                "updated_at_epoch_ms": 1_765_900_000_000_i64
            })
            .to_string(),
        )
        .unwrap();

        let save_1 = take_json(unsafe {
            capstudio_storage_save_project_json(db_c.as_ptr(), proj_1.as_ptr())
        });
        assert_eq!(save_1["ok"], true);
        assert_eq!(save_1["data"]["id"], "proj-alpha");
        assert_eq!(save_1["data"]["journal_mode"], "wal");
        assert!(db_file.exists());

        let save_2 = take_json(unsafe {
            capstudio_storage_save_project_json(db_c.as_ptr(), proj_2.as_ptr())
        });
        assert_eq!(save_2["ok"], true);

        let listed = take_json(unsafe { capstudio_storage_list_projects_json(db_c.as_ptr()) });
        assert_eq!(listed["ok"], true);
        assert_eq!(listed["data"]["count"], 2);
        // Most recently updated comes first.
        assert_eq!(listed["data"]["projects"][0]["id"], "proj-beta");
        assert_eq!(listed["data"]["projects"][1]["id"], "proj-alpha");

        let id_alpha = CString::new("proj-alpha").unwrap();
        let loaded = take_json(unsafe {
            capstudio_storage_load_project_json(db_c.as_ptr(), id_alpha.as_ptr())
        });
        assert_eq!(loaded["ok"], true);
        assert_eq!(loaded["data"]["name"], "Alpha Cut");
        assert_eq!(loaded["data"]["timeline_payload"]["fps"]["num"], 30000);

        let deleted = take_json(unsafe {
            capstudio_storage_delete_project_json(db_c.as_ptr(), id_alpha.as_ptr())
        });
        assert_eq!(deleted["ok"], true);
        assert_eq!(deleted["data"]["deleted"], true);
        assert_eq!(deleted["data"]["project_id"], "proj-alpha");

        // Loading after delete must return ok=false.
        let missing = take_json(unsafe {
            capstudio_storage_load_project_json(db_c.as_ptr(), id_alpha.as_ptr())
        });
        assert_eq!(missing["ok"], false);
        assert!(missing["error"].as_str().unwrap_or("").contains("not found"));

        let listed_after = take_json(unsafe { capstudio_storage_list_projects_json(db_c.as_ptr()) });
        assert_eq!(listed_after["ok"], true);
        assert_eq!(listed_after["data"]["count"], 1);
        assert_eq!(listed_after["data"]["projects"][0]["id"], "proj-beta");
    }

    #[test]
    fn rejects_null_pointers_path_traversal_and_invalid_payloads() {
        let dir = TempTestDir::new("negatives");
        let db_file = dir.path().join("safe.db");
        let db_c = CString::new(db_file.to_string_lossy().as_ref()).unwrap();
        let valid_id = CString::new("proj-1").unwrap();
        let valid_proj = CString::new(
            json!({
                "id": "proj-1",
                "name": "Test",
                "timeline_payload": {},
                "updated_at_epoch_ms": 1
            })
            .to_string(),
        )
        .unwrap();

        // Null pointer guards across all 4 endpoints.
        for resp in [
            take_json(unsafe { capstudio_storage_save_project_json(ptr::null(), valid_proj.as_ptr()) }),
            take_json(unsafe { capstudio_storage_save_project_json(db_c.as_ptr(), ptr::null()) }),
            take_json(unsafe { capstudio_storage_load_project_json(ptr::null(), valid_id.as_ptr()) }),
            take_json(unsafe { capstudio_storage_load_project_json(db_c.as_ptr(), ptr::null()) }),
            take_json(unsafe { capstudio_storage_list_projects_json(ptr::null()) }),
            take_json(unsafe { capstudio_storage_delete_project_json(ptr::null(), valid_id.as_ptr()) }),
            take_json(unsafe { capstudio_storage_delete_project_json(db_c.as_ptr(), ptr::null()) }),
        ] {
            assert_eq!(resp["ok"], false);
            assert!(resp["error"].as_str().unwrap_or("").contains("null"));
        }

        // Path traversal (`..`) and SQLite URI rejection.
        for bad in [
            "../escape.db",
            "nested/../../escape.db",
            "nested\\..\\escape.db",
            ":memory:",
            "file:memdb1?mode=memory",
            "   ",
        ] {
            let bad_c = CString::new(bad).unwrap();
            let resp = take_json(unsafe {
                capstudio_storage_save_project_json(bad_c.as_ptr(), valid_proj.as_ptr())
            });
            assert_eq!(resp["ok"], false, "expected rejection for `{bad}`");
        }

        // Malformed JSON and missing project delete.
        let bad_json = CString::new("{not-json").unwrap();
        let bad_resp = take_json(unsafe {
            capstudio_storage_save_project_json(db_c.as_ptr(), bad_json.as_ptr())
        });
        assert_eq!(bad_resp["ok"], false);

        let ghost = CString::new("does-not-exist").unwrap();
        let del_missing = take_json(unsafe {
            capstudio_storage_delete_project_json(db_c.as_ptr(), ghost.as_ptr())
        });
        assert_eq!(del_missing["ok"], false);
    }
}
