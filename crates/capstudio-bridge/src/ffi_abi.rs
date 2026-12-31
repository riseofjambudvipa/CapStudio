// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! C-ABI FFI surface exposing live `TimelineEngine`, `ProjectStore`, `ProviderRegistry`,
//! and secret redaction (`DiagnosticRedactor` + `LocalSecretRedactor`) to `dart:ffi`.

use std::ffi::{CStr, CString, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr;

use capstudio_ai_provider::{LocalSecretRedactor, ProviderRegistry};
use capstudio_api::{CommandBus, SecretRedactor, TimelineCommand};
use capstudio_diagnostics::DiagnosticRedactor;
use capstudio_storage::{ProjectRecord, ProjectStore};
use capstudio_timeline::TimelineEngine;
use serde_json::json;

pub(crate) const MAX_FFI_PAYLOAD_BYTES: usize = 16 * 1024 * 1024;
const ACTIVE_SESSION_PROJECT_ID: &str = "active-session";
const ACTIVE_SESSION_PROJECT_NAME: &str = "CapStudio Live Session";

/// Opaque heap-allocated engine handle owned by the FFI caller until freed via
/// [`capstudio_engine_free`].
pub struct CapStudioEngineHandle {
    engine: TimelineEngine,
    store: ProjectStore,
    providers: ProviderRegistry,
}

impl CapStudioEngineHandle {
    fn try_new() -> Result<Self, String> {
        let engine = TimelineEngine::new();
        let mut store =
            ProjectStore::open_in_memory().map_err(|e| format!("failed to open store: {e}"))?;
        let providers = ProviderRegistry::with_defaults();

        let initial_payload = serde_json::to_value(engine.snapshot())
            .map_err(|e| format!("failed to serialize initial snapshot: {e}"))?;
        store
            .save_project(&ProjectRecord {
                id: ACTIVE_SESSION_PROJECT_ID.to_owned(),
                name: ACTIVE_SESSION_PROJECT_NAME.to_owned(),
                timeline_payload: initial_payload,
                updated_at_epoch_ms: 0,
            })
            .map_err(|e| format!("failed to initialize session project: {e}"))?;

        Ok(Self {
            engine,
            store,
            providers,
        })
    }

    /// Returns a read-only reference to the live `TimelineEngine`.
    #[must_use]
    pub const fn engine(&self) -> &TimelineEngine {
        &self.engine
    }

    /// Returns a read-only reference to the live in-memory `ProjectStore`.
    #[must_use]
    pub const fn store(&self) -> &ProjectStore {
        &self.store
    }

    /// Returns a read-only reference to the live `ProviderRegistry`.
    #[must_use]
    pub const fn providers(&self) -> &ProviderRegistry {
        &self.providers
    }

    fn persist_snapshot(&mut self) -> Result<(), String> {
        let payload = serde_json::to_value(self.engine.snapshot())
            .map_err(|e| format!("failed to serialize snapshot for storage: {e}"))?;
        self.store
            .save_project(&ProjectRecord {
                id: ACTIVE_SESSION_PROJECT_ID.to_owned(),
                name: ACTIVE_SESSION_PROJECT_NAME.to_owned(),
                timeline_payload: payload,
                updated_at_epoch_ms: i64::try_from(self.engine.revision()).unwrap_or(i64::MAX),
            })
            .map_err(|e| format!("failed to persist snapshot: {e}"))
    }
}

pub(crate) fn into_c_string(text: &str) -> *mut c_char {
    match CString::new(text) {
        Ok(cstr) => cstr.into_raw(),
        Err(_) => {
            let sanitized = text.replace('\0', "");
            CString::new(sanitized)
                .map(CString::into_raw)
                .unwrap_or(ptr::null_mut())
        }
    }
}

pub(crate) fn error_json(message: &str) -> *mut c_char {
    let payload = json!({
        "ok": false,
        "error": message,
    })
    .to_string();
    into_c_string(&payload)
}

/// Allocates a new live CapStudio engine handle (`TimelineEngine` + in-memory `ProjectStore`
/// + `ProviderRegistry`). Returns null on initialization failure or caught panic.
///
/// The caller must release the returned pointer with [`capstudio_engine_free`].
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_engine_new() -> *mut CapStudioEngineHandle {
    let result = catch_unwind(|| match CapStudioEngineHandle::try_new() {
        Ok(handle) => Box::into_raw(Box::new(handle)),
        Err(_) => ptr::null_mut(),
    });
    result.unwrap_or(ptr::null_mut())
}

/// Frees a [`CapStudioEngineHandle`] previously returned by [`capstudio_engine_new`].
/// Passing a null pointer is a safe no-op.
///
/// # Safety
/// `handle` must be either null or a valid pointer previously returned by
/// [`capstudio_engine_new`] that has not already been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_engine_free(handle: *mut CapStudioEngineHandle) {
    if handle.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: Caller guarantees `handle` came from `Box::into_raw` in `capstudio_engine_new`
        // and has not been freed yet.
        unsafe {
            drop(Box::from_raw(handle));
        }
    }));
}

/// Executes a JSON-encoded [`TimelineCommand`] against the live `TimelineEngine` and
/// returns a newly allocated UTF-8 JSON C string:
/// `{"ok":true,"rev":...,"can_undo":...,"can_redo":...,"label":...,"track_count":...,"clip_count":...,"snapshot":...}`
/// or `{"ok":false,"error":...}`.
///
/// The caller must release the returned pointer with [`capstudio_string_free`].
///
/// # Safety
/// - `handle` must be null or a valid, exclusively accessed pointer from [`capstudio_engine_new`].
/// - `cmd_json` must be null or a valid NUL-terminated C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_engine_execute_json(
    handle: *mut CapStudioEngineHandle,
    cmd_json: *const c_char,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        if handle.is_null() {
            return error_json("null engine handle");
        }
        if cmd_json.is_null() {
            return error_json("null command json pointer");
        }

        // SAFETY: Non-null pointer validated above; caller guarantees NUL-terminated C string.
        let raw_cstr = unsafe { CStr::from_ptr(cmd_json) };
        if raw_cstr.to_bytes().len() > MAX_FFI_PAYLOAD_BYTES {
            return error_json("command json exceeds 16 MiB FFI payload cap");
        }
        let cmd_str = match raw_cstr.to_str() {
            Ok(s) => s,
            Err(err) => return error_json(&format!("invalid utf-8 in command json: {err}")),
        };

        let cmd: TimelineCommand = match serde_json::from_str(cmd_str) {
            Ok(parsed) => parsed,
            Err(err) => return error_json(&format!("invalid timeline command json: {err}")),
        };

        // SAFETY: Non-null pointer validated above; caller guarantees exclusive mutable access.
        let engine_handle = unsafe { &mut *handle };
        match engine_handle.engine.execute(cmd) {
            Ok(receipt) => {
                if let Err(storage_err) = engine_handle.persist_snapshot() {
                    return error_json(&storage_err);
                }
                let snapshot = engine_handle.engine.snapshot();
                let payload = json!({
                    "ok": true,
                    "rev": receipt.revision,
                    "can_undo": receipt.can_undo,
                    "can_redo": receipt.can_redo,
                    "label": receipt.label,
                    "track_count": snapshot.tracks.len(),
                    "clip_count": snapshot.clips.len(),
                    "snapshot": snapshot,
                })
                .to_string();
                into_c_string(&payload)
            }
            Err(err) => error_json(&err.to_string()),
        }
    }));

    result.unwrap_or_else(|_| error_json("internal panic while executing timeline command"))
}

/// Returns the current live `TimelineEngine` snapshot and revision as a newly allocated
/// UTF-8 JSON C string.
///
/// The caller must release the returned pointer with [`capstudio_string_free`].
///
/// # Safety
/// `handle` must be null or a valid pointer from [`capstudio_engine_new`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_engine_snapshot_json(
    handle: *const CapStudioEngineHandle,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        if handle.is_null() {
            return error_json("null engine handle");
        }
        // SAFETY: Non-null pointer validated above; caller guarantees valid shared reference.
        let engine_handle = unsafe { &*handle };
        let snapshot = engine_handle.engine.snapshot();
        let payload = json!({
            "ok": true,
            "rev": engine_handle.engine.revision(),
            "track_count": snapshot.tracks.len(),
            "clip_count": snapshot.clips.len(),
            "snapshot": snapshot,
        })
        .to_string();
        into_c_string(&payload)
    }));

    result.unwrap_or_else(|_| error_json("internal panic while reading timeline snapshot"))
}

/// Returns the live [`ProviderRegistry::with_defaults`] capability descriptors as a newly
/// allocated UTF-8 JSON C string (`{"ok":true,"providers":[...]}`).
///
/// The caller must release the returned pointer with [`capstudio_string_free`].
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_providers_json() -> *mut c_char {
    let result = catch_unwind(|| {
        let registry = ProviderRegistry::with_defaults();
        let providers = registry.list();
        let payload = json!({
            "ok": true,
            "providers": providers,
        })
        .to_string();
        into_c_string(&payload)
    });

    result.unwrap_or_else(|_| error_json("internal panic while listing providers"))
}

/// Scrubs API keys, Bearer tokens, emails, and OS user home paths from `input` using
/// [`DiagnosticRedactor`] and [`LocalSecretRedactor`], returning a newly allocated UTF-8
/// C string. Returns null if `input` is null, invalid UTF-8, or a panic occurs.
///
/// The caller must release any non-null returned pointer with [`capstudio_string_free`].
///
/// # Safety
/// `input` must be null or a valid NUL-terminated C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_redact_text(input: *const c_char) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        if input.is_null() {
            return ptr::null_mut();
        }
        // SAFETY: Non-null pointer validated above; caller guarantees NUL-terminated C string.
        let raw_cstr = unsafe { CStr::from_ptr(input) };
        if raw_cstr.to_bytes().len() > MAX_FFI_PAYLOAD_BYTES {
            return ptr::null_mut();
        }
        let Ok(text) = raw_cstr.to_str() else {
            return ptr::null_mut();
        };

        let diagnostic_audit = DiagnosticRedactor::new().redact(text);
        let scrubbed = LocalSecretRedactor.redact(&diagnostic_audit.redacted_text);
        into_c_string(&scrubbed)
    }));

    result.unwrap_or(ptr::null_mut())
}

/// Frees a C string previously allocated by any `capstudio_*` FFI function.
/// Passing a null pointer is a safe no-op.
///
/// # Safety
/// `ptr` must be either null or a valid pointer previously returned by a `capstudio_*`
/// FFI function that has not already been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_string_free(ptr: *mut c_char) {
    if ptr.is_null() {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: Caller guarantees `ptr` came from `CString::into_raw` and has not been freed.
        unsafe {
            drop(CString::from_raw(ptr));
        }
    }));
}

/// Allocates a zero-initialized byte buffer of `len` bytes for callers (such as `dart:ffi`)
/// to write NUL-terminated UTF-8 payloads without requiring an external C allocator package.
/// Returns null when `len == 0` or allocation fails.
///
/// The caller must release the buffer via [`capstudio_bytes_free`] with the same `len`.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_bytes_alloc(len: usize) -> *mut u8 {
    if len == 0 || len > isize::MAX as usize {
        return ptr::null_mut();
    }
    let result = catch_unwind(|| {
        let mut buf: Vec<u8> = Vec::new();
        if buf.try_reserve_exact(len).is_err() {
            return ptr::null_mut();
        }
        buf.resize(len, 0);
        let ptr = buf.as_mut_ptr();
        std::mem::forget(buf);
        ptr
    });
    result.unwrap_or(ptr::null_mut())
}

/// Releases a byte buffer previously allocated by [`capstudio_bytes_alloc`].
/// Passing a null pointer or `len == 0` is a safe no-op.
///
/// # Safety
/// `ptr` must be null or a pointer returned by [`capstudio_bytes_alloc`] with the exact same `len`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_bytes_free(ptr: *mut u8, len: usize) {
    if ptr.is_null() || len == 0 || len > isize::MAX as usize {
        return;
    }
    let _ = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: Caller guarantees `ptr` and `len` came from `capstudio_bytes_alloc`.
        unsafe {
            drop(Vec::from_raw_parts(ptr, len, len));
        }
    }));
}
