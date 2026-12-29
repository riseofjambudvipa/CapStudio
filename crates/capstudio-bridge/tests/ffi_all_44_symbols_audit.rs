// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Comprehensive 66/66 C-ABI Symbol Parity & Fail-Closed Security Audit Suite.
//!
//! Verifies all 66 `extern "C"` exports in `capstudio-bridge` compile, link,
//! fail closed on null / invalid UTF-8 / malformed JSON without panicking, and
//! pass end-to-end positive smoke roundtrips using only `std::env::temp_dir()`.

use std::collections::BTreeSet;
use capstudio_bridge::{
    capstudio_dialogue_polish_json, capstudio_gaze_mls_warp_json,
    capstudio_split_wipe_kawase_json, capstudio_viral_highlights_json,
    capstudio_spring_motion_json, capstudio_ttml_chapters_json,
    capstudio_batch_repurpose_json, capstudio_deflicker_pip_json,
};

use std::f32::consts::TAU;
use std::ffi::CStr;
use std::ptr;
use std::thread;
use std::time::{Duration, Instant};

use capstudio_api::{TimelineCommand, Track, TrackKind};
use capstudio_bridge::{
    ffi_abi::*, ffi_ai_offline::*, ffi_asr_router::*, ffi_collab_mcp::*, ffi_denoise_depth::*,
    ffi_export_jobs::*, ffi_hdr_pipeline::*, ffi_m17_chroma::*, ffi_m17_color_match::*,
    ffi_m17_pro::*, ffi_m18_engines::*, ffi_m18_pro_wire::*, ffi_m19_pro::*, ffi_m20_pro::*,
    ffi_m21_pro::*, ffi_m22_pro::*, ffi_m23_pro::*, ffi_m24_pro::*, ffi_m25_pro::*,
    ffi_m26_pro::*, ffi_m27_pro::*, ffi_m28_pro::*, ffi_m29_pro::*, ffi_m29_rolls::*,
    ffi_m30_transitions_audio::*, ffi_m31_vision_fx::*, ffi_m34_broadcast_qc::*,
    ffi_m35_code2video_shorts::*, ffi_m36_studio_writing::*, ffi_m37_agent_qa::*,
    ffi_m38_nextgen_studio::*, ffi_m39_pro_vfx_delivery::*, ffi_m40_nextgen_studio::*, ffi_media::*, ffi_preview::*, ffi_pro_nle::*, ffi_settings::*,
    ffi_stem_mixer::*, ffi_storage::*, ffi_studio_pro::*, ffi_subtitles::*,
};
use capstudio_bridge::surface_lifecycle::{
    capstudio_surface_present_rgba, capstudio_surface_register, capstudio_surface_release,
    capstudio_surface_resize,
};
use serde_json::json;

mod ffi_audit_helpers;
#[path = "ffi_audit_helpers/m24_m29_smoke.rs"]
mod m24_m29_smoke;

use ffi_audit_helpers::{TempAuditDir, cstr, take_json, write_sine_wav};

const EXPECTED_C_ABI_SYMBOL_COUNT: usize = 158;

#[test]
fn all_44_c_abi_symbols_null_and_malformed_json_fail_closed() {
    ffi_audit_helpers::verify_null_and_malformed_json_fail_closed();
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
        ("capstudio_film_emulation_preview_json", capstudio_film_emulation_preview_json as *const ()),
        ("capstudio_render_assist_overlay_json", capstudio_render_assist_overlay_json as *const ()),
        ("capstudio_audio_multiband_dynamics_json", capstudio_audio_multiband_dynamics_json as *const ()),
        ("capstudio_smart_cache_plan_json", capstudio_smart_cache_plan_json as *const ()),
        ("capstudio_camera_idt_lut_preview_json", capstudio_camera_idt_lut_preview_json as *const ()),
        ("capstudio_compound_clip_eval_json", capstudio_compound_clip_eval_json as *const ()),
        ("capstudio_audio_spatial_binaural_json", capstudio_audio_spatial_binaural_json as *const ()),
        ("capstudio_vfx_scene_cut_detect_json", capstudio_vfx_scene_cut_detect_json as *const ()),
        ("capstudio_render_parallax_25d_json", capstudio_render_parallax_25d_json as *const ()),
        ("capstudio_optical_flow_warp_json", capstudio_optical_flow_warp_json as *const ()),
        ("capstudio_audio_loudness_compliance_json", capstudio_audio_loudness_compliance_json as *const ()),
        ("capstudio_audio_reactive_fft_json", capstudio_audio_reactive_fft_json as *const ()),
        ("capstudio_timeline_trim_op_json", capstudio_timeline_trim_op_json as *const ()),
        ("capstudio_proxy_plan_relink_json", capstudio_proxy_plan_relink_json as *const ()),
        ("capstudio_asc_cdl_rgc_json", capstudio_asc_cdl_rgc_json as *const ()),
        ("capstudio_planar_homography_json", capstudio_planar_homography_json as *const ()),
        ("capstudio_ambisonics_foa_json", capstudio_ambisonics_foa_json as *const ()),
        ("capstudio_script_to_timeline_json", capstudio_script_to_timeline_json as *const ()),
        ("capstudio_edl_hdr10plus_json", capstudio_edl_hdr10plus_json as *const ()),
        ("capstudio_multicam_sync_json", capstudio_multicam_sync_json as *const ()),
        ("capstudio_lut_cube_cie_json", capstudio_lut_cube_cie_json as *const ()),
        ("capstudio_gyro_stabilize_json", capstudio_gyro_stabilize_json as *const ()),
        ("capstudio_dynamic_eq_isolate_json", capstudio_dynamic_eq_isolate_json as *const ()),
        ("capstudio_caption_compliance_json", capstudio_caption_compliance_json as *const ()),
        ("capstudio_lens_distortion_json", capstudio_lens_distortion_json as *const ()),
        ("capstudio_guided_matte_refine_json", capstudio_guided_matte_refine_json as *const ()),
        ("capstudio_phase_vocoder_stretch_json", capstudio_phase_vocoder_stretch_json as *const ()),
        ("capstudio_reconform_diff_json", capstudio_reconform_diff_json as *const ()),
        ("capstudio_bwf_ixml_meta_json", capstudio_bwf_ixml_meta_json as *const ()),
        ("capstudio_hue_curves_grade_json", capstudio_hue_curves_grade_json as *const ()),
        ("capstudio_roto_bezier_mask_json", capstudio_roto_bezier_mask_json as *const ()),
        ("capstudio_fdn_reverb_json", capstudio_fdn_reverb_json as *const ()),
        ("capstudio_take_comping_json", capstudio_take_comping_json as *const ()),
        ("capstudio_ale_dailies_json", capstudio_ale_dailies_json as *const ()),
        ("capstudio_color_wheels_grade_json", capstudio_color_wheels_grade_json as *const ()),
        ("capstudio_telea_inpaint_json", capstudio_telea_inpaint_json as *const ()),
        ("capstudio_audio_restore_json", capstudio_audio_restore_json as *const ()),
        ("capstudio_tempo_map_eval_json", capstudio_tempo_map_eval_json as *const ()),
        ("capstudio_imf_package_validate_json", capstudio_imf_package_validate_json as *const ()),
        ("capstudio_anamorphic_glow_blur_json", capstudio_anamorphic_glow_blur_json as *const ()),
        ("capstudio_kalman_box_track_json", capstudio_kalman_box_track_json as *const ()),
        ("capstudio_true_peak_limiter_json", capstudio_true_peak_limiter_json as *const ()),
        ("capstudio_marker_chapter_sync_json", capstudio_marker_chapter_sync_json as *const ()),
        ("capstudio_adm_bwf_validate_json", capstudio_adm_bwf_validate_json as *const ()),
        ("capstudio_story_blueprint_json", capstudio_story_blueprint_json as *const ()),
        ("capstudio_viral_auto_edit_json", capstudio_viral_auto_edit_json as *const ()),
        ("capstudio_seo_pack_json", capstudio_seo_pack_json as *const ()),
        ("capstudio_audiogram_recipe_json", capstudio_audiogram_recipe_json as *const ()),
        ("capstudio_source_to_video_json", capstudio_source_to_video_json as *const ()),
        ("capstudio_multi_roll_plan_json", capstudio_multi_roll_plan_json as *const ()),
        ("capstudio_temporal_magic_erase_json", capstudio_temporal_magic_erase_json as *const ()),
        ("capstudio_viral_fx_pack_json", capstudio_viral_fx_pack_json as *const ()),
        ("capstudio_pro_transition_eval", capstudio_pro_transition_eval as *const ()),
        ("capstudio_speed_ramp_eval", capstudio_speed_ramp_eval as *const ()),
        ("capstudio_vroll_safe_zone_layout", capstudio_vroll_safe_zone_layout as *const ()),
        ("capstudio_voice_fx_apply", capstudio_voice_fx_apply as *const ()),
        ("capstudio_sroll_foley_render", capstudio_sroll_foley_render as *const ()),
        ("capstudio_bg_depth_fx_eval", capstudio_bg_depth_fx_eval as *const ()),
        ("capstudio_face_retouch_apply", capstudio_face_retouch_apply as *const ()),
        ("capstudio_one_euro_reframe_track", capstudio_one_euro_reframe_track as *const ()),
        ("capstudio_vision_model_registry_probe", capstudio_vision_model_registry_probe as *const ()),
        ("capstudio_magic_erase_brush_mask_eval", capstudio_magic_erase_brush_mask_eval as *const ()),
        ("capstudio_split_wipe_kawase_json", capstudio_split_wipe_kawase_json as *const ()),
        ("capstudio_gaze_mls_warp_json", capstudio_gaze_mls_warp_json as *const ()),
        ("capstudio_dialogue_polish_json", capstudio_dialogue_polish_json as *const ()),
        ("capstudio_viral_highlights_json", capstudio_viral_highlights_json as *const ()),
        ("capstudio_spring_motion_json", capstudio_spring_motion_json as *const ()),
        ("capstudio_ttml_chapters_json", capstudio_ttml_chapters_json as *const ()),
        ("capstudio_batch_repurpose_json", capstudio_batch_repurpose_json as *const ()),
        ("capstudio_deflicker_pip_json", capstudio_deflicker_pip_json as *const ()),
        ("capstudio_pse_gamut_qc_json", capstudio_pse_gamut_qc_json as *const ()), ("capstudio_aces2_dv_trim_json", capstudio_aces2_dv_trim_json as *const ()),
        ("capstudio_broadcast_r128_guard_json", capstudio_broadcast_r128_guard_json as *const ()), ("capstudio_proxy_conform_audit_json", capstudio_proxy_conform_audit_json as *const ()),
        ("capstudio_code2video_archetype_json", capstudio_code2video_archetype_json as *const ()), ("capstudio_gameplay_story_blueprint_json", capstudio_gameplay_story_blueprint_json as *const ()),
        ("capstudio_word_sync_short_bridge_json", capstudio_word_sync_short_bridge_json as *const ()), ("capstudio_writing_intelligence_json", capstudio_writing_intelligence_json as *const ()),
        ("capstudio_toon_horror_studio_json", capstudio_toon_horror_studio_json as *const ()), ("capstudio_toon_horror_archetype_json", capstudio_toon_horror_archetype_json as *const ()),
        ("capstudio_studio_shot_bridge_json", capstudio_studio_shot_bridge_json as *const ()), ("capstudio_video_md_ir_json", capstudio_video_md_ir_json as *const ()),
        ("capstudio_chat_edit_verifier_json", capstudio_chat_edit_verifier_json as *const ()), ("capstudio_canvas_film_qa_json", capstudio_canvas_film_qa_json as *const ()),
        ("capstudio_review_loop_sync_json", capstudio_review_loop_sync_json as *const ()), ("capstudio_dotlottie_reactive_graph_json", capstudio_dotlottie_reactive_graph_json as *const ()),
        ("capstudio_music_retarget_ambience_json", capstudio_music_retarget_ambience_json as *const ()), ("capstudio_adm_ear_bt2446_qc_json", capstudio_adm_ear_bt2446_qc_json as *const ()),
        ("capstudio_rolling_shutter_halation_json", capstudio_rolling_shutter_halation_json as *const ()), ("capstudio_podcast_multicam_lipsync_json", capstudio_podcast_multicam_lipsync_json as *const ()),
        ("capstudio_spectral_voice_master_json", capstudio_spectral_voice_master_json as *const ()), ("capstudio_c2pa_wit_abr_delivery_json", capstudio_c2pa_wit_abr_delivery_json as *const ()),
        ("capstudio_temporal_denoise_lut_json", capstudio_temporal_denoise_lut_json as *const ()), ("capstudio_dugan_dubbing_dsp_json", capstudio_dugan_dubbing_dsp_json as *const ()),
        ("capstudio_retention_pacing_repair_json", capstudio_retention_pacing_repair_json as *const ()), ("capstudio_perceptual_rate_control_json", capstudio_perceptual_rate_control_json as *const ()),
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

    // 9. M19.5 Pro Engines (4 new exports).
    let film = cstr(&json!({"width": 8, "height": 8, "use_test_pattern": true}).to_string());
    assert_eq!(take_json(unsafe { capstudio_film_emulation_preview_json(film.as_ptr()) }, "film")["ok"], true);
    let assist = cstr(&json!({"width": 8, "height": 8, "use_test_pattern": true, "mode": "false_color"}).to_string());
    assert_eq!(take_json(unsafe { capstudio_render_assist_overlay_json(assist.as_ptr()) }, "assist")["ok"], true);
    let mb = cstr(&json!({"samples": pcm_voice}).to_string());
    assert_eq!(take_json(unsafe { capstudio_audio_multiband_dynamics_json(mb.as_ptr()) }, "multiband")["ok"], true);
    let cache = cstr(&json!({"existing": [], "desired": [{"segment_id": "s1", "start_frame": 0, "end_frame": 30, "content_fingerprint": "h1", "estimated_bytes": 100, "priority": 1}], "max_budget_bytes": 1024}).to_string());
    assert_eq!(take_json(unsafe { capstudio_smart_cache_plan_json(cache.as_ptr()) }, "smart_cache")["ok"], true);

    // 10. M20.6 Pro Engines (5 new exports, 71/71 total).
    let idt = cstr(&json!({"width": 8, "height": 8, "use_test_pattern": true, "log_profile": "sony_s_log3"}).to_string());
    assert_eq!(take_json(unsafe { capstudio_camera_idt_lut_preview_json(idt.as_ptr()) }, "camera_idt")["ok"], true);
    let comp = cstr(&json!({"root_id": "r", "defs": [{"id": "r", "label": "R", "internal_tracks": [], "internal_clips": [], "child_compound_refs": []}]}).to_string());
    assert_eq!(take_json(unsafe { capstudio_compound_clip_eval_json(comp.as_ptr()) }, "compound")["ok"], true);
    let bin = cstr(&json!({"samples": pcm_voice}).to_string());
    assert_eq!(take_json(unsafe { capstudio_audio_spatial_binaural_json(bin.as_ptr()) }, "binaural")["ok"], true);
    let f0 = vec![0_u8; 4 * 4 * 4];
    let f1 = vec![255_u8; 4 * 4 * 4];
    let sc = cstr(&json!({"width": 4, "height": 4, "frames_rgba": [f0, f1]}).to_string());
    assert_eq!(take_json(unsafe { capstudio_vfx_scene_cut_detect_json(sc.as_ptr()) }, "scene_cut")["ok"], true);
    let par = cstr(&json!({"out_width": 8, "out_height": 8, "layers": [{"spec": {"layer_id": "bg", "z_depth": 2.0, "opacity": 1.0, "width": 8, "height": 8}, "use_test_pattern": true}]}).to_string());
    assert_eq!(take_json(unsafe { capstudio_render_parallax_25d_json(par.as_ptr()) }, "parallax")["ok"], true);

    // 11. M21.6 Pro Engines (5 new exports, 76/76 total).
    let flow = cstr(&json!({"width": 16, "height": 16, "mode": "optical_flow"}).to_string());
    assert_eq!(take_json(unsafe { capstudio_optical_flow_warp_json(flow.as_ptr()) }, "optical_flow")["ok"], true);
    let loud = cstr(&json!({"profile": "ebu_r128_broadcast", "duration_ms": 500}).to_string());
    assert_eq!(take_json(unsafe { capstudio_audio_loudness_compliance_json(loud.as_ptr()) }, "loudness")["ok"], true);
    let fft = cstr(&json!({"fft_size": 512, "num_bands": 16, "fps": 30.0}).to_string());
    assert_eq!(take_json(unsafe { capstudio_audio_reactive_fft_json(fft.as_ptr()) }, "fft")["ok"], true);
    let trim = cstr(&json!({"operation": "roll", "delta_frames": 5}).to_string());
    assert_eq!(take_json(unsafe { capstudio_timeline_trim_op_json(trim.as_ptr()) }, "trim")["ok"], true);
    let proxy = cstr(&json!({"source_width": 1080, "source_height": 1920, "fps": 30.0, "target_tier": "proxy540p", "relink_path": "clips/a.mp4"}).to_string());
    assert_eq!(take_json(unsafe { capstudio_proxy_plan_relink_json(proxy.as_ptr()) }, "proxy")["ok"], true);

    // 12. M22.6 Pro Engines (5 new exports, 81/81 total).
    let cdl = cstr(&json!({"width": 8, "height": 8, "rgc_enabled": true, "rgc_direction": "forward"}).to_string());
    assert_eq!(take_json(unsafe { capstudio_asc_cdl_rgc_json(cdl.as_ptr()) }, "asc_cdl_rgc")["ok"], true);
    let homog = cstr(&json!({"max_iterations": 128, "inlier_threshold_px": 2.0, "seed": 42}).to_string());
    assert_eq!(take_json(unsafe { capstudio_planar_homography_json(homog.as_ptr()) }, "planar_homography")["ok"], true);
    let foa = cstr(&json!({"azimuth_deg": 45.0, "yaw_deg": 30.0, "frames": 256}).to_string());
    assert_eq!(take_json(unsafe { capstudio_ambisonics_foa_json(foa.as_ptr()) }, "ambisonics_foa")["ok"], true);
    let script = cstr(&json!({"pre_roll_ms": 100, "post_roll_ms": 150}).to_string());
    assert_eq!(take_json(unsafe { capstudio_script_to_timeline_json(script.as_ptr()) }, "script_to_timeline")["ok"], true);
    let edl_hdr = cstr(&json!({"title": "CAPSTUDIO_M22", "drop_frame": false, "target_nits": 1000.0}).to_string());
    assert_eq!(take_json(unsafe { capstudio_edl_hdr10plus_json(edl_hdr.as_ptr()) }, "edl_hdr10plus")["ok"], true);

    // 13. M23.6 Pro Engines (5 new exports, 86/86 total).
    let empty_obj = cstr("{}");
    assert_eq!(take_json(unsafe { capstudio_multicam_sync_json(empty_obj.as_ptr()) }, "multicam_sync")["ok"], true);
    assert_eq!(take_json(unsafe { capstudio_lut_cube_cie_json(empty_obj.as_ptr()) }, "lut_cube_cie")["ok"], true);
    assert_eq!(take_json(unsafe { capstudio_gyro_stabilize_json(empty_obj.as_ptr()) }, "gyro_stabilize")["ok"], true);
    assert_eq!(take_json(unsafe { capstudio_dynamic_eq_isolate_json(empty_obj.as_ptr()) }, "dynamic_eq_isolate")["ok"], true);
    assert_eq!(take_json(unsafe { capstudio_caption_compliance_json(empty_obj.as_ptr()) }, "caption_compliance")["ok"], true);
    m24_m29_smoke::verify_m24_to_m29_roundtrip_smoke();
    // 14. M32.5 Next-Gen Pro Engines (#125-#128, 128/128 total).
    assert_eq!(take_json(capstudio_split_wipe_kawase_json(empty_obj.as_ptr()), "split_wipe")["ok"], true);
    assert_eq!(take_json(capstudio_gaze_mls_warp_json(empty_obj.as_ptr()), "gaze_mls")["ok"], true);
    assert_eq!(take_json(capstudio_dialogue_polish_json(empty_obj.as_ptr()), "dialogue_polish")["ok"], true);
    assert_eq!(take_json(capstudio_viral_highlights_json(empty_obj.as_ptr()), "viral_highlights")["ok"], true);
    assert_eq!(take_json(capstudio_temporal_denoise_lut_json(empty_obj.as_ptr()), "m40_denoise_lut")["ok"], true);
    assert_eq!(take_json(capstudio_dugan_dubbing_dsp_json(empty_obj.as_ptr()), "m40_dugan_dub")["ok"], true);
    assert_eq!(take_json(capstudio_retention_pacing_repair_json(empty_obj.as_ptr()), "m40_retention")["ok"], true);
    assert_eq!(take_json(capstudio_perceptual_rate_control_json(empty_obj.as_ptr()), "m40_perceptual")["ok"], true);
}
