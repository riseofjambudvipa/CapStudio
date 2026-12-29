// SPDX-License-Identifier: Apache-2.0

//! Milestone 36.4 — Panic-safe C-ABI FFI exports (`#140–#143`) for Creator Writing Intelligence,
//! Toon/Horror Character-Consistent Series Studio, Stepped On-2s Determinism Archetypes, and
//! Multi-Speaker Studio Shot Bridge + Pre-Delivery Media QA Gate.

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_autopilot::{
    DuckingEnvelopeSpec, MediaQaInput, ShotBridgeInput, StudioBridgeLayout, StudioBridgeRequest,
    StudioWorkflowStage, advance_studio_stage, can_resume_frame_cache, compute_render_cache_stamp,
    evaluate_media_qa_gate, lower_studio_shots_to_multi_roll,
};
use capstudio_code2video::{
    ToonHorrorArchetypeKind, ToonHorrorArchetypeRequest, compile_toon_horror_archetype,
    derive_entity_frame_seed, quantize_stepped_time,
};
use capstudio_skills::{
    CharacterBible, CharacterSpec, HookPlatform, ReadabilityTarget, StudioSeriesRequest,
    StudioShotInput, StudioStyleMode, WritingModality, analyze_readability, audit_viral_hook,
    compile_studio_series_blueprint, enforce_voice_dna, extract_voice_dna, lint_anti_ai_writing,
    sanitize_tts_vs_caption,
};
use serde_json::{Value, json};

use crate::ffi_abi::{error_json, into_c_string};
use crate::ffi_contract::MAX_FFI_PAYLOAD_BYTES;

fn read_input(raw: *const c_char) -> Result<Value, String> {
    if raw.is_null() {
        return Err("null request_json pointer".to_owned());
    }
    // SAFETY: Caller passes a valid non-null NUL-terminated C string pointer (checked before deref).
    let bytes = unsafe { CStr::from_ptr(raw) }.to_bytes();
    if bytes.is_empty() {
        return Err("empty request_json payload".to_owned());
    }
    if bytes.len() > MAX_FFI_PAYLOAD_BYTES {
        return Err("request_json exceeds 4 MiB limit".to_owned());
    }
    let text = std::str::from_utf8(bytes).map_err(|_| "invalid UTF-8 request_json".to_owned())?;
    serde_json::from_str::<Value>(text).map_err(|e| format!("malformed JSON: {e}"))
}

fn run_guarded<F>(request_json: *const c_char, f: F) -> *mut c_char
where
    F: FnOnce(Value) -> Result<Value, String>,
{
    let result = catch_unwind(AssertUnwindSafe(|| {
        let req = read_input(request_json)?;
        let data = f(req)?;
        Ok::<String, String>(json!({ "ok": true, "data": data }).to_string())
    }));
    match result {
        Ok(Ok(payload)) => into_c_string(&payload),
        Ok(Err(err)) => error_json(&err),
        Err(_) => error_json("panic intercepted at C-ABI boundary"),
    }
}

/// `#140` — Creator Writing Intelligence Suite (Readability, Anti-AI, Viral Hook & Voice DNA).
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_writing_intelligence_json(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let text = req
            .get("text")
            .and_then(Value::as_str)
            .unwrap_or("Why did 3 tiny edits double your watch time? Let us test it now.");
        let read = analyze_readability(text, ReadabilityTarget::HookGrade6)
            .map_err(|e| e.to_string())?;
        let anti_ai =
            lint_anti_ai_writing(text, WritingModality::Spoken).map_err(|e| e.to_string())?;
        let hook = audit_viral_hook(text, HookPlatform::ReelTikTok).map_err(|e| e.to_string())?;
        let samples = vec![text];
        let dna = extract_voice_dna("creator_default", &samples, vec!["delve".to_owned()])
            .map_err(|e| e.to_string())?;
        let drift = enforce_voice_dna(&dna, text, 25.0).map_err(|e| e.to_string())?;
        Ok(json!({
            "fk_grade_level": read.fk_grade_level,
            "passes_readability": read.passes_target,
            "human_likeness_0_100": anti_ai.human_likeness_0_100,
            "hook_score_0_100": hook.score_0_100,
            "voice_fidelity_0_100": drift.fidelity_score_0_100,
            "voice_within_tolerance": drift.within_tolerance,
        }))
    })
}

/// `#141` — Character-Consistent ToonShorts & Series Horror Blueprint + Caption DSL Sanitizer.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_toon_horror_studio_json(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let series_id = req.get("series_id").and_then(Value::as_str).unwrap_or("night_shift").to_owned();
        let bible = CharacterBible {
            series_id,
            style_mode: StudioStyleMode::TechHorror,
            characters: vec![CharacterSpec {
                character_id: "maya".to_owned(),
                display_name: "Maya".to_owned(),
                seed: 42,
                palette_primary_hex: "#1A1D2E".to_owned(),
                caption_color_hex: "#FFE066".to_owned(),
                default_expression_id: 1,
                voice_id: "maya_v1".to_owned(),
            }],
        };
        let sanitized = sanitize_tts_vs_caption("[whispers] Check the lock... now.", "Check the *lock|now");
        let series_req = StudioSeriesRequest {
            bible,
            part_number: 1,
            total_parts: 3,
            rule_statement: "Never answer room 404 after midnight.".to_owned(),
            clue_object: "brass_key".to_owned(),
            shots: vec![StudioShotInput {
                speaker_id: "maya".to_owned(),
                visible_character_ids: vec!["maya".to_owned()],
                tts_text: "[whispers] Check the lock... wait... quiet... now...".to_owned(),
                caption_dsl: "Check the *lock|now".to_owned(),
                duration_ms: 4_000,
                tension_0_to_1: 0.85,
                is_clue_insert: true,
                sfx_cues: vec!["door_creak".to_owned()],
            }],
            ghost_voice_cues: Vec::new(),
        };
        let bp = compile_studio_series_blueprint(&series_req).map_err(|e| e.to_string())?;
        Ok(json!({
            "series_id": bp.series_id,
            "end_card": bp.end_card,
            "consistency_violations": bp.consistency_violations.len(),
            "dsl_valid": sanitized.dsl_valid,
            "stripped_tag_count": sanitized.stripped_emotion_tags.len(),
            "total_duration_ms": bp.total_duration_ms,
        }))
    })
}

/// `#142` — Stepped On-2s Quantization, Determinism Gate & Toon/Horror 9:16 Archetype Compiler.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_toon_horror_archetype_json(
    request_json: *const c_char,
) -> *mut c_char {
    run_guarded(request_json, |req| {
        let kind = match req.get("kind").and_then(Value::as_str).unwrap_or("toon_dialogue_two_shot") {
            "clue_detail_insert" => ToonHorrorArchetypeKind::ClueDetailInsert,
            "tech_horror_shadow_reveal" => ToonHorrorArchetypeKind::TechHorrorShadowReveal,
            "folk_art_parallax_scroll" => ToonHorrorArchetypeKind::FolkArtParallaxScroll,
            _ => ToonHorrorArchetypeKind::ToonDialogueTwoShot,
        };
        let step_fps = req.get("character_step_fps").and_then(Value::as_u64).unwrap_or(12) as u32;
        let quantized = quantize_stepped_time(1.37, step_fps, 10.0).map_err(|e| e.to_string())?;
        let seed = derive_entity_frame_seed("scene_01", "maya", 16);
        let spec = compile_toon_horror_archetype(&ToonHorrorArchetypeRequest {
            kind,
            title: req.get("title").and_then(Value::as_str).unwrap_or("Room 404 Clue").to_owned(),
            primary_hex: "#181C2B".to_owned(),
            accent_hex: "#FF3B5C".to_owned(),
            caption_hex: "#FFFFFF".to_owned(),
            duration_sec: 10.0,
            fps: 24,
            character_step_fps: step_fps,
            tension_0_to_1: 0.75,
        })
        .map_err(|e| e.to_string())?;
        Ok(json!({
            "determinism_passed": spec.determinism_passed,
            "quantized_time_sec": quantized,
            "entity_seed": seed,
            "active_shader_count": spec.active_shaders.len(),
            "contact_sheet_count": spec.contact_sheet_times_sec.len(),
        }))
    })
}

/// `#143` — Multi-Speaker Studio Shot Bridge, 9-Stage Approval Machine & Pre-Delivery Media QA Gate.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_studio_shot_bridge_json(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let bridge = lower_studio_shots_to_multi_roll(&StudioBridgeRequest {
            title: req.get("title").and_then(Value::as_str).unwrap_or("Episode 1").to_owned(),
            total_duration_ms: 8_000,
            layout: StudioBridgeLayout::TechHorrorVertical9x16,
            shots: vec![ShotBridgeInput {
                shot_index: 0,
                start_ms: 0,
                end_ms: 4_000,
                speaker_id: "maya".to_owned(),
                caption_text: "Check the lock".to_owned(),
                tension_0_to_1: 0.8,
                is_clue_insert: true,
                sfx_cues: vec!["creak".to_owned()],
                ghost_voice_active: false,
                silence_drop_ms: 250,
            }],
            bound_cues: Vec::new(),
            prototype_preview_ms: 4_000,
            ducking: DuckingEnvelopeSpec { duck_db: -10.0, pre_roll_ms: 80, release_ms: 220 },
        })
        .map_err(|e| e.to_string())?;
        let next_stage = advance_studio_stage(
            StudioWorkflowStage::Init,
            StudioWorkflowStage::ResearchVerified,
            true,
            true,
        )
        .map_err(|e| e.to_string())?;
        let stamp = compute_render_cache_stamp("episode_1_v1", 1080, 1920, 24, 192)
            .map_err(|e| e.to_string())?;
        let qa = evaluate_media_qa_gate(&MediaQaInput {
            width: 1080,
            height: 1920,
            fps: 24,
            duration_ms: 8_000,
            actual_frames: 192,
            integrated_lufs: -16.0,
            true_peak_dbtp: -1.5,
            frame_mean_luma: vec![64.0, 68.0, 70.0, 66.0],
            allow_flash_frames: Vec::new(),
        })
        .map_err(|e| e.to_string())?;
        Ok(json!({
            "qa_passed": qa.passed,
            "next_stage": format!("{next_stage:?}"),
            "cache_resumable": can_resume_frame_cache(&stamp, &stamp),
            "s_roll_sfx_count": bridge.s_roll_sfx_count,
            "violation_count": qa.violations.len(),
        }))
    })
}
