// SPDX-License-Identifier: Apache-2.0
#![cfg(feature = "dhat-heap")]
//! Milestone 35 — `dhat-heap` Zero-Leak Gate across M35.1–M35.3 Engines.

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

#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn run_m35_cycle() {
    let spec = compile_archetype(&ArchetypeRequest {
        kind: ArchetypeKind::LockstepGrowthGraph,
        title: "Growth 2026".to_owned(),
        labels: vec!["Q1".to_owned(), "Q2".to_owned()],
        values: vec![10.0, 40.0],
        duration_sec: 10.0,
        fps: 30,
        accent_hex: "#00E5FF".to_owned(),
    })
    .expect("compile archetype");
    let _ = sample_contact_sheet(&spec.track, &spec.contact_sheet_times_sec);
    let _ = compile_gameplay_story_blueprint(&GameplayStoryRequest {
        title: "Vault Run".to_owned(),
        hook_formula: "Never pull lever three".to_owned(),
        format: ShortFormatPreset::Story3DVertical20s,
        language_code: "en".to_owned(),
        target_duration_ms: 20_000,
        wpm_target: 165,
        includes_graphic_gaming_opening: false,
        young_character_distress: false,
        script_beats: vec![LlmScriptBeatInput {
            beat_index: 0,
            character_name: "Hero".to_owned(),
            beat_role: "hook".to_owned(),
            narration: "Never touch the red lever.".to_owned(),
            visual_note: "Punch in".to_owned(),
            face_expression_id: 2,
            target_ms: Some(2_000),
            sfx_hint: Some("whoosh".to_owned()),
        }],
        attributions: vec![AssetAttribution {
            asset_name: "Vault".to_owned(),
            author: "CapStudio".to_owned(),
            license_spdx: "Apache-2.0".to_owned(),
            source_ref: "assets/vault.glb".to_owned(),
        }],
    });
    let w_ref = vec![WordTimestamp { word: "boom".to_owned(), start_ms: 0, end_ms: 500 }];
    let w_new = vec![WordTimestamp { word: "boom".to_owned(), start_ms: 0, end_ms: 800 }];
    let bound = bind_word_action_cues(
        &w_ref,
        &[WordActionRule {
            trigger_word: "boom".to_owned(),
            occurrence: 0,
            kind: ActionCueKind::SfxImpact,
            offset_ms: 0,
            duration_ms: 200,
            label: "boom".to_owned(),
        }],
    )
    .expect("bind word action cues");
    let warp = warp_cues_to_new_voice(&w_ref, &w_new, &bound).expect("warp cues");
    {
        let _ = lower_short_blueprint_to_multi_roll(&ShortToMultiRollRequest {
            title: "Warp".to_owned(),
            layout: ShortLayoutMode::Full3DVertical,
            total_duration_ms: 6_000,
            beats: vec![ShortBeatInput {
                label: "hook".to_owned(),
                start_ms: 0,
                end_ms: 3_000,
                narration: "boom".to_owned(),
                tension_0_to_1: 0.9,
                visual_cue: None,
                sfx_cue: None,
            }],
            bound_cues: warp.warped_cues,
            prototype_preview_ms: 5_000,
        });
    }
}

#[test]
fn m35_engines_have_zero_retained_heap_leaks() {
    run_m35_cycle();
    std::thread::sleep(std::time::Duration::from_millis(20));

    let report_path = std::env::temp_dir().join("capstudio-dhat-m35-heap.json");
    let _profiler = dhat::Profiler::builder().testing().file_name(report_path).build();
    {
        run_m35_cycle();
    }
    let stats = dhat::HeapStats::get();
    dhat::assert!(stats.total_blocks > 0);
    dhat::assert_eq!(stats.curr_blocks, 0);
    dhat::assert_eq!(stats.curr_bytes, 0);
}
