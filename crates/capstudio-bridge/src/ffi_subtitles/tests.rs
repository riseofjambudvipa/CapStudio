// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Unit tests for `ffi_subtitles` C-ABI export/import roundtrips and security guards.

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
