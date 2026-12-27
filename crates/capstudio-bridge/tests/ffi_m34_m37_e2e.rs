// SPDX-License-Identifier: Apache-2.0

//! Milestones 34.5–37.4 — End-to-End C-ABI FFI Tests for Symbols `#133–#146`.

use std::ffi::{CStr, CString};

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::{
    capstudio_aces2_dv_trim_json, capstudio_broadcast_r128_guard_json,
    capstudio_canvas_film_qa_json, capstudio_chat_edit_verifier_json,
    capstudio_code2video_archetype_json, capstudio_gameplay_story_blueprint_json,
    capstudio_proxy_conform_audit_json, capstudio_pse_gamut_qc_json,
    capstudio_studio_shot_bridge_json, capstudio_toon_horror_archetype_json,
    capstudio_toon_horror_studio_json, capstudio_video_md_ir_json,
    capstudio_word_sync_short_bridge_json, capstudio_writing_intelligence_json,
};
use serde_json::Value;

fn call_json(
    func: extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_char,
    payload: &str,
) -> Value {
    let cstr = CString::new(payload).expect("valid cstr");
    let raw = func(cstr.as_ptr());
    assert!(!raw.is_null());
    let text = unsafe { CStr::from_ptr(raw) }.to_str().expect("utf8").to_owned();
    unsafe { capstudio_string_free(raw) };
    serde_json::from_str(&text).expect("valid json")
}

#[test]
fn m34_ffi_symbols_133_to_136_succeed_and_guard_null() {
    let r133 = call_json(capstudio_pse_gamut_qc_json, "{}");
    assert_eq!(r133["ok"], true);
    assert_eq!(r133["data"]["gamut_passed"], true);

    let r134 = call_json(capstudio_aces2_dv_trim_json, "{}");
    assert_eq!(r134["ok"], true);
    assert_eq!(r134["data"]["wgsl_validated"], true);
    assert_eq!(r134["data"]["dv_valid"], true);

    let r134_xxe = call_json(
        capstudio_aces2_dv_trim_json,
        r#"{"raw_xml":"<!DOCTYPE foo><trim/>"}"#,
    );
    assert_eq!(r134_xxe["ok"], true);
    assert_eq!(r134_xxe["data"]["dv_valid"], false);

    let r135 = call_json(capstudio_broadcast_r128_guard_json, "{}");
    assert_eq!(r135["ok"], true);
    assert_eq!(r135["data"]["compliant"], true);

    let r136 = call_json(capstudio_proxy_conform_audit_json, "{}");
    assert_eq!(r136["ok"], true);
    assert_eq!(r136["data"]["all_frame_exact"], true);

    let null_ptr = capstudio_pse_gamut_qc_json(std::ptr::null());
    let err_text = unsafe { CStr::from_ptr(null_ptr) }.to_str().expect("utf8").to_owned();
    unsafe { capstudio_string_free(null_ptr) };
    assert!(err_text.contains(r#""ok":false"#));
}

#[test]
fn m35_ffi_symbols_137_to_139_succeed() {
    let r137 = call_json(capstudio_code2video_archetype_json, "{}");
    assert_eq!(r137["ok"], true);
    assert_eq!(r137["data"]["anti_slop_verified"], true);
    assert_eq!(r137["data"]["all_within_safe_zone"], true);

    let r138 = call_json(capstudio_gameplay_story_blueprint_json, "{}");
    assert_eq!(r138["ok"], true);
    assert!(r138["data"]["scene_count"].as_u64().unwrap_or(0) >= 2);

    let r139 = call_json(capstudio_word_sync_short_bridge_json, "{}");
    assert_eq!(r139["ok"], true);
    assert_eq!(r139["data"]["passes_hook_coverage"], true);
}

#[test]
fn m36_ffi_symbols_140_to_143_succeed() {
    let r140 = call_json(capstudio_writing_intelligence_json, "{}");
    assert_eq!(r140["ok"], true);
    assert_eq!(r140["data"]["voice_within_tolerance"], true);

    let r141 = call_json(capstudio_toon_horror_studio_json, "{}");
    assert_eq!(r141["ok"], true);
    assert_eq!(r141["data"]["dsl_valid"], true);
    assert_eq!(r141["data"]["consistency_violations"], 0);

    let r142 = call_json(capstudio_toon_horror_archetype_json, "{}");
    assert_eq!(r142["ok"], true);
    assert_eq!(r142["data"]["determinism_passed"], true);

    let r143 = call_json(capstudio_studio_shot_bridge_json, "{}");
    assert_eq!(r143["ok"], true);
    assert_eq!(r143["data"]["qa_passed"], true);
    assert_eq!(r143["data"]["cache_resumable"], true);
}

#[test]
fn m37_ffi_symbols_144_to_146_succeed() {
    let r144 = call_json(capstudio_video_md_ir_json, "{}");
    assert_eq!(r144["ok"], true);
    assert_eq!(r144["data"]["within_budget"], true);
    assert_eq!(r144["data"]["preflight_passed"], true);

    let r145 = call_json(capstudio_chat_edit_verifier_json, "{}");
    assert_eq!(r145["ok"], true);
    assert_eq!(r145["data"]["verified"], true);

    let r146 = call_json(capstudio_canvas_film_qa_json, "{}");
    assert_eq!(r146["ok"], true);
    assert_eq!(r146["data"]["collision_count"], 0);
    assert_eq!(r146["data"]["loop_seamless"], true);
}
