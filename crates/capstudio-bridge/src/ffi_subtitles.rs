// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! C-ABI FFI surface for `.srt`, `.vtt`, and `.ass` subtitle export (with atomic disk
//! write) and import/parsing backed by `capstudio-ai-offline`.

use std::ffi::{CStr, c_char};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use capstudio_ai_offline::{
    AssExportOptions, SubtitleCue, SubtitleFormat, WordTimestamp, parse_subtitles,
    serialize_subtitles, words_to_subtitle_cues,
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::ffi_abi::{error_json, into_c_string};

const DEFAULT_MAX_WORDS_PER_CUE: usize = 7;
const DEFAULT_MAX_GAP_MS: u64 = 650;
static ATOMIC_TMP_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Deserialize)]
struct WordInput {
    text: String,
    start_ms: u64,
    end_ms: u64,
    #[serde(default = "default_confidence")]
    confidence: f32,
}

const fn default_confidence() -> f32 {
    1.0
}

#[derive(Debug, Deserialize)]
struct SubtitleExportObject {
    #[serde(default)]
    words: Option<Vec<WordInput>>,
    #[serde(default)]
    cues: Option<Vec<SubtitleCue>>,
    #[serde(default)]
    max_words_per_cue: Option<usize>,
    #[serde(default)]
    max_gap_ms: Option<u64>,
    #[serde(default)]
    speaker: Option<String>,
    #[serde(default)]
    ass_options: Option<AssExportOptions>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum SubtitleExportPayload {
    Object(Box<SubtitleExportObject>),
    Cues(Vec<SubtitleCue>),
    Words(Vec<WordInput>),
}

fn ok_json(data: Value) -> *mut c_char {
    into_c_string(&json!({ "ok": true, "data": data }).to_string())
}

// SAFETY: Caller passes a valid non-null NUL-terminated C string pointer (checked before deref).
unsafe fn read_c_str<'a>(ptr: *const c_char, field: &str) -> Result<&'a str, String> {
    if ptr.is_null() {
        return Err(format!("null {field} pointer"));
    }
    // SAFETY: Caller guarantees `ptr` is a valid NUL-terminated C string when non-null.
    let bytes = unsafe { CStr::from_ptr(ptr) }.to_bytes();
    if bytes.len() > 4 * 1024 * 1024 {
        return Err(format!("{field} exceeds 4 MiB payload limit"));
    }
    let s = std::str::from_utf8(bytes).map_err(|_| format!("{field} is not valid UTF-8"))?;
    Ok(s)
}

fn parse_format(raw: &str) -> Result<(SubtitleFormat, &'static str), String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "srt" => Ok((SubtitleFormat::Srt, "srt")),
        "vtt" => Ok((SubtitleFormat::Vtt, "vtt")),
        "ass" => Ok((SubtitleFormat::Ass, "ass")),
        other => Err(format!(
            "unsupported subtitle format '{other}': expected srt, vtt, or ass"
        )),
    }
}

/// Validates that `raw_path` is a safe destination file path with no traversal segments
/// or control characters.
pub fn validate_safe_subtitle_path(raw_path: &str) -> Result<PathBuf, String> {
    let trimmed = raw_path.trim();
    if trimmed.is_empty() {
        return Err("output_path must not be empty".to_string());
    }
    if trimmed.bytes().any(|b| b == 0 || b < 0x20 || b == 0x7F) {
        return Err("output_path contains disallowed control characters".to_string());
    }
    if trimmed.split(['/', '\\']).any(|seg| seg == "..") {
        return Err("path traversal segment '..' is not allowed".to_string());
    }
    let path = Path::new(trimmed);
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err("path traversal component '..' is not allowed".to_string());
    }
    let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
        return Err("output_path must include a valid file name".to_string());
    };
    if file_name.trim().is_empty() || file_name == "." || file_name == ".." {
        return Err("output_path must include a valid file name".to_string());
    }
    if fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err("output_path must not be a symbolic link".to_string());
    }
    if path.exists() && path.is_dir() {
        return Err("output_path points to a directory, expected a subtitle file".to_string());
    }
    Ok(path.to_path_buf())
}

fn write_file_atomic(target: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = target.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| format!("failed to create output dir: {e}"))?;
    }
    let parent_dir = target
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let seq = ATOMIC_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = parent_dir.join(format!(".capstudio_sub_{}_{}.tmp", std::process::id(), seq));

    let res = (|| -> Result<(), String> {
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
            .map_err(|e| format!("failed to create temp subtitle file: {e}"))?;
        f.write_all(bytes)
            .map_err(|e| format!("failed to write subtitle bytes: {e}"))?;
        f.sync_all()
            .map_err(|e| format!("failed to sync subtitle file: {e}"))?;
        drop(f);
        fs::rename(&tmp, target)
            .map_err(|e| format!("failed to atomically rename subtitle file: {e}"))
    })();
    if res.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    res
}

fn to_word_timestamps(words: Vec<WordInput>) -> Vec<WordTimestamp> {
    words
        .into_iter()
        .map(|w| WordTimestamp {
            text: w.text,
            start_ms: w.start_ms,
            end_ms: w.end_ms,
            confidence: w.confidence,
        })
        .collect()
}

fn build_cues_from_payload(
    payload: SubtitleExportPayload,
) -> Result<(Vec<SubtitleCue>, Option<AssExportOptions>), String> {
    match payload {
        SubtitleExportPayload::Cues(cues) => Ok((cues, None)),
        SubtitleExportPayload::Words(words) => {
            let cues = words_to_subtitle_cues(
                &to_word_timestamps(words),
                DEFAULT_MAX_WORDS_PER_CUE,
                DEFAULT_MAX_GAP_MS,
                None,
            )
            .map_err(|e| format!("failed to build subtitle cues: {e}"))?;
            Ok((cues, None))
        }
        SubtitleExportPayload::Object(obj) => {
            let ass_options = obj.ass_options;
            if let Some(cues) = obj.cues {
                return Ok((cues, ass_options));
            }
            let Some(words) = obj.words else {
                return Err("export object must contain either 'words' or 'cues'".to_string());
            };
            let cues = words_to_subtitle_cues(
                &to_word_timestamps(words),
                obj.max_words_per_cue.unwrap_or(DEFAULT_MAX_WORDS_PER_CUE),
                obj.max_gap_ms.unwrap_or(DEFAULT_MAX_GAP_MS),
                obj.speaker.as_deref(),
            )
            .map_err(|e| format!("failed to build subtitle cues: {e}"))?;
            Ok((cues, ass_options))
        }
    }
}

/// Exports timed words or cues into `.srt`, `.vtt`, or `.ass` format using
/// `capstudio-ai-offline`, writing atomically to `output_path` when non-null and non-empty.
///
/// Returns `{"ok": true, "data": {"format": ..., "cue_count": ..., "content": ..., "bytes_written": ..., "output_path": ...}}`
/// or `{"ok": false, "error": "..."}`.
/// Caller must release the returned pointer via [`crate::ffi_abi::capstudio_string_free`].
///
/// # Safety
/// `words_json`, `format`, and `output_path` must be null or valid NUL-terminated UTF-8 C strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_subtitles_export_json(
    words_json: *const c_char,
    format: *const c_char,
    output_path: *const c_char,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: Caller passes a valid non-null NUL-terminated C string pointer (checked before deref).
        let raw_words = match unsafe { read_c_str(words_json, "words_json") } {
            Ok(s) => s,
            Err(e) => return error_json(&e),
        };
        // SAFETY: Caller passes a valid non-null NUL-terminated C string pointer (checked before deref).
        let raw_format = match unsafe { read_c_str(format, "format") } {
            Ok(s) => s,
            Err(e) => return error_json(&e),
        };
        let (sub_format, format_label) = match parse_format(raw_format) {
            Ok(f) => f,
            Err(e) => return error_json(&e),
        };

        let target_path = if output_path.is_null() {
            None
        } else {
            // SAFETY: Caller passes a valid non-null NUL-terminated C string pointer (checked before deref).
            let raw_out = match unsafe { read_c_str(output_path, "output_path") } {
                Ok(s) => s,
                Err(e) => return error_json(&e),
            };
            if raw_out.trim().is_empty() {
                None
            } else {
                match validate_safe_subtitle_path(raw_out) {
                    Ok(p) => Some(p),
                    Err(e) => return error_json(&e),
                }
            }
        };

        let payload: SubtitleExportPayload = match serde_json::from_str(raw_words) {
            Ok(p) => p,
            Err(e) => return error_json(&format!("invalid words_json payload: {e}")),
        };
        let (cues, ass_options) = match build_cues_from_payload(payload) {
            Ok(res) => res,
            Err(e) => return error_json(&e),
        };
        let content = match serialize_subtitles(sub_format, &cues, ass_options.as_ref()) {
            Ok(text) => text,
            Err(e) => return error_json(&format!("subtitle serialization failed: {e}")),
        };

        let (bytes_written, written_path) = if let Some(path) = target_path {
            if let Err(e) = write_file_atomic(&path, content.as_bytes()) {
                return error_json(&e);
            }
            (content.len(), Some(path.to_string_lossy().into_owned()))
        } else {
            (0usize, None)
        };

        ok_json(json!({
            "format": format_label,
            "cue_count": cues.len(),
            "content": content,
            "bytes_written": bytes_written,
            "output_path": written_path,
        }))
    }));
    result.unwrap_or_else(|_| error_json("internal panic in capstudio_subtitles_export_json"))
}

/// Parses raw `.srt`, `.vtt`, or `.ass` subtitle text into structured [`SubtitleCue`] JSON
/// using `capstudio-ai-offline`.
///
/// Returns `{"ok": true, "data": {"format": ..., "cue_count": ..., "cues": [...]}}`
/// or `{"ok": false, "error": "..."}`.
/// Caller must release the returned pointer via [`crate::ffi_abi::capstudio_string_free`].
///
/// # Safety
/// `subtitle_text` and `format` must be null or valid NUL-terminated UTF-8 C strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn capstudio_subtitles_import_json(
    subtitle_text: *const c_char,
    format: *const c_char,
) -> *mut c_char {
    let result = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: Caller passes a valid non-null NUL-terminated C string pointer (checked before deref).
        let raw_text = match unsafe { read_c_str(subtitle_text, "subtitle_text") } {
            Ok(s) => s,
            Err(e) => return error_json(&e),
        };
        // SAFETY: Caller passes a valid non-null NUL-terminated C string pointer (checked before deref).
        let raw_format = match unsafe { read_c_str(format, "format") } {
            Ok(s) => s,
            Err(e) => return error_json(&e),
        };
        let (sub_format, format_label) = match parse_format(raw_format) {
            Ok(f) => f,
            Err(e) => return error_json(&e),
        };
        let cues = match parse_subtitles(sub_format, raw_text) {
            Ok(c) => c,
            Err(e) => return error_json(&format!("subtitle parse failed: {e}")),
        };
        ok_json(json!({
            "format": format_label,
            "cue_count": cues.len(),
            "cues": cues,
        }))
    }));
    result.unwrap_or_else(|_| error_json("internal panic in capstudio_subtitles_import_json"))
}

#[cfg(test)]
mod tests;
