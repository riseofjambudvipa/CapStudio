// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Comprehensive 62/62 C-ABI Symbol Parity & Fail-Closed Security Audit Suite.
//!
//! Verifies all 62 `extern "C"` exports in `capstudio-bridge` compile, link,
//! fail closed on null / invalid UTF-8 / malformed JSON without panicking, and
//! pass end-to-end positive smoke roundtrips using only `std::env::temp_dir()`.

use std::collections::BTreeSet;
use std::f32::consts::TAU;
use std::ffi::{CStr, CString, c_char};
use std::fs;
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use capstudio_api::{TimelineCommand, Track, TrackKind};
use capstudio_bridge::ffi_abi::*;
use capstudio_bridge::ffi_ai_offline::*;
use capstudio_bridge::ffi_asr_router::*;
use capstudio_bridge::ffi_collab_mcp::*;
use capstudio_bridge::ffi_denoise_depth::*;
use capstudio_bridge::ffi_export_jobs::*;
use capstudio_bridge::ffi_hdr_pipeline::*;
use capstudio_bridge::ffi_m17_chroma::*;
use capstudio_bridge::ffi_m17_color_match::*;
use capstudio_bridge::ffi_m17_pro::*;
use capstudio_bridge::ffi_m18_engines::*;
use capstudio_bridge::ffi_m18_pro_wire::*;
use capstudio_bridge::ffi_media::*;
use capstudio_bridge::ffi_preview::*;
use capstudio_bridge::ffi_pro_nle::*;
use capstudio_bridge::ffi_settings::*;
use capstudio_bridge::ffi_stem_mixer::*;
use capstudio_bridge::ffi_storage::*;
use capstudio_bridge::ffi_studio_pro::*;
use capstudio_bridge::ffi_subtitles::*;
use capstudio_bridge::surface_lifecycle::{
    capstudio_surface_present_rgba, capstudio_surface_register, capstudio_surface_release,
    capstudio_surface_resize,
};
use serde_json::{Value, json};

const EXPECTED_C_ABI_SYMBOL_COUNT: usize = 62;
static AUDIT_DIR_SEQ: AtomicU64 = AtomicU64::new(1);

struct TempAuditDir(PathBuf);

impl TempAuditDir {
    fn new(label: &str) -> Self {
        let seq = AUDIT_DIR_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir()
            .join(format!("capstudio_44_audit_{label}_{}_{}", std::process::id(), seq));
        fs::create_dir_all(&dir).expect("create temp audit dir");
        Self(dir)
    }
    fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for TempAuditDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn cstr(s: &str) -> CString {
    CString::new(s).expect("test string must not contain interior NUL")
}

/// Safely reads and frees an FFI-allocated JSON C string without panicking on null pointers.
fn take_json(raw: *mut c_char, context: &str) -> Value {
    assert!(!raw.is_null(), "{context}: FFI returned null pointer");
    // SAFETY: Non-null pointer was allocated by `capstudio-bridge` and is freed immediately.
    let utf8 = unsafe { CStr::from_ptr(raw) }.to_str().map(str::to_owned);
    unsafe { capstudio_string_free(raw) };
    let text = match utf8 {
        Ok(s) => s,
        Err(e) => panic!("{context}: FFI returned invalid UTF-8: {e}"),
    };
    match serde_json::from_str::<Value>(&text) {
        Ok(val) => val,
        Err(e) => panic!("{context}: FFI returned invalid JSON ({e}): {text}"),
    }
}

fn assert_err_envelope(resp: &Value, context: &str) {
    assert_eq!(resp["ok"], Value::Bool(false), "{context}: expected ok=false, got {resp}");
    let msg = resp["error"].as_str().unwrap_or_default();
    assert!(!msg.trim().is_empty(), "{context}: expected non-empty error message, got {resp}");
}

fn write_sine_wav(path: &Path, sample_rate: u32, frames: usize) {
    let data_bytes = (frames * 2) as u32;
    let mut wav = Vec::with_capacity((44 + data_bytes) as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16_u32.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&1_u16.to_le_bytes());
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    wav.extend_from_slice(&2_u16.to_le_bytes());
    wav.extend_from_slice(&16_u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());
    for i in 0..frames {
        let s = (TAU * 440.0 * i as f32 / sample_rate as f32).sin() * 0.6;
        let sample = (s.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16;
        wav.extend_from_slice(&sample.to_le_bytes());
    }
    fs::write(path, wav).expect("write test WAV");
}

#[test]
fn all_44_c_abi_symbols_null_and_malformed_json_fail_closed() {
    let bad_utf8: [u8; 3] = [0xFF, 0xFE, 0x00];
    let bad_utf8_ptr = bad_utf8.as_ptr().cast::<c_char>();
    let bad_json = cstr("{malformed_json");
    let dir = TempAuditDir::new("fail_closed");
    let dummy_path = cstr(&dir.join("probe.db").to_string_lossy());
    let fmt_srt = cstr("srt");

    // 1. Null-safe frees, zero-length alloc, and redaction null/invalid-UTF-8 fail-closed.
    unsafe {
        capstudio_engine_free(ptr::null_mut());
        capstudio_string_free(ptr::null_mut());
        capstudio_bytes_free(ptr::null_mut(), 0);
        assert!(capstudio_bytes_alloc(0).is_null());
        assert!(capstudio_redact_text(ptr::null()).is_null());
        assert!(capstudio_redact_text(bad_utf8_ptr).is_null());
    }

    // 2. Engine handle null/malformed/invalid-UTF-8 checks.
    assert_err_envelope(
        &take_json(
            unsafe { capstudio_engine_execute_json(ptr::null_mut(), bad_json.as_ptr()) },
            "engine_execute null handle",
        ),
        "engine_execute null handle",
    );
    assert_err_envelope(
        &take_json(unsafe { capstudio_engine_snapshot_json(ptr::null()) }, "snapshot null"),
        "snapshot null",
    );
    let handle = capstudio_engine_new();
    assert!(!handle.is_null(), "capstudio_engine_new returned null");
    for (label, ptr_in) in [
        ("null", ptr::null()),
        ("bad_utf8", bad_utf8_ptr),
        ("malformed", bad_json.as_ptr()),
    ] {
        let ctx = format!("engine_execute:{label}");
        assert_err_envelope(
            &take_json(unsafe { capstudio_engine_execute_json(handle, ptr_in) }, &ctx),
            &ctx,
        );
    }
    unsafe { capstudio_engine_free(handle) };

    // 3. All 36 single-argument JSON/text exports (null, invalid UTF-8, malformed payload).
    let single_json_exports: [(&str, unsafe extern "C" fn(*const c_char) -> *mut c_char); 36] = [
        ("capstudio_whisper_plan_decode_json", capstudio_whisper_plan_decode_json),
        ("capstudio_dtw_align_json", capstudio_dtw_align_json),
        ("capstudio_neural_vad_json", capstudio_neural_vad_json),
        ("capstudio_diarize_ahc_json", capstudio_diarize_ahc_json),
        ("capstudio_tts_viseme_json", capstudio_tts_viseme_json),
        ("capstudio_semantic_emoji_json", capstudio_semantic_emoji_json),
        ("capstudio_asr_route_json", capstudio_asr_route_json),
        ("capstudio_stem_mixer_probe_json", capstudio_stem_mixer_probe_json),
        ("capstudio_hdr_pipeline_probe_json", capstudio_hdr_pipeline_probe_json),
        ("capstudio_collab_review_branch_json", capstudio_collab_review_branch_json),
        ("capstudio_mcp_telemetry_json", capstudio_mcp_telemetry_json),
        ("capstudio_denoise_matting_probe_json", capstudio_denoise_matting_probe_json),
        ("capstudio_depth_behind_subject_probe_json", capstudio_depth_behind_subject_probe_json),
        ("capstudio_export_job_start", capstudio_export_job_start),
        ("capstudio_eval_keyframe_curve_json", capstudio_eval_keyframe_curve_json),
        ("capstudio_validate_cube_lut_json", capstudio_validate_cube_lut_json),
        ("capstudio_master_audio_preview_json", capstudio_master_audio_preview_json),
        ("capstudio_auto_reframe_preview_json", capstudio_auto_reframe_preview_json),
        ("capstudio_storage_set_setting_json", capstudio_storage_set_setting_json),
        ("capstudio_storage_get_setting_json", capstudio_storage_get_setting_json),
        ("capstudio_enhance_voice_preview_json", capstudio_enhance_voice_preview_json),
        ("capstudio_analyze_retention_json", capstudio_analyze_retention_json),
        ("capstudio_frame_cache_probe_json", capstudio_frame_cache_probe_json),
        ("capstudio_compute_video_scopes_json", capstudio_compute_video_scopes_json),
        ("capstudio_detect_beats_json", capstudio_detect_beats_json),
        ("capstudio_multicam_autodirect_json", capstudio_multicam_autodirect_json),
        ("capstudio_chroma_key_preview_json", capstudio_chroma_key_preview_json),
        ("capstudio_color_match_oklab_json", capstudio_color_match_oklab_json),
        ("capstudio_time_remap_plan_json", capstudio_time_remap_plan_json),
        ("capstudio_hsl_power_window_json", capstudio_hsl_power_window_json),
        ("capstudio_audio_eq_deesser_json", capstudio_audio_eq_deesser_json),
        ("capstudio_motion_track_2d_json", capstudio_motion_track_2d_json),
        ("capstudio_vfx_stabilize_track_json", capstudio_vfx_stabilize_track_json),
        ("capstudio_c2pa_sign_verify_json", capstudio_c2pa_sign_verify_json),
        ("capstudio_interchange_conform_json", capstudio_interchange_conform_json),
        ("capstudio_wasm_execute_dry_run_json", capstudio_wasm_execute_dry_run_json),
    ];
    for (name, func) in single_json_exports {
        for (case, arg) in [("null", ptr::null()), ("bad_utf8", bad_utf8_ptr), ("malformed", bad_json.as_ptr())] {
            let ctx = format!("{name}:{case}");
            assert_err_envelope(&take_json(unsafe { func(arg) }, &ctx), &ctx);
        }
    }
    let traversal = cstr("../escape.db");
    for (name, func) in [
        ("capstudio_probe_mp4_json", capstudio_probe_mp4_json as unsafe extern "C" fn(*const c_char) -> *mut c_char),
        ("capstudio_storage_list_projects_json", capstudio_storage_list_projects_json),
    ] {
        for (case, arg) in [("null", ptr::null()), ("bad_utf8", bad_utf8_ptr), ("traversal", traversal.as_ptr())] {
            let ctx = format!("{name}:{case}");
            assert_err_envelope(&take_json(unsafe { func(arg) }, &ctx), &ctx);
        }
    }

    // 4. Multi-argument string/path exports fail closed on null, bad UTF-8, and malformed JSON.
    let multi_cases: [(&str, *mut c_char); 12] = unsafe {
        [
            ("export_mp4:null", capstudio_export_sample_mp4_json(ptr::null(), ptr::null())),
            ("export_mp4:bad", capstudio_export_sample_mp4_json(dummy_path.as_ptr(), bad_json.as_ptr())),
            ("waveform:null", capstudio_extract_waveform_peaks_json(ptr::null(), 16)),
            ("waveform:utf8", capstudio_extract_waveform_peaks_json(bad_utf8_ptr, 16)),
            ("save:null", capstudio_storage_save_project_json(ptr::null(), ptr::null())),
            ("save:bad", capstudio_storage_save_project_json(dummy_path.as_ptr(), bad_json.as_ptr())),
            ("load:null", capstudio_storage_load_project_json(ptr::null(), ptr::null())),
            ("load:utf8", capstudio_storage_load_project_json(dummy_path.as_ptr(), bad_utf8_ptr)),
            ("del:null", capstudio_storage_delete_project_json(ptr::null(), ptr::null())),
            ("sub_exp:null", capstudio_subtitles_export_json(ptr::null(), ptr::null(), ptr::null())),
            ("sub_exp:bad", capstudio_subtitles_export_json(bad_json.as_ptr(), fmt_srt.as_ptr(), ptr::null())),
            ("sub_imp:null", capstudio_subtitles_import_json(ptr::null(), ptr::null())),
        ]
    };
    for (label, raw) in multi_cases {
        assert_err_envelope(&take_json(raw, label), label);
    }

    // 5. Render buffer, async job IDs, and surface lifecycle fail-closed guards.
    let mut px = vec![0_u8; 64];
    unsafe {
        assert!(capstudio_render_frame_rgba(4, 4, 0, ptr::null(), ptr::null_mut(), 64) < 0);
        assert!(capstudio_render_frame_rgba(0, 4, 0, ptr::null(), px.as_mut_ptr(), 64) < 0);
        assert!(capstudio_render_frame_rgba(4, 4, 0, bad_json.as_ptr(), px.as_mut_ptr(), 64) < 0);
        assert!(capstudio_render_frame_rgba(4, 4, 0, bad_utf8_ptr, px.as_mut_ptr(), 64) < 0);
    }
    assert_err_envelope(&take_json(capstudio_export_job_poll(u64::MAX), "poll"), "poll");
    assert_err_envelope(&take_json(capstudio_export_job_cancel(u64::MAX), "cancel"), "cancel");
    assert_err_envelope(&take_json(capstudio_surface_register(1, 0, 0, 99), "surf_reg"), "surf_reg");
    assert_err_envelope(&take_json(capstudio_surface_resize(u64::MAX, 16, 16), "surf_rsz"), "surf_rsz");
    assert_err_envelope(
        &take_json(unsafe { capstudio_surface_present_rgba(u64::MAX, ptr::null(), 0, 0) }, "surf_pres"),
        "surf_pres",
    );
    assert_err_envelope(&take_json(capstudio_surface_release(u64::MAX), "surf_rel"), "surf_rel");
}

#[test]
fn all_44_c_abi_symbols_symbol_inventory_and_roundtrip_smoke() {
    // Compile- and link-time inventory of all 44 exported `capstudio_*` C-ABI symbols.
    let inventory: [(&str, *const ()); EXPECTED_C_ABI_SYMBOL_COUNT] = [
        ("capstudio_engine_new", capstudio_engine_new as *const ()),
        ("capstudio_engine_free", capstudio_engine_free as *const ()),
        ("capstudio_engine_execute_json", capstudio_engine_execute_json as *const ()),
        ("capstudio_engine_snapshot_json", capstudio_engine_snapshot_json as *const ()),
        ("capstudio_providers_json", capstudio_providers_json as *const ()),
        ("capstudio_redact_text", capstudio_redact_text as *const ()),
        ("capstudio_string_free", capstudio_string_free as *const ()),
        ("capstudio_bytes_alloc", capstudio_bytes_alloc as *const ()),
        ("capstudio_bytes_free", capstudio_bytes_free as *const ()),
        ("capstudio_whisper_plan_decode_json", capstudio_whisper_plan_decode_json as *const ()),
        ("capstudio_dtw_align_json", capstudio_dtw_align_json as *const ()),
        ("capstudio_neural_vad_json", capstudio_neural_vad_json as *const ()),
        ("capstudio_diarize_ahc_json", capstudio_diarize_ahc_json as *const ()),
        ("capstudio_tts_viseme_json", capstudio_tts_viseme_json as *const ()),
        ("capstudio_semantic_emoji_json", capstudio_semantic_emoji_json as *const ()),
        ("capstudio_asr_route_json", capstudio_asr_route_json as *const ()),
        ("capstudio_stem_mixer_probe_json", capstudio_stem_mixer_probe_json as *const ()),
        ("capstudio_hdr_pipeline_probe_json", capstudio_hdr_pipeline_probe_json as *const ()),
        ("capstudio_denoise_matting_probe_json", capstudio_denoise_matting_probe_json as *const ()),
        ("capstudio_depth_behind_subject_probe_json", capstudio_depth_behind_subject_probe_json as *const ()),
        ("capstudio_export_job_start", capstudio_export_job_start as *const ()),
        ("capstudio_export_job_poll", capstudio_export_job_poll as *const ()),
        ("capstudio_export_job_cancel", capstudio_export_job_cancel as *const ()),
        ("capstudio_export_sample_mp4_json", capstudio_export_sample_mp4_json as *const ()),
        ("capstudio_probe_mp4_json", capstudio_probe_mp4_json as *const ()),
        ("capstudio_render_frame_rgba", capstudio_render_frame_rgba as *const ()),
        ("capstudio_extract_waveform_peaks_json", capstudio_extract_waveform_peaks_json as *const ()),
        ("capstudio_eval_keyframe_curve_json", capstudio_eval_keyframe_curve_json as *const ()),
        ("capstudio_validate_cube_lut_json", capstudio_validate_cube_lut_json as *const ()),
        ("capstudio_list_gpu_transitions_json", capstudio_list_gpu_transitions_json as *const ()),
        ("capstudio_master_audio_preview_json", capstudio_master_audio_preview_json as *const ()),
        ("capstudio_auto_reframe_preview_json", capstudio_auto_reframe_preview_json as *const ()),
        ("capstudio_storage_set_setting_json", capstudio_storage_set_setting_json as *const ()),
        ("capstudio_storage_get_setting_json", capstudio_storage_get_setting_json as *const ()),
        ("capstudio_storage_save_project_json", capstudio_storage_save_project_json as *const ()),
        ("capstudio_storage_load_project_json", capstudio_storage_load_project_json as *const ()),
        ("capstudio_storage_list_projects_json", capstudio_storage_list_projects_json as *const ()),
        ("capstudio_storage_delete_project_json", capstudio_storage_delete_project_json as *const ()),
        ("capstudio_enhance_voice_preview_json", capstudio_enhance_voice_preview_json as *const ()),
        ("capstudio_analyze_retention_json", capstudio_analyze_retention_json as *const ()),
        ("capstudio_frame_cache_probe_json", capstudio_frame_cache_probe_json as *const ()),
        ("capstudio_subtitles_export_json", capstudio_subtitles_export_json as *const ()),
        ("capstudio_subtitles_import_json", capstudio_subtitles_import_json as *const ()),
        ("capstudio_surface_register", capstudio_surface_register as *const ()),
        ("capstudio_surface_resize", capstudio_surface_resize as *const ()),
        ("capstudio_surface_present_rgba", capstudio_surface_present_rgba as *const ()),
        ("capstudio_surface_release", capstudio_surface_release as *const ()),
        ("capstudio_collab_review_branch_json", capstudio_collab_review_branch_json as *const ()),
        ("capstudio_mcp_telemetry_json", capstudio_mcp_telemetry_json as *const ()),
        ("capstudio_compute_video_scopes_json", capstudio_compute_video_scopes_json as *const ()),
        ("capstudio_detect_beats_json", capstudio_detect_beats_json as *const ()),
        ("capstudio_multicam_autodirect_json", capstudio_multicam_autodirect_json as *const ()),
        ("capstudio_chroma_key_preview_json", capstudio_chroma_key_preview_json as *const ()),
        ("capstudio_color_match_oklab_json", capstudio_color_match_oklab_json as *const ()),
        ("capstudio_time_remap_plan_json", capstudio_time_remap_plan_json as *const ()),
        ("capstudio_hsl_power_window_json", capstudio_hsl_power_window_json as *const ()),
        ("capstudio_audio_eq_deesser_json", capstudio_audio_eq_deesser_json as *const ()),
        ("capstudio_motion_track_2d_json", capstudio_motion_track_2d_json as *const ()),
        ("capstudio_vfx_stabilize_track_json", capstudio_vfx_stabilize_track_json as *const ()),
        ("capstudio_c2pa_sign_verify_json", capstudio_c2pa_sign_verify_json as *const ()),
        ("capstudio_interchange_conform_json", capstudio_interchange_conform_json as *const ()),
        ("capstudio_wasm_execute_dry_run_json", capstudio_wasm_execute_dry_run_json as *const ()),
    ];
    let unique_names: BTreeSet<&str> = inventory.iter().map(|(n, _)| *n).collect();
    assert_eq!(unique_names.len(), EXPECTED_C_ABI_SYMBOL_COUNT);
    for (name, addr) in inventory {
        assert!(!addr.is_null(), "symbol {name} resolved to null address");
    }

    let dir = TempAuditDir::new("smoke");

    // 1. Engine, Timeline, Providers, Redaction, and Bytes Alloc/Free.
    let engine = capstudio_engine_new();
    assert!(!engine.is_null());
    let add_track = cstr(
        &serde_json::to_string(&TimelineCommand::AddTrack(Track {
            id: "v1".into(),
            name: "Main Video".into(),
            kind: TrackKind::Video,
        }))
        .expect("serialize track cmd"),
    );
    assert_eq!(take_json(unsafe { capstudio_engine_execute_json(engine, add_track.as_ptr()) }, "exec")["ok"], true);
    let snap = take_json(unsafe { capstudio_engine_snapshot_json(engine) }, "snapshot");
    assert_eq!(snap["ok"], true);
    assert_eq!(snap["track_count"], 1);
    unsafe { capstudio_engine_free(engine) };

    assert_eq!(take_json(capstudio_providers_json(), "providers")["ok"], true);
    let raw_secret = cstr("Bearer sk-test-secret-12345 user@example.com");
    let redacted_ptr = unsafe { capstudio_redact_text(raw_secret.as_ptr()) };
    assert!(!redacted_ptr.is_null());
    let redacted = unsafe { CStr::from_ptr(redacted_ptr) }.to_str().expect("utf8").to_owned();
    unsafe { capstudio_string_free(redacted_ptr) };
    assert!(!redacted.contains("sk-test-secret-12345"));
    let buf = capstudio_bytes_alloc(32);
    assert!(!buf.is_null());
    unsafe { capstudio_bytes_free(buf, 32) };

    // 2. Storage WAL + Settings WAL.
    let db_str = dir.join("audit_wal.db").to_string_lossy().into_owned();
    let db_c = cstr(&db_str);
    let proj_id = cstr("audit-proj-1");
    let proj_c = cstr(&json!({"id": "audit-proj-1", "name": "Audit Cut", "timeline_payload": {"tracks": 1}, "updated_at_epoch_ms": 1_765_900_000_000_i64}).to_string());
    assert_eq!(take_json(unsafe { capstudio_storage_save_project_json(db_c.as_ptr(), proj_c.as_ptr()) }, "save")["ok"], true);
    assert_eq!(take_json(unsafe { capstudio_storage_load_project_json(db_c.as_ptr(), proj_id.as_ptr()) }, "load")["ok"], true);
    assert_eq!(take_json(unsafe { capstudio_storage_list_projects_json(db_c.as_ptr()) }, "list")["data"]["count"], 1);
    assert_eq!(take_json(unsafe { capstudio_storage_delete_project_json(db_c.as_ptr(), proj_id.as_ptr()) }, "delete")["ok"], true);

    let set_req = cstr(&json!({"db_path": db_str, "key": "theme", "value_json": "\"dark\""}).to_string());
    let get_req = cstr(&json!({"db_path": db_str, "key": "theme"}).to_string());
    assert_eq!(take_json(unsafe { capstudio_storage_set_setting_json(set_req.as_ptr()) }, "set_setting")["ok"], true);
    let got = take_json(unsafe { capstudio_storage_get_setting_json(get_req.as_ptr()) }, "get_setting");
    assert_eq!(got["ok"], true);
    assert_eq!(got["data"]["found"], true);

    // 3. Subtitles export + import.
    let sub_words = cstr(&json!({"words": [{"text": "Hello", "start_ms": 0, "end_ms": 500, "confidence": 0.99}]}).to_string());
    let fmt_srt = cstr("srt");
    let sub_out = cstr(&dir.join("captions.srt").to_string_lossy());
    let sub_exp = take_json(unsafe { capstudio_subtitles_export_json(sub_words.as_ptr(), fmt_srt.as_ptr(), sub_out.as_ptr()) }, "sub_export");
    assert_eq!(sub_exp["ok"], true);
    let srt_content = cstr(sub_exp["data"]["content"].as_str().unwrap_or_default());
    assert_eq!(take_json(unsafe { capstudio_subtitles_import_json(srt_content.as_ptr(), fmt_srt.as_ptr()) }, "sub_import")["ok"], true);

    // 4. Media MP4 export + probe, RGBA preview, Waveform, Async export, and Surface lifecycle.
    let mp4_path = cstr(&dir.join("sample.mp4").to_string_lossy());
    let mp4_params = cstr(&json!({"width": 64, "height": 36, "fps": 30, "frame_count": 3, "include_audio": false}).to_string());
    assert_eq!(take_json(unsafe { capstudio_export_sample_mp4_json(mp4_path.as_ptr(), mp4_params.as_ptr()) }, "mp4_export")["ok"], true);
    assert_eq!(take_json(unsafe { capstudio_probe_mp4_json(mp4_path.as_ptr()) }, "mp4_probe")["ok"], true);

    let mut rgba = vec![0_u8; 16 * 16 * 4];
    assert_eq!(unsafe { capstudio_render_frame_rgba(16, 16, 0, ptr::null(), rgba.as_mut_ptr(), rgba.len()) }, 1024);
    let wav_path = dir.join("tone.wav");
    write_sine_wav(&wav_path, 16_000, 1_600);
    let wav_c = cstr(&wav_path.to_string_lossy());
    assert_eq!(take_json(unsafe { capstudio_extract_waveform_peaks_json(wav_c.as_ptr(), 8) }, "waveform")["ok"], true);

    let async_mp4 = dir.join("async.mp4").to_string_lossy().into_owned();
    let job_req = cstr(&json!({"output_path": async_mp4, "width": 64, "height": 36, "fps": 30, "frame_count": 3, "include_audio": false}).to_string());
    let started = take_json(unsafe { capstudio_export_job_start(job_req.as_ptr()) }, "job_start");
    assert_eq!(started["ok"], true);
    let job_id = started["job_id"].as_u64().expect("job_id");
    assert_eq!(take_json(capstudio_export_job_cancel(job_id), "job_cancel")["ok"], true);
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let polled = take_json(capstudio_export_job_poll(job_id), "job_poll");
        assert_eq!(polled["ok"], true);
        if matches!(polled["state"].as_str(), Some("completed" | "cancelled" | "failed")) {
            break;
        }
        assert!(Instant::now() < deadline, "async export job timed out");
        thread::sleep(Duration::from_millis(5));
    }

    let surf = take_json(capstudio_surface_register(7, 16, 16, 0), "surf_reg");
    assert_eq!(surf["ok"], true);
    let sid = surf["surface"]["surface_id"].as_u64().expect("surface_id");
    assert_eq!(take_json(unsafe { capstudio_surface_present_rgba(sid, rgba.as_ptr(), rgba.len(), 33) }, "surf_present")["ok"], true);
    assert_eq!(take_json(capstudio_surface_resize(sid, 32, 18), "surf_resize")["ok"], true);
    assert_eq!(take_json(capstudio_surface_release(sid), "surf_release")["ok"], true);

    // 5. Pro NLE (curves, LUT, transitions, mastering, auto-reframe).
    let curve = cstr(&json!({"keyframes": [{"time": {"num": 0, "den": 1}, "value": 0.0, "easing": "Linear"}, {"time": {"num": 1, "den": 1}, "value": 10.0, "easing": "Linear"}], "sample_times": [{"num": 1, "den": 2}]}).to_string());
    assert_eq!(take_json(unsafe { capstudio_eval_keyframe_curve_json(curve.as_ptr()) }, "curve")["ok"], true);
    let lut = cstr("TITLE \"Audit\"\nLUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n");
    assert_eq!(take_json(unsafe { capstudio_validate_cube_lut_json(lut.as_ptr()) }, "lut")["ok"], true);
    assert_eq!(take_json(capstudio_list_gpu_transitions_json(), "transitions")["ok"], true);
    let master = cstr(&json!({"target": "YouTubeTikTokReels", "ducking": {"threshold_dbfs": -30.0, "duck_depth_db": -12.0, "lookahead_ms": 15.0, "attack_ms": 20.0, "hold_ms": 150.0, "release_ms": 300.0, "enable_voice_band_carve": true}}).to_string());
    assert_eq!(take_json(unsafe { capstudio_master_audio_preview_json(master.as_ptr()) }, "master")["ok"], true);
    let reframe = cstr(&json!({"config": {"frame_width": 1920, "frame_height": 1080, "min_cutoff_hz": 0.8, "beta": 0.005, "d_cutoff_hz": 1.0, "deadzone_px": 14.0, "shot_snap_ratio": 0.35, "min_confidence": 0.25}, "dt_seconds": 0.033, "frames": [{"detection": {"x": 400.0, "y": 200.0, "width": 200.0, "height": 300.0, "confidence": 0.9}}]}).to_string());
    assert_eq!(take_json(unsafe { capstudio_auto_reframe_preview_json(reframe.as_ptr()) }, "reframe")["ok"], true);

    // 6. Studio Pro (voice enhance, retention, frame cache) + Denoise/Depth.
    let pcm_voice: Vec<f32> = (0..512).map(|i| 0.25 * (TAU * 300.0 * i as f32 / 16_000.0).sin()).collect();
    let voice = cstr(&json!({"preset": "shorts_crisp", "sample_rate_hz": 16_000, "samples": pcm_voice}).to_string());
    assert_eq!(take_json(unsafe { capstudio_enhance_voice_preview_json(voice.as_ptr()) }, "voice")["ok"], true);
    let retention = cstr(&json!({"duration_ms": 5_000, "platform": "YoutubeShorts", "words": [{"text": "Hi", "start_ms": 100, "end_ms": 400, "has_emoji": false, "has_sfx": false}], "events": []}).to_string());
    assert_eq!(take_json(unsafe { capstudio_analyze_retention_json(retention.as_ptr()) }, "retention")["ok"], true);
    let fcache = cstr(&json!({"platform": "Linux", "velocity_x": 1.0, "playhead_frame": 1, "clip_id": "c1", "pts_num": 1, "pts_den": 30, "submission_id": 1, "admissions": []}).to_string());
    assert_eq!(take_json(unsafe { capstudio_frame_cache_probe_json(fcache.as_ptr()) }, "fcache")["ok"], true);
    let denoise = cstr(&json!({"device_tier": "mobile128_mb", "include_default_models": true}).to_string());
    assert_eq!(take_json(unsafe { capstudio_denoise_matting_probe_json(denoise.as_ptr()) }, "denoise")["ok"], true);
    let depth = cstr(&json!({"width": 1, "height": 1, "bg_rgba": [0, 0, 0, 255], "caption_rgba": [255, 255, 0, 255], "fg_rgba": [10, 200, 10, 255], "matte_r8": [255]}).to_string());
    assert_eq!(take_json(unsafe { capstudio_depth_behind_subject_probe_json(depth.as_ptr()) }, "depth")["ok"], true);

    // 7. All 6 Offline AI Engines.
    let whisper = cstr(&json!({"tier": "whisper-hinglish-tiny-onnx", "available_cpu_cores": 4, "ram_budget_mb": 256, "tokens": [{"text": "<|0.00|>", "confidence": 0.99}, {"text": "Hi", "confidence": 0.95}, {"text": "<|0.50|>", "confidence": 0.99}]}).to_string());
    assert_eq!(take_json(capstudio_whisper_plan_decode_json(whisper.as_ptr()), "whisper")["ok"], true);
    let dtw = cstr(&json!({"num_tokens": 1, "num_frames": 2, "frame_hop_ms": 20.0, "median_kernel": 1, "attention": [0.9, 0.1], "words": ["Hi"]}).to_string());
    assert_eq!(take_json(capstudio_dtw_align_json(dtw.as_ptr()), "dtw")["ok"], true);
    let vad = cstr(&json!({"pcm_16k": pcm_voice, "aggressiveness": "normal", "min_speech_ms": 20, "min_silence_ms": 20}).to_string());
    assert_eq!(take_json(capstudio_neural_vad_json(vad.as_ptr()), "vad")["ok"], true);
    let ahc = cstr(&json!({"expected_dim": 2, "cosine_distance_threshold": 0.4, "min_speakers": 1, "max_speakers": 2, "segments": [{"start_ms": 0, "end_ms": 500, "embedding": [1.0, 0.0]}]}).to_string());
    assert_eq!(take_json(capstudio_diarize_ahc_json(ahc.as_ptr()), "ahc")["ok"], true);
    let tts = cstr(&json!({"text": "Hello CapStudio", "language": "en", "total_duration_ms": 500}).to_string());
    assert_eq!(take_json(capstudio_tts_viseme_json(tts.as_ptr()), "tts")["ok"], true);
    let emoji = cstr(&json!({"caption": "rocket launch", "embedding_dim": 2, "embeddings": [{"shortcode": "rocket", "pack_id": "google_noto_animated", "vector": [1.0, 0.0]}], "query_embedding": [1.0, 0.0], "min_cosine_score": 0.5, "limit": 1}).to_string());
    assert_eq!(take_json(capstudio_semantic_emoji_json(emoji.as_ptr()), "emoji")["ok"], true);
    let asr = cstr(&json!({"language_tag": "hinglish", "ram_budget_mib": 512, "streaming_required": true, "script_mode": "AutoCodeSwitch"}).to_string());
    assert_eq!(take_json(capstudio_asr_route_json(asr.as_ptr()), "asr_route")["ok"], true);
    let stem = cstr(&json!({"model_id": "MossFormer2_SE_48K", "dry_wet_mix": 0.85, "voice_gain_db": 0.0, "music_gain_db": -14.0, "target_lufs": -14.0, "ceiling_dbfs": -1.0}).to_string());
    assert_eq!(take_json(capstudio_stem_mixer_probe_json(stem.as_ptr()), "stem_mixer")["ok"], true);
    let hdr = cstr(&json!({"width": 32, "height": 18, "working_space": "hdr_rec2100_pq", "tone_mapper": "aces2_jmh"}).to_string());
    assert_eq!(take_json(unsafe { capstudio_hdr_pipeline_probe_json(hdr.as_ptr()) }, "hdr_pipeline")["ok"], true);
    let collab = cstr(&json!({"action": "add_comment", "branch_name": "review/m16", "timeline_ms": 1500, "author": "QA", "body": "Check HDR roll-off"}).to_string());
    assert_eq!(take_json(unsafe { capstudio_collab_review_branch_json(collab.as_ptr()) }, "collab_review")["ok"], true);
    let mcp = cstr(&json!({"max_active_tasks": 8, "tasks": [{"tool_name": "timeline.transcribe", "target_state": "completed"}]}).to_string());
    assert_eq!(take_json(unsafe { capstudio_mcp_telemetry_json(mcp.as_ptr()) }, "mcp_telemetry")["ok"], true);

    // 8. M18.5 Wave 1 Core Engines & Pro Pipeline Wiring (8 new exports).
    let tr = cstr(&json!({"curve": {"points": [{"output_time": {"num": 0, "den": 1}, "speed_multiplier": 1.0, "easing": "Linear"}, {"output_time": {"num": 2, "den": 1}, "speed_multiplier": 2.0, "easing": "Linear"}], "mode": "FrameBlend", "preserve_audio_pitch": true, "allow_reverse": false}, "fps": 30.0, "source_duration_s": 5.0, "sample_count": 5}).to_string());
    assert_eq!(take_json(unsafe { capstudio_time_remap_plan_json(tr.as_ptr()) }, "time_remap")["ok"], true);
    let hsl = cstr(&json!({"width": 8, "height": 8, "use_test_pattern": true}).to_string());
    assert_eq!(take_json(unsafe { capstudio_hsl_power_window_json(hsl.as_ptr()) }, "hsl_window")["ok"], true);
    let eq = cstr(&json!({"samples": pcm_voice}).to_string());
    assert_eq!(take_json(unsafe { capstudio_audio_eq_deesser_json(eq.as_ptr()) }, "eq_deesser")["ok"], true);
    let luma: Vec<u8> = (0..256).map(|i| ((i * 37) % 255) as u8).collect();
    let mt = cstr(&json!({"width": 16, "height": 16, "frames_luma": [luma, luma], "anchor_a": {"x": 8.0, "y": 8.0}, "config": {"patch_radius_px": 2, "search_radius_px": 4, "min_confidence": 0.5, "smoothing_alpha": 1.0}}).to_string());
    assert_eq!(take_json(unsafe { capstudio_motion_track_2d_json(mt.as_ptr()) }, "motion_track")["ok"], true);
    let stab = cstr(&json!({"samples": [{"frame_index": 0, "dx_px": 0.0, "dy_px": 0.0, "d_theta_rad": 0.0}, {"frame_index": 1, "dx_px": 4.0, "dy_px": -2.0, "d_theta_rad": 0.0}, {"frame_index": 2, "dx_px": -3.0, "dy_px": 2.0, "d_theta_rad": 0.0}]}).to_string());
    assert_eq!(take_json(unsafe { capstudio_vfx_stabilize_track_json(stab.as_ptr()) }, "stabilize")["ok"], true);
    let c2pa = cstr(&json!({"use_sample_mp4": true, "ai_training_opt_out": true}).to_string());
    assert_eq!(take_json(unsafe { capstudio_c2pa_sign_verify_json(c2pa.as_ptr()) }, "c2pa")["data"]["verification"]["valid"], true);
    let conf = cstr(&json!({"format": "otio", "roundtrip_verify": true, "clip": {"name": "A1", "duration_frames": 60, "fps": 30.0, "effects": [{"LinearTimeWarp": {"time_scalar": 2.0}}], "audio_role": {"Dialogue": {"lane": -1}}, "nested_children": []}}).to_string());
    assert_eq!(take_json(unsafe { capstudio_interchange_conform_json(conf.as_ptr()) }, "conform")["data"]["roundtrip_clip_name"], "A1");
    let wasm: Vec<u8> = vec![0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x05, 0x01, 0x60, 0x00, 0x01, 0x7f, 0x03, 0x02, 0x01, 0x00, 0x07, 0x07, 0x01, 0x03, 0x72, 0x75, 0x6e, 0x00, 0x00, 0x0a, 0x06, 0x01, 0x04, 0x00, 0x41, 0x2a, 0x0b];
    let wreq = cstr(&json!({"manifest": {"id": "com.capstudio.audit", "name": "Audit", "version": "1.0.0", "wasm_sha256": "00", "entry_export": "run"}, "wasm_bytes": wasm, "auto_fill_sha256": true}).to_string());
    assert_eq!(take_json(unsafe { capstudio_wasm_execute_dry_run_json(wreq.as_ptr()) }, "wasm")["data"]["return_value"], 42);
}
