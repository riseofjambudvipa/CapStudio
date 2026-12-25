// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! M24–M29 FFI roundtrip smoke helpers extracted from `ffi_all_44_symbols_audit.rs`.

use capstudio_bridge::ffi_m24_pro::*;
use capstudio_bridge::ffi_m25_pro::*;
use capstudio_bridge::ffi_m26_pro::*;
use capstudio_bridge::ffi_m27_pro::*;
use capstudio_bridge::ffi_m28_pro::*;
use capstudio_bridge::ffi_m29_rolls::*;

use super::ffi_audit_helpers::{cstr, take_json};

pub fn verify_m24_to_m29_roundtrip_smoke() {
    // 14. M24.6 Pro Engines (5 new exports, 91/91 total).
    for (label, f) in [
        ("m24_lens", capstudio_lens_distortion_json as unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_char),
        ("m24_matte", capstudio_guided_matte_refine_json),
        ("m24_pvoc", capstudio_phase_vocoder_stretch_json),
        ("m24_diff", capstudio_reconform_diff_json),
        ("m24_bwf", capstudio_bwf_ixml_meta_json),
    ] {
        assert_eq!(take_json(unsafe { f(cstr("{}").as_ptr()) }, label)["ok"], serde_json::Value::Bool(true));
    }
    // 15. M25.6 Pro Engines (5 new exports, 96/96 total).
    for (label, f) in [
        ("m25_hue", capstudio_hue_curves_grade_json as unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_char),
        ("m25_roto", capstudio_roto_bezier_mask_json),
        ("m25_fdn", capstudio_fdn_reverb_json),
        ("m25_comp", capstudio_take_comping_json),
        ("m25_ale", capstudio_ale_dailies_json),
    ] {
        assert_eq!(take_json(unsafe { f(cstr("{}").as_ptr()) }, label)["ok"], serde_json::Value::Bool(true));
    }
    // 16. M26.6 Pro Engines (5 new exports, 101/101 total).
    for (label, f) in [
        ("m26_cw", capstudio_color_wheels_grade_json as unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_char),
        ("m26_telea", capstudio_telea_inpaint_json),
        ("m26_audio", capstudio_audio_restore_json),
        ("m26_tempo", capstudio_tempo_map_eval_json),
        ("m26_imf", capstudio_imf_package_validate_json),
    ] {
        assert_eq!(take_json(unsafe { f(cstr("{}").as_ptr()) }, label)["ok"], serde_json::Value::Bool(true));
    }
    // 17. M27.6 Pro Engines (5 new exports, 106/106 total).
    for (label, f) in [
        ("m27_bloom", capstudio_anamorphic_glow_blur_json as unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_char),
        ("m27_track", capstudio_kalman_box_track_json),
        ("m27_tpl", capstudio_true_peak_limiter_json),
        ("m27_marker", capstudio_marker_chapter_sync_json),
        ("m27_adm", capstudio_adm_bwf_validate_json),
    ] {
        assert_eq!(take_json(unsafe { f(cstr("{}").as_ptr()) }, label)["ok"], serde_json::Value::Bool(true));
    }
    // 18. M28.3 Creator & Story Engines (5 new exports, 111/111 total).
    for (label, f) in [
        ("m28_story", capstudio_story_blueprint_json as unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_char),
        ("m28_auto", capstudio_viral_auto_edit_json),
        ("m28_seo", capstudio_seo_pack_json),
        ("m28_ag", capstudio_audiogram_recipe_json),
        ("m28_s2v", capstudio_source_to_video_json),
        ("m29_multi_roll", capstudio_multi_roll_plan_json),
    ] {
        assert_eq!(take_json(unsafe { f(cstr("{}").as_ptr()) }, label)["ok"], serde_json::Value::Bool(true));
    }
}
