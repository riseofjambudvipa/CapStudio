// SPDX-License-Identifier: Apache-2.0
#![cfg(feature = "dhat-heap")]
//! Milestone 36 — `dhat-heap` Zero-Leak Gate across M36.1–M36.3 Engines.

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

#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn run_m36_cycle() {
    let text = "Why did 3 tiny edits double your watch time? Watch the next frame.";
    let _ = analyze_readability(text, ReadabilityTarget::HookGrade6);
    let _ = lint_anti_ai_writing(text, WritingModality::Spoken);
    let _ = audit_viral_hook(text, HookPlatform::ReelTikTok);
    let dna = extract_voice_dna("creator_m36", &[text], vec!["delve".to_owned()])
        .expect("extract voice DNA");
    let _ = enforce_voice_dna(&dna, text, 25.0);
    let _ = compile_studio_series_blueprint(&StudioSeriesRequest {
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
    });
    let _ = compile_toon_horror_archetype(&ToonHorrorArchetypeRequest {
        kind: ToonHorrorArchetypeKind::TechHorrorShadowReveal,
        title: "Room 404 Clue".to_owned(),
        primary_hex: "#181C2B".to_owned(),
        accent_hex: "#FF3B5C".to_owned(),
        caption_hex: "#FFFFFF".to_owned(),
        duration_sec: 10.0,
        fps: 24,
        character_step_fps: 12,
        tension_0_to_1: 0.8,
    });
    let _ = lower_studio_shots_to_multi_roll(&StudioBridgeRequest {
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
    });
    let _ = advance_studio_stage(
        StudioWorkflowStage::Init,
        StudioWorkflowStage::ResearchVerified,
        true,
        true,
    );
    let _ = compute_render_cache_stamp("ep1_v1", 1080, 1920, 24, 96);
    let _ = evaluate_media_qa_gate(&MediaQaInput {
        width: 1080,
        height: 1920,
        fps: 24,
        duration_ms: 4_000,
        actual_frames: 96,
        integrated_lufs: -16.0,
        true_peak_dbtp: -1.5,
        frame_mean_luma: vec![64.0, 68.0, 70.0],
        allow_flash_frames: Vec::new(),
    });
}

#[test]
fn m36_engines_have_zero_retained_heap_leaks() {
    run_m36_cycle();
    std::thread::sleep(std::time::Duration::from_millis(20));

    let report_path = std::env::temp_dir().join("capstudio-dhat-m36-heap.json");
    let _profiler = dhat::Profiler::builder().testing().file_name(report_path).build();
    {
        run_m36_cycle();
    }
    let stats = dhat::HeapStats::get();
    dhat::assert!(stats.total_blocks > 0);
    dhat::assert_eq!(stats.curr_blocks, 0);
    dhat::assert_eq!(stats.curr_bytes, 0);
}
