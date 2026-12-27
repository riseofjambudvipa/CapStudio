// SPDX-License-Identifier: Apache-2.0

//! Milestone 36.4 — CLI `m36-probe` Subcommand for Creator Writing Intelligence,
//! Toon/Horror Character-Consistent Series Studio, Stepped On-2s Determinism & Media QA Gate.

use capstudio_autopilot::{
    DuckingEnvelopeSpec, MediaQaInput, ShotBridgeInput, StudioBridgeLayout, StudioBridgeRequest,
    StudioWorkflowStage, advance_studio_stage, compute_render_cache_stamp, evaluate_media_qa_gate,
    lower_studio_shots_to_multi_roll,
};
use capstudio_code2video::{
    ToonHorrorArchetypeKind, ToonHorrorArchetypeRequest, compile_toon_horror_archetype,
};
use capstudio_skills::{
    CharacterBible, CharacterSpec, HookPlatform, ReadabilityTarget, StudioSeriesRequest,
    StudioShotInput, StudioStyleMode, WritingModality, analyze_readability, audit_viral_hook,
    compile_studio_series_blueprint, enforce_voice_dna, extract_voice_dna, lint_anti_ai_writing,
};
use serde_json::json;

/// Runs a deterministic end-to-end probe of all M36.1–M36.3 engines and returns JSON.
pub fn run_m36_probe() -> Result<String, String> {
    let text = "Why did 3 tiny edits double your watch time? Watch the next frame.";
    let read = analyze_readability(text, ReadabilityTarget::HookGrade6).map_err(|e| e.to_string())?;
    let anti_ai = lint_anti_ai_writing(text, WritingModality::Spoken).map_err(|e| e.to_string())?;
    let hook = audit_viral_hook(text, HookPlatform::ReelTikTok).map_err(|e| e.to_string())?;
    let dna = extract_voice_dna("creator_m36", &[text], vec!["delve".to_owned()])
        .map_err(|e| e.to_string())?;
    let drift = enforce_voice_dna(&dna, text, 25.0).map_err(|e| e.to_string())?;

    let series = compile_studio_series_blueprint(&StudioSeriesRequest {
        bible: CharacterBible {
            series_id: "room_404".to_owned(),
            style_mode: StudioStyleMode::TechHorror,
            characters: vec![CharacterSpec {
                character_id: "maya".to_owned(),
                display_name: "Maya".to_owned(),
                seed: 42,
                palette_primary_hex: "#181C2B".to_owned(),
                caption_color_hex: "#FFE066".to_owned(),
                default_expression_id: 1,
                voice_id: "maya_v1".to_owned(),
            }],
        },
        part_number: 1,
        total_parts: 3,
        rule_statement: "Never unlock room 404.".to_owned(),
        clue_object: "brass_key".to_owned(),
        shots: vec![StudioShotInput {
            speaker_id: "maya".to_owned(),
            visible_character_ids: vec!["maya".to_owned()],
            tts_text: "[whispers] Wait... look... quiet... now...".to_owned(),
            caption_dsl: "Look at the *key|now".to_owned(),
            duration_ms: 4_000,
            tension_0_to_1: 0.85,
            is_clue_insert: true,
            sfx_cues: vec!["creak".to_owned()],
        }],
        ghost_voice_cues: Vec::new(),
    })
    .map_err(|e| e.to_string())?;

    let arch = compile_toon_horror_archetype(&ToonHorrorArchetypeRequest {
        kind: ToonHorrorArchetypeKind::TechHorrorShadowReveal,
        title: "Room 404 Clue".to_owned(),
        primary_hex: "#181C2B".to_owned(),
        accent_hex: "#FF3B5C".to_owned(),
        caption_hex: "#FFFFFF".to_owned(),
        duration_sec: 10.0,
        fps: 24,
        character_step_fps: 12,
        tension_0_to_1: 0.8,
    })
    .map_err(|e| e.to_string())?;

    let bridge = lower_studio_shots_to_multi_roll(&StudioBridgeRequest {
        title: "Ep1".to_owned(),
        total_duration_ms: 4_000,
        layout: StudioBridgeLayout::TechHorrorVertical9x16,
        shots: vec![ShotBridgeInput {
            shot_index: 0,
            start_ms: 0,
            end_ms: 4_000,
            speaker_id: "maya".to_owned(),
            caption_text: "Look at the key".to_owned(),
            tension_0_to_1: 0.85,
            is_clue_insert: true,
            sfx_cues: vec!["creak".to_owned()],
            ghost_voice_active: false,
            silence_drop_ms: 200,
        }],
        bound_cues: Vec::new(),
        prototype_preview_ms: 4_000,
        ducking: DuckingEnvelopeSpec { duck_db: -10.0, pre_roll_ms: 80, release_ms: 200 },
    })
    .map_err(|e| e.to_string())?;
    let _stage = advance_studio_stage(
        StudioWorkflowStage::Init,
        StudioWorkflowStage::ResearchVerified,
        true,
        true,
    )
    .map_err(|e| e.to_string())?;
    let _stamp = compute_render_cache_stamp("ep1_v1", 1080, 1920, 24, 96)
        .map_err(|e| e.to_string())?;
    let qa = evaluate_media_qa_gate(&MediaQaInput {
        width: 1080,
        height: 1920,
        fps: 24,
        duration_ms: 4_000,
        actual_frames: 96,
        integrated_lufs: -16.0,
        true_peak_dbtp: -1.5,
        frame_mean_luma: vec![64.0, 68.0, 70.0],
        allow_flash_frames: Vec::new(),
    })
    .map_err(|e| e.to_string())?;

    Ok(json!({
        "ok": true,
        "command": "m36-probe",
        "fk_grade_level": read.fk_grade_level,
        "human_likeness": anti_ai.human_likeness_0_100,
        "hook_score": hook.score_0_100,
        "voice_within_tolerance": drift.within_tolerance,
        "consistency_violations": series.consistency_violations.len(),
        "determinism_passed": arch.determinism_passed,
        "s_roll_sfx_count": bridge.s_roll_sfx_count,
        "media_qa_passed": qa.passed,
    })
    .to_string())
}

/// Dispatches M36 CLI subcommands.
pub fn try_run_m36_command(subcommand: &str, _args: &[String]) -> Option<Result<(), String>> {
    if subcommand != "m36-probe" {
        return None;
    }
    Some(run_m36_probe().map(|out| println!("{out}")))
}
