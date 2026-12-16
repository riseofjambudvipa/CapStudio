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

unsafe fn read_c_str<'a>(ptr: *const c_char, field: &str) -> Result<&'a str, String> {
    if ptr.is_null() {
        return Err(format!("null {field} pointer"));
    }
    // SAFETY: Caller guarantees `ptr` is a valid NUL-terminated C string when non-null.
    unsafe { CStr::from_ptr(ptr) }
        .to_str()
        .map_err(|_| format!("{field} is not valid UTF-8"))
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
    if trimmed.bytes().any(|b| b == 0 || b < 0x20) {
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
        let raw_words = match unsafe { read_c_str(words_json, "words_json") } {
            Ok(s) => s,
            Err(e) => return error_json(&e),
        };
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
        let raw_text = match unsafe { read_c_str(subtitle_text, "subtitle_text") } {
            Ok(s) => s,
            Err(e) => return error_json(&e),
        };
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
mod tests {
    use std::ffi::CString;
    use std::ptr;

    use super::*;
    use crate::ffi_abi::capstudio_string_free;

    static SUB_TEST_DIR_SEQ: AtomicU64 = AtomicU64::new(1);

    struct TempTestDir(PathBuf);

    impl TempTestDir {
        fn new(label: &str) -> Self {
            let seq = SUB_TEST_DIR_SEQ.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "capstudio_ffi_subtitles_{label}_{}_{}",
                std::process::id(),
                seq
            ));
            fs::create_dir_all(&dir).expect("create temp test dir");
            Self(dir)
        }
    }

    impl Drop for TempTestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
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
    fn srt_vtt_ass_disk_export_and_import_roundtrip() {
        let dir = TempTestDir::new("roundtrip");
        let words_payload = CString::new(
            json!({
                "speaker": "Speaker 1",
                "max_words_per_cue": 3,
                "max_gap_ms": 500,
                "words": [
                    { "text": "Hello", "start_ms": 100, "end_ms": 420, "confidence": 0.98 },
                    { "text": "नमस्ते", "start_ms": 450, "end_ms": 900, "confidence": 0.96 },
                    { "text": "CapStudio", "start_ms": 1600, "end_ms": 2200, "confidence": 0.99 }
                ]
            })
            .to_string(),
        )
        .unwrap();

        for (fmt, ext) in [("srt", "srt"), ("vtt", "vtt"), ("ass", "ass")] {
            let out_file = dir.0.join("exports").join(format!("captions.{ext}"));
            let fmt_c = CString::new(fmt).unwrap();
            let out_c = CString::new(out_file.to_string_lossy().as_ref()).unwrap();

            let exported = take_json(unsafe {
                capstudio_subtitles_export_json(
                    words_payload.as_ptr(),
                    fmt_c.as_ptr(),
                    out_c.as_ptr(),
                )
            });
            assert_eq!(exported["ok"], true, "export failed for {fmt}: {exported}");
            assert_eq!(exported["data"]["format"], fmt);
            assert_eq!(exported["data"]["cue_count"], 2);

            let content = exported["data"]["content"].as_str().unwrap();
            let bytes_written = exported["data"]["bytes_written"].as_u64().unwrap() as usize;
            assert_eq!(bytes_written, content.len());
            assert!(bytes_written > 0);
            assert_eq!(fs::read_to_string(&out_file).unwrap(), content);

            let text_c = CString::new(content).unwrap();
            let imported = take_json(unsafe {
                capstudio_subtitles_import_json(text_c.as_ptr(), fmt_c.as_ptr())
            });
            assert_eq!(imported["ok"], true, "import failed for {fmt}: {imported}");
            assert_eq!(imported["data"]["cue_count"], 2);
            assert_eq!(imported["data"]["cues"][0]["start_ms"], 100);
            assert_eq!(imported["data"]["cues"][0]["end_ms"], 900);
            assert!(
                imported["data"]["cues"][0]["text"]
                    .as_str()
                    .unwrap()
                    .contains("नमस्ते")
            );
            if fmt == "ass" {
                assert_eq!(imported["data"]["cues"][0]["words"].as_array().unwrap().len(), 2);
            }
        }

        // Empty output_path returns content in memory without writing to disk.
        let bare_words = CString::new(
            json!([
                { "text": "Direct", "start_ms": 0, "end_ms": 500 },
                { "text": "Memory", "start_ms": 520, "end_ms": 1000 }
            ])
            .to_string(),
        )
        .unwrap();
        let srt_c = CString::new("SRT").unwrap();
        let empty_c = CString::new("").unwrap();
        let mem_resp = take_json(unsafe {
            capstudio_subtitles_export_json(bare_words.as_ptr(), srt_c.as_ptr(), empty_c.as_ptr())
        });
        assert_eq!(mem_resp["ok"], true);
        assert_eq!(mem_resp["data"]["bytes_written"], 0);
        assert!(mem_resp["data"]["output_path"].is_null());
        assert!(mem_resp["data"]["content"].as_str().unwrap().contains("Direct Memory"));
    }

    #[test]
    fn rejects_invalid_format_null_pointers_and_path_traversal() {
        let valid_words =
            CString::new(json!([{ "text": "Hi", "start_ms": 0, "end_ms": 400 }]).to_string())
                .unwrap();
        let valid_fmt = CString::new("srt").unwrap();
        let bad_fmt = CString::new("txt").unwrap();
        let empty_path = CString::new("").unwrap();

        for resp in [
            take_json(unsafe {
                capstudio_subtitles_export_json(ptr::null(), valid_fmt.as_ptr(), empty_path.as_ptr())
            }),
            take_json(unsafe {
                capstudio_subtitles_export_json(valid_words.as_ptr(), ptr::null(), empty_path.as_ptr())
            }),
            take_json(unsafe { capstudio_subtitles_import_json(ptr::null(), valid_fmt.as_ptr()) }),
            take_json(unsafe { capstudio_subtitles_import_json(valid_words.as_ptr(), ptr::null()) }),
        ] {
            assert_eq!(resp["ok"], false);
            assert!(resp["error"].as_str().unwrap_or("").contains("null"));
        }

        let exp_bad_fmt = take_json(unsafe {
            capstudio_subtitles_export_json(valid_words.as_ptr(), bad_fmt.as_ptr(), ptr::null())
        });
        assert_eq!(exp_bad_fmt["ok"], false);
        assert!(
            exp_bad_fmt["error"]
                .as_str()
                .unwrap_or("")
                .contains("unsupported subtitle format")
        );

        let imp_bad_fmt = take_json(unsafe {
            capstudio_subtitles_import_json(valid_words.as_ptr(), bad_fmt.as_ptr())
        });
        assert_eq!(imp_bad_fmt["ok"], false);

        for bad_path in ["../escape.srt", "a/../../b.vtt", "a\\..\\b.ass"] {
            let path_c = CString::new(bad_path).unwrap();
            let resp = take_json(unsafe {
                capstudio_subtitles_export_json(
                    valid_words.as_ptr(),
                    valid_fmt.as_ptr(),
                    path_c.as_ptr(),
                )
            });
            assert_eq!(resp["ok"], false, "expected rejection for `{bad_path}`");
            assert!(resp["error"].as_str().unwrap_or("").contains("traversal"));
        }

        let bad_srt = CString::new("not a valid subtitle file").unwrap();
        let bad_imp = take_json(unsafe {
            capstudio_subtitles_import_json(bad_srt.as_ptr(), valid_fmt.as_ptr())
        });
        assert_eq!(bad_imp["ok"], false);
    }
}
