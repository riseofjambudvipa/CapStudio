// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end C-ABI integration tests for headless YUV420p compositing,
//! Zero-GPL `shiguredo_mp4` AV1+Opus `.mp4` export, and ISO BMFF probing.

use std::ffi::{CStr, CString};
use std::fs;
use std::os::raw::c_char;
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::atomic::{AtomicU64, Ordering};

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::ffi_media::{capstudio_export_sample_mp4_json, capstudio_probe_mp4_json};
use serde_json::{Value, json};

static NEXT_TEST_ID: AtomicU64 = AtomicU64::new(1);

struct TempFileGuard(PathBuf);

impl TempFileGuard {
    fn new(name_prefix: &str, ext: &str) -> Self {
        let seq = NEXT_TEST_ID.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let path = std::env::temp_dir().join(format!("{name_prefix}_{pid}_{seq}.{ext}"));
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
        let tmp_companion = self.0.with_extension("mp4.tmp");
        let _ = fs::remove_file(tmp_companion);
    }
}

unsafe fn take_c_string(raw: *mut c_char) -> String {
    assert!(!raw.is_null(), "expected non-null C string from FFI");
    let text = unsafe { CStr::from_ptr(raw) }
        .to_str()
        .expect("FFI response must be valid UTF-8")
        .to_owned();
    unsafe { capstudio_string_free(raw) };
    text
}

fn find_box_size(boxes: &[Value], fourcc: &str) -> u64 {
    boxes
        .iter()
        .find(|b| b["box_type"] == fourcc)
        .and_then(|b| b["size_bytes"].as_u64())
        .unwrap_or(0)
}

#[test]
fn c_abi_export_and_probe_av1_opus_mp4_roundtrip_verifies_boxes_and_metadata() {
    let guard = TempFileGuard::new("capstudio_ffi_e2e", "mp4");
    let path_c = CString::new(guard.path().to_str().expect("utf-8 temp path")).unwrap();
    let params_c = CString::new(
        json!({
            "width": 160,
            "height": 90,
            "fps": 30,
            "frame_count": 6,
            "include_audio": true,
            "audio_sample_rate": 48_000,
            "audio_channels": 2,
            "verify_parity": true,
            "surface_tier": "desktop_standard"
        })
        .to_string(),
    )
    .unwrap();

    let export_resp: Value = unsafe {
        serde_json::from_str(&take_c_string(capstudio_export_sample_mp4_json(
            path_c.as_ptr(),
            params_c.as_ptr(),
        )))
        .expect("valid export json")
    };

    assert_eq!(export_resp["ok"], true, "export failed: {export_resp}");
    assert_eq!(export_resp["width"], 160);
    assert_eq!(export_resp["height"], 90);
    assert_eq!(export_resp["fps"], 30);
    assert_eq!(export_resp["frame_count"], 6);
    assert_eq!(export_resp["duration_ms"], 200);
    assert_eq!(export_resp["codec"], "av01");
    assert_eq!(export_resp["audio_codec"], "Opus");
    assert_eq!(export_resp["yuv420p_frame_bytes"], 160 * 90 * 3 / 2);
    assert_eq!(export_resp["parity_verified"], true);
    assert!(export_resp["estimated_vram_bytes"].as_u64().unwrap_or(0) > 0);

    let exported_size = export_resp["file_size_bytes"].as_u64().unwrap();
    assert!(exported_size > 160 * 90 * 3 / 2);
    assert!(guard.path().is_file());

    let disk_bytes = fs::read(guard.path()).expect("read exported mp4 from disk");
    assert_eq!(disk_bytes.len() as u64, exported_size);
    assert_eq!(&disk_bytes[4..8], b"ftyp");

    // Probe the exported MP4 back through the C-ABI.
    let probe_resp: Value = unsafe {
        serde_json::from_str(&take_c_string(capstudio_probe_mp4_json(path_c.as_ptr())))
            .expect("valid probe json")
    };

    assert_eq!(probe_resp["ok"], true, "probe failed: {probe_resp}");
    assert_eq!(probe_resp["file_size_bytes"], exported_size);
    assert_eq!(probe_resp["duration_ms"], 200);
    assert_eq!(probe_resp["frame_count"], 6);
    assert_eq!(probe_resp["codec"], "av01");
    assert_eq!(probe_resp["audio_codec"], "Opus");
    assert_eq!(probe_resp["has_ftyp"], true);
    assert_eq!(probe_resp["has_moov"], true);
    assert_eq!(probe_resp["has_mdat"], true);

    let boxes = probe_resp["boxes"].as_array().expect("boxes array");
    assert!(find_box_size(boxes, "ftyp") >= 16);
    assert!(find_box_size(boxes, "moov") >= 32);
    assert!(find_box_size(boxes, "mdat") > 160 * 90 * 3 / 2);

    let tracks = probe_resp["tracks"].as_array().expect("tracks array");
    assert_eq!(tracks.len(), 2);

    let video = tracks
        .iter()
        .find(|t| t["kind"] == "video")
        .expect("video track");
    assert_eq!(video["codec"], "av01");
    assert_eq!(video["width"], 160);
    assert_eq!(video["height"], 90);
    assert_eq!(video["sample_count"], 6);
    assert_eq!(video["keyframe_count"], 1);
    assert_eq!(video["duration_ms"], 200);

    let audio = tracks
        .iter()
        .find(|t| t["kind"] == "audio")
        .expect("audio track");
    assert_eq!(audio["codec"], "Opus");
    assert_eq!(audio["sample_count"], 6);
    assert_eq!(audio["audio_sample_rate"], 48_000);
    assert_eq!(audio["audio_channels"], 2);
}

#[test]
fn c_abi_export_supports_video_only_and_default_params() {
    let guard = TempFileGuard::new("capstudio_ffi_video_only", "mp4");
    let path_c = CString::new(guard.path().to_str().expect("utf-8 temp path")).unwrap();
    let params_c = CString::new(
        json!({
            "width": 64,
            "height": 64,
            "fps": 24,
            "frame_count": 4,
            "include_audio": false
        })
        .to_string(),
    )
    .unwrap();

    let export_resp: Value = unsafe {
        serde_json::from_str(&take_c_string(capstudio_export_sample_mp4_json(
            path_c.as_ptr(),
            params_c.as_ptr(),
        )))
        .unwrap()
    };
    assert_eq!(export_resp["ok"], true);
    assert!(export_resp["audio_codec"].is_null());

    let probe_resp: Value = unsafe {
        serde_json::from_str(&take_c_string(capstudio_probe_mp4_json(path_c.as_ptr()))).unwrap()
    };
    assert_eq!(probe_resp["ok"], true);
    assert_eq!(probe_resp["frame_count"], 4);
    assert_eq!(probe_resp["codec"], "av01");
    assert!(probe_resp["audio_codec"].is_null());
    assert_eq!(probe_resp["tracks"].as_array().unwrap().len(), 1);
}

#[test]
fn c_abi_media_rejects_null_pointers_path_traversal_and_invalid_inputs() {
    unsafe {
        let empty_params = CString::new("{}").unwrap();
        let valid_guard = TempFileGuard::new("capstudio_ffi_invalid", "mp4");
        let valid_path_c = CString::new(valid_guard.path().to_str().unwrap()).unwrap();

        // 1. Null pointers return deterministic error JSON.
        let null_out: Value = serde_json::from_str(&take_c_string(
            capstudio_export_sample_mp4_json(ptr::null(), empty_params.as_ptr()),
        ))
        .unwrap();
        assert_eq!(null_out["ok"], false);
        assert!(null_out["error"].as_str().unwrap().contains("null output_path"));

        let null_params: Value = serde_json::from_str(&take_c_string(
            capstudio_export_sample_mp4_json(valid_path_c.as_ptr(), ptr::null()),
        ))
        .unwrap();
        assert_eq!(null_params["ok"], false);
        assert!(null_params["error"].as_str().unwrap().contains("null params_json"));

        let null_probe: Value =
            serde_json::from_str(&take_c_string(capstudio_probe_mp4_json(ptr::null()))).unwrap();
        assert_eq!(null_probe["ok"], false);
        assert!(null_probe["error"].as_str().unwrap().contains("null input_path"));

        // 2. Path traversal and non-.mp4 paths are rejected on both export and probe.
        for bad_path in [
            "",
            "   ",
            "../escape.mp4",
            "nested/../../escape.mp4",
            "nested\\..\\escape.mp4",
            "not_an_mp4.txt",
            ".mp4",
        ] {
            let bad_c = CString::new(bad_path).unwrap();
            let exp_err: Value = serde_json::from_str(&take_c_string(
                capstudio_export_sample_mp4_json(bad_c.as_ptr(), empty_params.as_ptr()),
            ))
            .unwrap();
            assert_eq!(exp_err["ok"], false, "export should reject {bad_path:?}");

            let probe_err: Value =
                serde_json::from_str(&take_c_string(capstudio_probe_mp4_json(bad_c.as_ptr())))
                    .unwrap();
            assert_eq!(probe_err["ok"], false, "probe should reject {bad_path:?}");
        }

        // 3. Probing a non-existent .mp4 fails cleanly.
        let missing_probe: Value = serde_json::from_str(&take_c_string(capstudio_probe_mp4_json(
            valid_path_c.as_ptr(),
        )))
        .unwrap();
        assert_eq!(missing_probe["ok"], false);
        assert!(missing_probe["error"].as_str().unwrap().contains("does not exist"));

        // 4. Probing a corrupt .mp4 fails cleanly.
        fs::write(valid_guard.path(), b"not-a-valid-mp4-container-payload").unwrap();
        let corrupt_probe: Value = serde_json::from_str(&take_c_string(capstudio_probe_mp4_json(
            valid_path_c.as_ptr(),
        )))
        .unwrap();
        assert_eq!(corrupt_probe["ok"], false);
        assert!(corrupt_probe["error"].as_str().unwrap().contains("mp4 probe failed"));

        // 5. Invalid render parameters (odd width, zero fps, malformed JSON, mobile 4K budget).
        for bad_json in [
            "{malformed",
            r#"{"width": 161, "height": 90}"#,
            r#"{"width": 160, "height": 90, "fps": 0}"#,
            r#"{"width": 160, "height": 90, "frame_count": 0}"#,
            r#"{"width": 3840, "height": 2160, "frame_count": 1, "surface_tier": "mobile_low_ram"}"#,
        ] {
            let bad_json_c = CString::new(bad_json).unwrap();
            let resp: Value = serde_json::from_str(&take_c_string(
                capstudio_export_sample_mp4_json(valid_path_c.as_ptr(), bad_json_c.as_ptr()),
            ))
            .unwrap();
            assert_eq!(resp["ok"], false, "export should reject params: {bad_json}");
        }
    }
}
