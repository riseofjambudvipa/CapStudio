// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Shared test harness and fail-closed verification helpers for the 62-symbol C-ABI audit.

use std::f32::consts::TAU;
use std::ffi::{CStr, CString, c_char};
use std::fs;
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::atomic::{AtomicU64, Ordering};

use capstudio_bridge::ffi_abi::*;
use capstudio_bridge::ffi_ai_offline::*;
use capstudio_bridge::ffi_asr_router::*;
use capstudio_bridge::ffi_collab_mcp::*;
use capstudio_bridge::ffi_contract::MAX_FFI_PAYLOAD_BYTES;
use capstudio_bridge::ffi_denoise_depth::*;
use capstudio_bridge::ffi_export_jobs::*;
use capstudio_bridge::ffi_hdr_pipeline::*;
use capstudio_bridge::ffi_m17_chroma::*;
use capstudio_bridge::ffi_m17_color_match::*;
use capstudio_bridge::ffi_m17_pro::*;
use capstudio_bridge::ffi_m18_engines::*;
use capstudio_bridge::ffi_m18_pro_wire::*;
use capstudio_bridge::ffi_m19_pro::*;
use capstudio_bridge::ffi_m20_pro::*;
use capstudio_bridge::ffi_m27_pro::*;
use capstudio_bridge::ffi_m28_pro::*;
use capstudio_bridge::ffi_m29_pro::*;
use capstudio_bridge::ffi_m29_rolls::*;
use capstudio_bridge::ffi_m30_transitions_audio::*;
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
use serde_json::Value;

static AUDIT_DIR_SEQ: AtomicU64 = AtomicU64::new(1);

pub struct TempAuditDir(PathBuf);

impl TempAuditDir {
    pub fn new(label: &str) -> Self {
        let seq = AUDIT_DIR_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir()
            .join(format!("capstudio_44_audit_{label}_{}_{}", std::process::id(), seq));
        fs::create_dir_all(&dir).expect("create temp audit dir");
        Self(dir)
    }

    pub fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for TempAuditDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn cstr(s: &str) -> CString {
    CString::new(s).expect("test string must not contain interior NUL")
}

/// Safely reads and frees an FFI-allocated JSON C string without panicking on null pointers.
pub fn take_json(raw: *mut c_char, context: &str) -> Value {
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

pub fn assert_err_envelope(resp: &Value, context: &str) {
    assert_eq!(resp["ok"], Value::Bool(false), "{context}: expected ok=false, got {resp}");
    let msg = resp["error"].as_str().unwrap_or_default();
    assert!(!msg.trim().is_empty(), "{context}: expected non-empty error message, got {resp}");
}

pub fn write_sine_wav(path: &Path, sample_rate: u32, frames: usize) {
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

pub fn verify_null_and_malformed_json_fail_closed() {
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

    // 3. All 45 single-argument JSON/text exports (null, invalid UTF-8, malformed, oversized >4MiB, extreme floats).
    let oversized_json = cstr(&format!("{{\"pad\":\"{}\"", "A".repeat(MAX_FFI_PAYLOAD_BYTES)));
    let extreme_float = cstr("{\"x\":1e308,\"y\":NaN,\"samples\":[1e308],\"exposure_ev\":1e308,\"azimuth_deg\":1e308}");
    let single_json_exports: [(&str, unsafe extern "C" fn(*const c_char) -> *mut c_char); 63] = [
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
        ("capstudio_film_emulation_preview_json", capstudio_film_emulation_preview_json),
        ("capstudio_render_assist_overlay_json", capstudio_render_assist_overlay_json),
        ("capstudio_audio_multiband_dynamics_json", capstudio_audio_multiband_dynamics_json),
        ("capstudio_smart_cache_plan_json", capstudio_smart_cache_plan_json),
        ("capstudio_camera_idt_lut_preview_json", capstudio_camera_idt_lut_preview_json),
        ("capstudio_compound_clip_eval_json", capstudio_compound_clip_eval_json),
        ("capstudio_audio_spatial_binaural_json", capstudio_audio_spatial_binaural_json),
        ("capstudio_vfx_scene_cut_detect_json", capstudio_vfx_scene_cut_detect_json),
        ("capstudio_render_parallax_25d_json", capstudio_render_parallax_25d_json),
        ("capstudio_anamorphic_glow_blur_json", capstudio_anamorphic_glow_blur_json),
        ("capstudio_kalman_box_track_json", capstudio_kalman_box_track_json),
        ("capstudio_true_peak_limiter_json", capstudio_true_peak_limiter_json),
        ("capstudio_marker_chapter_sync_json", capstudio_marker_chapter_sync_json),
        ("capstudio_adm_bwf_validate_json", capstudio_adm_bwf_validate_json),
        ("capstudio_story_blueprint_json", capstudio_story_blueprint_json),
        ("capstudio_viral_auto_edit_json", capstudio_viral_auto_edit_json),
        ("capstudio_seo_pack_json", capstudio_seo_pack_json),
        ("capstudio_audiogram_recipe_json", capstudio_audiogram_recipe_json),
        ("capstudio_source_to_video_json", capstudio_source_to_video_json),
        ("capstudio_multi_roll_plan_json", capstudio_multi_roll_plan_json),
        ("capstudio_pro_transition_eval", capstudio_pro_transition_eval),
        ("capstudio_speed_ramp_eval", capstudio_speed_ramp_eval),
        ("capstudio_vroll_safe_zone_layout", capstudio_vroll_safe_zone_layout),
        ("capstudio_voice_fx_apply", capstudio_voice_fx_apply),
        ("capstudio_sroll_foley_render", capstudio_sroll_foley_render),
        ("capstudio_temporal_magic_erase_json", capstudio_temporal_magic_erase_json),
        ("capstudio_viral_fx_pack_json", capstudio_viral_fx_pack_json),
    ];
    for (name, func) in single_json_exports {
        for (case, arg) in [
            ("null", ptr::null()),
            ("bad_utf8", bad_utf8_ptr),
            ("malformed", bad_json.as_ptr()),
            ("oversized", oversized_json.as_ptr()),
            ("extreme_float", extreme_float.as_ptr()),
        ] {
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
    assert_err_envelope(
        &take_json(unsafe { capstudio_surface_present_rgba(u64::MAX, px.as_ptr(), 0, 0) }, "surf_pres_zero"),
        "surf_pres_zero",
    );
    assert_err_envelope(
        &take_json(unsafe { capstudio_surface_present_rgba(u64::MAX, px.as_ptr(), usize::MAX, 0) }, "surf_pres_huge"),
        "surf_pres_huge",
    );
    assert_err_envelope(&take_json(capstudio_surface_release(u64::MAX), "surf_rel"), "surf_rel");
}
