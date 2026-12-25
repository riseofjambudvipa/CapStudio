// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end positive and fail-closed tests for Milestone 28.3 C-ABI exports (`#107–#111`).

use std::ffi::{CStr, CString, c_char};
use std::ptr;

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::ffi_m28_pro::{
    capstudio_audiogram_recipe_json, capstudio_seo_pack_json, capstudio_source_to_video_json,
    capstudio_story_blueprint_json, capstudio_viral_auto_edit_json,
};
use serde_json::{Value, json};

fn cstr(s: &str) -> CString {
    CString::new(s).expect("valid CString without interior NUL")
}

fn call_json(
    func: unsafe extern "C" fn(*const c_char) -> *mut c_char,
    payload: &Value,
    label: &str,
) -> Value {
    let req = cstr(&payload.to_string());
    let ptr = unsafe { func(req.as_ptr()) };
    assert!(!ptr.is_null(), "{label}: returned null");
    let text = unsafe { CStr::from_ptr(ptr) }.to_str().expect("utf8").to_owned();
    unsafe { capstudio_string_free(ptr) };
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{label}: invalid JSON {e}: {text}"))
}

fn call_raw(
    func: unsafe extern "C" fn(*const c_char) -> *mut c_char,
    ptr_in: *const c_char,
    label: &str,
) -> Value {
    let ptr = unsafe { func(ptr_in) };
    assert!(!ptr.is_null(), "{label}: returned null");
    let text = unsafe { CStr::from_ptr(ptr) }.to_str().expect("utf8").to_owned();
    unsafe { capstudio_string_free(ptr) };
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{label}: invalid JSON {e}: {text}"))
}

#[test]
fn m28_107_story_blueprint_positive_and_negative() {
    let ok = call_json(capstudio_story_blueprint_json, &json!({}), "story_default");
    assert_eq!(ok["ok"], true);
    let d = &ok["data"];
    assert_eq!(d["genre"], "horror");
    assert_eq!(d["title"], "Midnight Corridor");
    assert_eq!(d["language_code"], "en");
    assert_eq!(d["target_duration_ms"], 60_000);
    assert_eq!(d["default_caption_preset"], "horror-tremor");
    assert_eq!(d["scene_count"], 6);
    assert_eq!(d["scenes"].as_array().map(Vec::len), Some(6));
    assert_eq!(d["skill_markdown_valid"], true);
    assert_eq!(d["motion_markdown_valid"], true);
    assert!(d["skill_id"].as_str().is_some_and(|s| !s.is_empty()));
    assert!(d["skill_markdown"].as_str().is_some_and(|s| s.contains("Apache-2.0")));
    assert!(d["motion_markdown"].as_str().is_some_and(|s| !s.is_empty()));

    let bad_genre = call_json(
        capstudio_story_blueprint_json,
        &json!({"genre": "sci_fi_invalid"}),
        "story_bad_genre",
    );
    assert_eq!(bad_genre["ok"], false);
    assert_eq!(call_raw(capstudio_story_blueprint_json, ptr::null(), "story_null")["ok"], false);
}

#[test]
fn m28_108_viral_auto_edit_positive_and_negative() {
    let ok = call_json(capstudio_viral_auto_edit_json, &json!({}), "auto_edit_default");
    assert_eq!(ok["ok"], true);
    let d = &ok["data"];
    assert_eq!(d["original_duration_ms"], 7_200);
    assert_eq!(d["cut_count"], 3);
    assert!(d["time_saved_ms"].as_u64().unwrap_or(0) > 0);
    assert_eq!(
        d["edited_duration_ms"].as_u64().unwrap_or(0) + d["time_saved_ms"].as_u64().unwrap_or(0),
        7_200
    );
    assert_eq!(d["hook_window_ms"], 3_000);
    assert!(d["zoom_keyframe_count"].as_u64().unwrap_or(0) >= 2);
    assert_eq!(d["cuts"].as_array().map(Vec::len), Some(3));
    assert!(d["zoom_keyframes"].as_array().is_some_and(|z| z.len() >= 2));

    let empty_segs = call_json(
        capstudio_viral_auto_edit_json,
        &json!({"segments": []}),
        "auto_edit_empty",
    );
    assert_eq!(empty_segs["ok"], false);
    assert_eq!(call_raw(capstudio_viral_auto_edit_json, ptr::null(), "auto_edit_null")["ok"], false);
}

#[test]
fn m28_109_seo_pack_positive_and_negative() {
    let ok = call_json(capstudio_seo_pack_json, &json!({}), "seo_default");
    assert_eq!(ok["ok"], true);
    let d = &ok["data"];
    assert!(d["title"].as_str().is_some_and(|s| s.contains("AI Horror Story Workflow")));
    assert!(d["hook_line"].as_str().is_some_and(|s| !s.is_empty()));
    assert!(d["description"].as_str().is_some_and(|s| s.contains("Chapters:")));
    assert!(d["hashtags"].as_array().is_some_and(|h| h.iter().any(|v| v == "#capstudio")));
    assert_eq!(d["chapters"].as_array().map(Vec::len), Some(4));

    let bad_dur = call_json(
        capstudio_seo_pack_json,
        &json!({"duration_ms": 0}),
        "seo_zero_dur",
    );
    assert_eq!(bad_dur["ok"], false);
    assert_eq!(call_raw(capstudio_seo_pack_json, ptr::null(), "seo_null")["ok"], false);
}

#[test]
fn m28_110_audiogram_recipe_positive_and_negative() {
    for style in ["waveform_bars", "circular_pulse", "minimal_spectrum"] {
        let ok = call_json(
            capstudio_audiogram_recipe_json,
            &json!({"style": style}),
            style,
        );
        assert_eq!(ok["ok"], true, "style {style} failed: {ok}");
        let d = &ok["data"];
        assert_eq!(d["width"], 1080);
        assert_eq!(d["height"], 1920);
        assert_eq!(d["style"], style);
        assert_eq!(d["accent_hex"], "#FF3366");
        assert_eq!(d["speaker_label"], "Host");
        assert!(d["caption_preset_slug"].as_str().is_some_and(|s| !s.is_empty()));
        assert!(d["caption_font_scale"].as_f64().unwrap_or(0.0) > 0.0);
        assert!(d["bar_count"].as_u64().unwrap_or(0) > 0);
        assert_eq!(d["safe_zone_margin_pct"], 12);
        assert_eq!(d["duration_ms"], 45_000);
    }

    let bad_style = call_json(
        capstudio_audiogram_recipe_json,
        &json!({"style": "disco_sphere"}),
        "ag_bad_style",
    );
    assert_eq!(bad_style["ok"], false);
    let bad_hex = call_json(
        capstudio_audiogram_recipe_json,
        &json!({"accent_hex": "not-hex"}),
        "ag_bad_hex",
    );
    assert_eq!(bad_hex["ok"], false);
    assert_eq!(call_raw(capstudio_audiogram_recipe_json, ptr::null(), "ag_null")["ok"], false);
}

#[test]
fn m28_111_source_to_video_positive_negative_and_traversal() {
    let ok = call_json(capstudio_source_to_video_json, &json!({}), "s2v_default");
    assert_eq!(ok["ok"], true);
    let d = &ok["data"];
    assert_eq!(d["source_kind"], "script_text");
    assert_eq!(d["template_slug"], "kinetic_script_story");
    assert_eq!(d["scene_count"], 3);
    assert_eq!(d["scene_prompts"].as_array().map(Vec::len), Some(3));
    assert_eq!(d["estimated_duration_sec"], 60);
    assert_eq!(d["checkpoint_count"], 8);
    assert_eq!(d["lifecycle_state"], "AwaitingHumanApproval");

    let https_ok = call_json(
        capstudio_source_to_video_json,
        &json!({"source_kind": "https_url", "source_payload": "https://capstudio.dev/story"}),
        "s2v_https",
    );
    assert_eq!(https_ok["ok"], true);

    let pdf_ok = call_json(
        capstudio_source_to_video_json,
        &json!({"source_kind": "pdf_document_ref", "source_payload": "briefs/launch.pdf"}),
        "s2v_pdf",
    );
    assert_eq!(pdf_ok["ok"], true);

    let bad_http = call_json(
        capstudio_source_to_video_json,
        &json!({"source_kind": "https_url", "source_payload": "http://insecure.example.com/a"}),
        "s2v_insecure_http",
    );
    assert_eq!(bad_http["ok"], false);

    let bad_pdf = call_json(
        capstudio_source_to_video_json,
        &json!({"source_kind": "pdf_document_ref", "source_payload": "../secret.pdf"}),
        "s2v_pdf_traversal",
    );
    assert_eq!(bad_pdf["ok"], false);
    assert_eq!(call_raw(capstudio_source_to_video_json, ptr::null(), "s2v_null")["ok"], false);
}
