// SPDX-License-Identifier: Apache-2.0

//! Milestone 35.4 — CLI `m35-probe` Subcommand for Code2Video 9:16 Archetypes,
//! Gameplay/3D Viral Short Blueprints, and Word-Sync Voice-Warp Bridge.

use capstudio_autopilot::{
    ActionCueKind, ShortBeatInput, ShortLayoutMode, ShortToMultiRollRequest, WordActionRule,
    WordTimestamp, bind_word_action_cues, lower_short_blueprint_to_multi_roll,
    warp_cues_to_new_voice,
};
use capstudio_code2video::{
    ArchetypeKind, ArchetypeRequest, compile_archetype, sample_contact_sheet,
};
use capstudio_skills::{
    AssetAttribution, GameplayStoryRequest, LlmScriptBeatInput, ShortFormatPreset,
    compile_gameplay_story_blueprint,
};
use serde_json::json;

/// Runs a deterministic end-to-end probe of all M35.1–M35.3 engines and returns JSON.
pub fn run_m35_probe() -> Result<String, String> {
    let spec = compile_archetype(&ArchetypeRequest {
        kind: ArchetypeKind::LockstepGrowthGraph,
        title: "Creator Growth 2026".to_owned(),
        labels: vec!["Q1".to_owned(), "Q2".to_owned(), "Q3".to_owned()],
        values: vec![15.0, 42.0, 95.0],
        duration_sec: 12.0,
        fps: 30,
        accent_hex: "#00E5FF".to_owned(),
    })
    .map_err(|e| e.to_string())?;
    let sheet = sample_contact_sheet(&spec.track, &spec.contact_sheet_times_sec)
        .map_err(|e| e.to_string())?;

    let bp = compile_gameplay_story_blueprint(&GameplayStoryRequest {
        title: "Midnight Vault Run".to_owned(),
        hook_formula: "Never pull lever three".to_owned(),
        format: ShortFormatPreset::Story3DVertical20s,
        language_code: "en".to_owned(),
        target_duration_ms: 20_000,
        wpm_target: 165,
        includes_graphic_gaming_opening: false,
        young_character_distress: false,
        script_beats: vec![
            LlmScriptBeatInput {
                beat_index: 0,
                character_name: "Hero".to_owned(),
                beat_role: "hook".to_owned(),
                narration: "Never touch the red lever twice.".to_owned(),
                visual_note: "Spring punch".to_owned(),
                face_expression_id: 2,
                target_ms: Some(2_000),
                sfx_hint: Some("whoosh".to_owned()),
            },
            LlmScriptBeatInput {
                beat_index: 1,
                character_name: "Hero".to_owned(),
                beat_role: "payoff".to_owned(),
                narration: "The vault door opened instantly.".to_owned(),
                visual_note: "Wide reveal".to_owned(),
                face_expression_id: 5,
                target_ms: Some(18_000),
                sfx_hint: Some("boom".to_owned()),
            },
        ],
        attributions: vec![AssetAttribution {
            asset_name: "Vault".to_owned(),
            author: "CapStudio".to_owned(),
            license_spdx: "Apache-2.0".to_owned(),
            source_ref: "assets/vault.glb".to_owned(),
        }],
    })
    .map_err(|e| e.to_string())?;

    let w_ref = vec![
        WordTimestamp { word: "Stop".to_owned(), start_ms: 0, end_ms: 400 },
        WordTimestamp { word: "boom".to_owned(), start_ms: 420, end_ms: 900 },
    ];
    let w_new = vec![
        WordTimestamp { word: "Stop".to_owned(), start_ms: 0, end_ms: 500 },
        WordTimestamp { word: "boom".to_owned(), start_ms: 550, end_ms: 1_200 },
    ];
    let bound = bind_word_action_cues(
        &w_ref,
        &[WordActionRule {
            trigger_word: "boom".to_owned(),
            occurrence: 0,
            kind: ActionCueKind::SfxImpact,
            offset_ms: 0,
            duration_ms: 200,
            label: "boom_sfx".to_owned(),
        }],
    )
    .map_err(|e| e.to_string())?;
    let warp = warp_cues_to_new_voice(&w_ref, &w_new, &bound).map_err(|e| e.to_string())?;
    let bundle = lower_short_blueprint_to_multi_roll(&ShortToMultiRollRequest {
        title: "Voice Warp Short".to_owned(),
        layout: ShortLayoutMode::Full3DVertical,
        total_duration_ms: 10_000,
        beats: vec![ShortBeatInput {
            label: "hook".to_owned(),
            start_ms: 0,
            end_ms: 5_000,
            narration: "Stop boom".to_owned(),
            tension_0_to_1: 0.9,
            visual_cue: None,
            sfx_cue: None,
        }],
        bound_cues: warp.warped_cues.clone(),
        prototype_preview_ms: 5_000,
    })
    .map_err(|e| e.to_string())?;

    Ok(json!({
        "ok": true,
        "command": "m35-probe",
        "anti_slop_verified": spec.anti_slop_verified,
        "contact_sheet_safe": sheet.iter().all(|f| f.all_within_safe_zone),
        "story_scenes": bp.scenes.len(),
        "warped_cues": warp.warped_cues.len(),
        "passes_hook_coverage": bundle.prototype_slice.passes_hook_coverage,
    })
    .to_string())
}

/// Dispatches M35 CLI subcommands.
pub fn try_run_m35_command(subcommand: &str, _args: &[String]) -> Option<Result<(), String>> {
    if subcommand != "m35-probe" {
        return None;
    }
    Some(run_m35_probe().map(|out| println!("{out}")))
}
