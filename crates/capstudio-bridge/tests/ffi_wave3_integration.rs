// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end C-ABI integration tests for Milestone 6 Wave 3 Item 3:
//! - Live RGBA8 preview pixel-buffer rendering (`capstudio_render_frame_rgba`)
//! - Real `symphonia` multi-resolution waveform extraction (`capstudio_extract_waveform_peaks_json`)
//! - Async background MP4 export jobs (`start` / `poll` / `cancel`)
//! - Zero-copy Flutter `SurfaceProducer` / external GPU texture lifecycle C-ABI hooks

use std::f32::consts::TAU;
use std::ffi::{CStr, CString};
use std::fs;
use std::os::raw::c_char;
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::ffi_export_jobs::{
    capstudio_export_job_cancel, capstudio_export_job_poll, capstudio_export_job_start,
};
use capstudio_bridge::ffi_media::capstudio_probe_mp4_json;
use capstudio_bridge::ffi_preview::{
    RENDER_ERR_BUFFER_TOO_SMALL, RENDER_ERR_INVALID_DIMENSIONS, RENDER_ERR_INVALID_SCENE_JSON,
    RENDER_ERR_NULL_BUFFER, capstudio_extract_waveform_peaks_json, capstudio_render_frame_rgba,
};
use capstudio_bridge::surface_lifecycle::{
    SurfacePixelFormat, SurfaceProducerRegistry, SurfaceState, capstudio_surface_present_rgba,
    capstudio_surface_register, capstudio_surface_release, capstudio_surface_resize,
};
use capstudio_bridge::BridgeError;
use serde_json::{Value, json};

static NEXT_TEMP_SEQ: AtomicU64 = AtomicU64::new(1);

struct TempFileGuard(PathBuf);

impl TempFileGuard {
    fn new(prefix: &str, ext: &str) -> Self {
        let seq = NEXT_TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        Self(std::env::temp_dir().join(format!("{prefix}_{pid}_{seq}.{ext}")))
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
        let _ = fs::remove_file(self.0.with_extension("mp4.tmp"));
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

fn write_test_sine_wav(path: &Path, sample_rate: u32, channels: u16, frames: usize, amp: f32) {
    let bits_per_sample: u16 = 16;
    let byte_rate = sample_rate * u32::from(channels) * u32::from(bits_per_sample / 8);
    let block_align = channels * (bits_per_sample / 8);
    let data_bytes = (frames * usize::from(block_align)) as u32;
    let riff_size = 36 + data_bytes;

    let mut wav = Vec::with_capacity((44 + data_bytes) as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&riff_size.to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16_u32.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&channels.to_le_bytes());
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&byte_rate.to_le_bytes());
    wav.extend_from_slice(&block_align.to_le_bytes());
    wav.extend_from_slice(&bits_per_sample.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());

    for n in 0..frames {
        let s = (TAU * 440.0 * n as f32 / sample_rate as f32).sin() * amp;
        let pcm_i16 = (s.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16;
        for _ in 0..channels {
            wav.extend_from_slice(&pcm_i16.to_le_bytes());
        }
    }
    fs::write(path, wav).expect("write test WAV file");
}

#[test]
fn c_abi_render_frame_rgba_outputs_real_pixels_and_enforces_bounds_guards() {
    let (w, h) = (64_u32, 36_u32);
    let expected_len = (w * h * 4) as usize;
    let mut frame_t0 = vec![0_u8; expected_len];
    let mut frame_t1 = vec![0_u8; expected_len];

    let written_0 = unsafe {
        capstudio_render_frame_rgba(w, h, 0, ptr::null(), frame_t0.as_mut_ptr(), frame_t0.len())
    };
    assert_eq!(written_0, expected_len as i64);
    assert!(frame_t0.iter().any(|&b| b != 0), "frame must contain rendered pixels");

    let written_1 = unsafe {
        capstudio_render_frame_rgba(w, h, 1_800, ptr::null(), frame_t1.as_mut_ptr(), frame_t1.len())
    };
    assert_eq!(written_1, expected_len as i64);
    assert_ne!(frame_t0, frame_t1, "different timestamps must animate preview pixels");

    // Custom JSON scene spec with solid green background and no extra layers.
    let custom_scene = CString::new(
        json!({
            "background_rgba": [0.0, 1.0, 0.0, 1.0],
            "layers": []
        })
        .to_string(),
    )
    .unwrap();
    let mut custom_buf = vec![0_u8; expected_len];
    let written_custom = unsafe {
        capstudio_render_frame_rgba(
            w,
            h,
            500,
            custom_scene.as_ptr(),
            custom_buf.as_mut_ptr(),
            custom_buf.len(),
        )
    };
    assert_eq!(written_custom, expected_len as i64);
    assert_eq!(&custom_buf[0..4], &[0, 255, 0, 255]);

    // Bounds & safety guards.
    unsafe {
        assert_eq!(
            capstudio_render_frame_rgba(w, h, 0, ptr::null(), ptr::null_mut(), expected_len),
            RENDER_ERR_NULL_BUFFER
        );
        assert_eq!(
            capstudio_render_frame_rgba(0, h, 0, ptr::null(), custom_buf.as_mut_ptr(), expected_len),
            RENDER_ERR_INVALID_DIMENSIONS
        );
        assert_eq!(
            capstudio_render_frame_rgba(w, 0, 0, ptr::null(), custom_buf.as_mut_ptr(), expected_len),
            RENDER_ERR_INVALID_DIMENSIONS
        );
        assert_eq!(
            capstudio_render_frame_rgba(
                w,
                h,
                0,
                ptr::null(),
                custom_buf.as_mut_ptr(),
                expected_len - 1
            ),
            RENDER_ERR_BUFFER_TOO_SMALL
        );
        let bad_json = CString::new("{not_valid_json").unwrap();
        assert_eq!(
            capstudio_render_frame_rgba(
                w,
                h,
                0,
                bad_json.as_ptr(),
                custom_buf.as_mut_ptr(),
                expected_len
            ),
            RENDER_ERR_INVALID_SCENE_JSON
        );
    }
}

#[test]
fn c_abi_extract_waveform_peaks_decodes_real_wav_and_blocks_traversal() {
    let wav_guard = TempFileGuard::new("capstudio_wave_test", "wav");
    write_test_sine_wav(wav_guard.path(), 48_000, 2, 12_000, 0.8);

    let path_c = CString::new(wav_guard.path().to_str().unwrap()).unwrap();
    let resp: Value = unsafe {
        serde_json::from_str(&take_c_string(capstudio_extract_waveform_peaks_json(
            path_c.as_ptr(),
            32,
        )))
        .expect("valid waveform json")
    };

    assert_eq!(resp["ok"], true, "waveform extraction failed: {resp}");
    assert_eq!(resp["sample_rate"], 48_000);
    assert_eq!(resp["channels"], 2);
    assert_eq!(resp["frame_count"], 12_000);
    assert_eq!(resp["bucket_count"], 32);

    let peaks = resp["peaks"].as_array().expect("peaks array");
    assert_eq!(peaks.len(), 32);
    for peak in peaks {
        let min_v = peak["min"].as_f64().unwrap();
        let max_v = peak["max"].as_f64().unwrap();
        let rms_v = peak["rms"].as_f64().unwrap();
        assert!((-1.0..=-0.5).contains(&min_v), "unexpected min {min_v}");
        assert!((0.5..=1.0).contains(&max_v), "unexpected max {max_v}");
        assert!((0.2..=1.0).contains(&rms_v), "unexpected rms {rms_v}");
    }

    let levels = resp["levels"].as_array().expect("multi-res levels");
    assert_eq!(levels.len(), 3);
    assert_eq!(levels[0]["bucket_count"], 32);
    assert_eq!(levels[1]["bucket_count"], 16);
    assert_eq!(levels[2]["bucket_count"], 8);

    // Negative guards: null pointer, zero buckets, and path traversal.
    let null_resp: Value = unsafe {
        serde_json::from_str(&take_c_string(capstudio_extract_waveform_peaks_json(
            ptr::null(),
            32,
        )))
        .unwrap()
    };
    assert_eq!(null_resp["ok"], false);

    let zero_bucket_resp: Value = unsafe {
        serde_json::from_str(&take_c_string(capstudio_extract_waveform_peaks_json(
            path_c.as_ptr(),
            0,
        )))
        .unwrap()
    };
    assert_eq!(zero_bucket_resp["ok"], false);

    let traversal_c = CString::new("../secret.wav").unwrap();
    let traversal_resp: Value = unsafe {
        serde_json::from_str(&take_c_string(capstudio_extract_waveform_peaks_json(
            traversal_c.as_ptr(),
            16,
        )))
        .unwrap()
    };
    assert_eq!(traversal_resp["ok"], false);
}

#[test]
fn c_abi_async_export_job_completes_and_supports_clean_cancellation() {
    // 1. Start -> Poll -> Completed + MP4 probe verification.
    let out_guard = TempFileGuard::new("capstudio_async_done", "mp4");
    let req_c = CString::new(
        json!({
            "output_path": out_guard.path().to_str().unwrap(),
            "width": 160,
            "height": 90,
            "fps": 30,
            "frame_count": 6,
            "include_audio": true,
            "verify_parity": true
        })
        .to_string(),
    )
    .unwrap();

    let start_resp: Value = unsafe {
        serde_json::from_str(&take_c_string(capstudio_export_job_start(req_c.as_ptr()))).unwrap()
    };
    assert_eq!(start_resp["ok"], true, "start failed: {start_resp}");
    let job_id = start_resp["job_id"].as_u64().expect("job_id");

    let deadline = Instant::now() + Duration::from_secs(15);
    let final_status = loop {
        let poll: Value = unsafe {
            serde_json::from_str(&take_c_string(capstudio_export_job_poll(job_id))).unwrap()
        };
        assert_eq!(poll["ok"], true);
        let state = poll["state"].as_str().unwrap();
        if matches!(state, "completed" | "failed" | "cancelled") {
            break poll;
        }
        assert!(Instant::now() < deadline, "timed out waiting for export job");
        thread::sleep(Duration::from_millis(10));
    };

    assert_eq!(final_status["state"], "completed", "status: {final_status}");
    assert_eq!(final_status["progress_pct"], 100);
    assert!(final_status["file_size_bytes"].as_u64().unwrap_or(0) > 0);
    assert!(final_status["error"].is_null());

    let out_path_c = CString::new(out_guard.path().to_str().unwrap()).unwrap();
    let probe: Value = unsafe {
        serde_json::from_str(&take_c_string(capstudio_probe_mp4_json(out_path_c.as_ptr())))
            .unwrap()
    };
    assert_eq!(probe["ok"], true);
    assert_eq!(probe["frame_count"], 6);
    assert_eq!(probe["codec"], "av01");

    // 2. Start -> Cancel -> Cancelled on a larger multi-frame export.
    let cancel_guard = TempFileGuard::new("capstudio_async_cancel", "mp4");
    let cancel_req_c = CString::new(
        json!({
            "output_path": cancel_guard.path().to_str().unwrap(),
            "width": 320,
            "height": 180,
            "fps": 30,
            "frame_count": 300,
            "include_audio": true,
            "verify_parity": true
        })
        .to_string(),
    )
    .unwrap();

    let cancel_start: Value = unsafe {
        serde_json::from_str(&take_c_string(capstudio_export_job_start(
            cancel_req_c.as_ptr(),
        )))
        .unwrap()
    };
    assert_eq!(cancel_start["ok"], true);
    let cancel_job_id = cancel_start["job_id"].as_u64().unwrap();

    let cancel_ack: Value = unsafe {
        serde_json::from_str(&take_c_string(capstudio_export_job_cancel(cancel_job_id))).unwrap()
    };
    assert_eq!(cancel_ack["ok"], true);

    let cancel_deadline = Instant::now() + Duration::from_secs(10);
    let cancelled_status = loop {
        let poll: Value = unsafe {
            serde_json::from_str(&take_c_string(capstudio_export_job_poll(cancel_job_id))).unwrap()
        };
        assert_eq!(poll["ok"], true);
        let state = poll["state"].as_str().unwrap();
        if matches!(state, "completed" | "failed" | "cancelled") {
            break poll;
        }
        assert!(Instant::now() < cancel_deadline, "timed out waiting for cancellation");
        thread::sleep(Duration::from_millis(5));
    };
    assert_eq!(cancelled_status["state"], "cancelled", "status: {cancelled_status}");
    assert!(cancelled_status["error"].is_null());

    // 3. Unknown job id returns error cleanly.
    let unknown_poll: Value = unsafe {
        serde_json::from_str(&take_c_string(capstudio_export_job_poll(999_999))).unwrap()
    };
    assert_eq!(unknown_poll["ok"], false);
}

#[test]
fn surface_texture_lifecycle_rust_api_and_c_abi_enforce_zero_copy_transitions() {
    // Rust SurfaceProducerRegistry zero-copy external texture API.
    let mut reg = SurfaceProducerRegistry::new();
    let desc = reg
        .register_texture(42, 32, 18, SurfacePixelFormat::Rgba8UnormSrgb)
        .expect("register_texture");
    assert_eq!(desc.state, SurfaceState::Active);

    let frame = vec![0xAA_u8; 32 * 18 * 4];
    let presented = reg
        .present_frame_rgba(desc.surface_id, &frame, 120)
        .expect("present_frame_rgba");
    assert_eq!(presented.frames_presented, 1);

    let (stored_pixels, ts) = reg
        .latest_frame_rgba(desc.surface_id)
        .expect("latest_frame_rgba")
        .expect("frame present");
    assert_eq!(ts, 120);
    assert_eq!(stored_pixels.len(), frame.len());

    // Wrong buffer size rejected.
    assert!(matches!(
        reg.present_frame_rgba(desc.surface_id, &[0_u8; 8], 130),
        Err(BridgeError::InvalidBufferLength { .. })
    ));

    // Resize clears stale buffer; cleanup blocks presents; release frees buffer.
    let resized = reg.resize_texture(desc.surface_id, 64, 36).expect("resize_texture");
    assert_eq!((resized.width, resized.height), (64, 36));
    assert!(reg.latest_frame_rgba(desc.surface_id).unwrap().is_none());

    reg.on_surface_cleanup(desc.surface_id).expect("cleanup");
    assert!(matches!(
        reg.present_frame_rgba(desc.surface_id, &vec![0_u8; 64 * 36 * 4], 200),
        Err(BridgeError::InvalidSurfaceState { .. })
    ));

    let released = reg.release_texture(desc.surface_id).expect("release_texture");
    assert_eq!(released.state, SurfaceState::Destroyed);

    // C-ABI surface lifecycle roundtrip combined with capstudio_render_frame_rgba.
    let reg_resp: Value = unsafe {
        serde_json::from_str(&take_c_string(capstudio_surface_register(707, 40, 24, 0))).unwrap()
    };
    assert_eq!(reg_resp["ok"], true);
    let sid = reg_resp["surface"]["surface_id"].as_u64().unwrap();

    let mut rendered = vec![0_u8; 40 * 24 * 4];
    let bytes = unsafe {
        capstudio_render_frame_rgba(40, 24, 250, ptr::null(), rendered.as_mut_ptr(), rendered.len())
    };
    assert_eq!(bytes, (40 * 24 * 4) as i64);

    let pres_resp: Value = unsafe {
        serde_json::from_str(&take_c_string(capstudio_surface_present_rgba(
            sid,
            rendered.as_ptr(),
            rendered.len(),
            250,
        )))
        .unwrap()
    };
    assert_eq!(pres_resp["ok"], true);
    assert_eq!(pres_resp["surface"]["frames_presented"], 1);

    let resize_resp: Value = unsafe {
        serde_json::from_str(&take_c_string(capstudio_surface_resize(sid, 80, 48))).unwrap()
    };
    assert_eq!(resize_resp["ok"], true);
    assert_eq!(resize_resp["surface"]["width"], 80);
    assert_eq!(resize_resp["surface"]["height"], 48);

    let rel_resp: Value = unsafe {
        serde_json::from_str(&take_c_string(capstudio_surface_release(sid))).unwrap()
    };
    assert_eq!(rel_resp["ok"], true);
    assert_eq!(rel_resp["surface"]["state"], "Destroyed");

    // Post-release resize fails closed.
    let post_rel: Value = unsafe {
        serde_json::from_str(&take_c_string(capstudio_surface_resize(sid, 40, 24))).unwrap()
    };
    assert_eq!(post_rel["ok"], false);
}
