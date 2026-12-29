// SPDX-License-Identifier: Apache-2.0

//! Milestone 35.4 — Panic-safe C-ABI FFI exports (`#137–#139`) for Code2Video 9:16 Archetypes +
//! Safe-Zone Contact Sheet, Viral Short Blueprint + `Motion.md` Policy Linter, and
//! Word-Level Action/FX Voice-Warp + Short-to-MultiRoll Bridge.

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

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

/// `#137` — Parametric 9:16 Code2Video Archetype Compiler & Safe-Zone Contact Sheet sampler.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_code2video_archetype_json(request_json: *const c_char) -> *mut c_char {
    run_guarded(request_json, |req| {
        let kind = match req.get("kind").and_then(Value::as_str).unwrap_or("lockstep_growth_graph") {
            "exploded_breakdown" => ArchetypeKind::ExplodedBreakdown6Layer,
            "binary_hairline_tree" => ArchetypeKind::BinaryHairlineTree,
            "flat_vector_scale" => ArchetypeKind::FlatVectorScaleCompare,
            "blocky_story_rig" => ArchetypeKind::BlockyStoryRig,
            _ => ArchetypeKind::LockstepGrowthGraph,
        };
        let arch_req = ArchetypeRequest {
            kind,
            title: req.get("title").and_then(Value::as_str).unwrap_or("Growth Curve 2026").to_owned(),
            labels: vec!["Q1".to_owned(), "Q2".to_owned(), "Q3".to_owned()],
            values: vec![12.0, 28.0, 64.0],
            duration_sec: req.get("duration_sec").and_then(Value::as_f64).unwrap_or(12.0) as f32,
            fps: req.get("fps").and_then(Value::as_u64).unwrap_or(30) as u32,
            accent_hex: req.get("accent_hex").and_then(Value::as_str).unwrap_or("#00E5FF").to_owned(),
        };
        let spec = compile_archetype(&arch_req).map_err(|e| e.to_string())?;
        let sheet = sample_contact_sheet(&spec.track, &spec.contact_sheet_times_sec)
            .map_err(|e| e.to_string())?;
        let all_safe = sheet.iter().all(|f| f.all_within_safe_zone);
        Ok(json!({
            "kind": format!("{:?}", spec.kind),
            "anti_slop_verified": spec.anti_slop_verified,
            "contact_sheet_frames": sheet.len(),
            "all_within_safe_zone": all_safe,
            "node_count": spec.track.nodes.len(),
        }))
    })
}

/// `#138` — Viral Short Gameplay/3D Story Blueprint + `Motion.md` Policy/Anti-Slop Linter.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_gameplay_story_blueprint_json(
    request_json: *const c_char,
) -> *mut c_char {
    run_guarded(request_json, |req| {
        let preset = match req.get("format").and_then(Value::as_str).unwrap_or("story_3d_20s") {
            "story_3d_44s" => ShortFormatPreset::Story3DVertical44s,
            "tiktok_rewards_62s" => ShortFormatPreset::TikTokRewards62s,
            "gameplay_split_bottom" => ShortFormatPreset::GameplaySplitBottom,
            "explainer_kinetic_6beat" => ShortFormatPreset::ExplainerKinetic6Beat,
            _ => ShortFormatPreset::Story3DVertical20s,
        };
        let story_req = GameplayStoryRequest {
            title: req.get("title").and_then(Value::as_str).unwrap_or("Midnight Vault Run").to_owned(),
            hook_formula: "Wait until door three opens".to_owned(),
            format: preset,
            language_code: req.get("language_code").and_then(Value::as_str).unwrap_or("en").to_owned(),
            target_duration_ms: req
                .get("target_duration_ms")
                .and_then(Value::as_u64)
                .unwrap_or(20_000),
            wpm_target: 165,
            includes_graphic_gaming_opening: false,
            young_character_distress: false,
            script_beats: vec![
                LlmScriptBeatInput {
                    beat_index: 0,
                    character_name: "Hero".to_owned(),
                    beat_role: "hook".to_owned(),
                    narration: "Never touch the red lever twice.".to_owned(),
                    visual_note: "Close-up spring punch".to_owned(),
                    face_expression_id: 2,
                    target_ms: Some(2_000),
                    sfx_hint: Some("whoosh_in".to_owned()),
                },
                LlmScriptBeatInput {
                    beat_index: 1,
                    character_name: "Hero".to_owned(),
                    beat_role: "payoff".to_owned(),
                    narration: "The floor opened in two seconds.".to_owned(),
                    visual_note: "Wide reveal".to_owned(),
                    face_expression_id: 5,
                    target_ms: Some(18_000),
                    sfx_hint: Some("boom_hit".to_owned()),
                },
            ],
            attributions: vec![AssetAttribution {
                asset_name: "Vault Props".to_owned(),
                author: "CapStudio CC0".to_owned(),
                license_spdx: "Apache-2.0".to_owned(),
                source_ref: "assets/props/vault.glb".to_owned(),
            }],
        };
        let bp = compile_gameplay_story_blueprint(&story_req).map_err(|e| e.to_string())?;
        Ok(json!({
            "title": bp.skill_id,
            "scene_count": bp.scenes.len(),
            "lint_finding_count": bp.lint_findings.len(),
            "motion_directive_count": bp.motion_spec.directives.len(),
            "prototype_preview_ms": bp.prototype_gate.preview_window_ms,
        }))
    })
}

/// `#139` — Word-Level Action/FX Cue Binder, Voice-Warp Retimer & Short-to-MultiRoll Bridge.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_word_sync_short_bridge_json(
    request_json: *const c_char,
) -> *mut c_char {
    run_guarded(request_json, |req| {
        let words_ref = vec![
            WordTimestamp { word: "Stop".to_owned(), start_ms: 0, end_ms: 400 },
            WordTimestamp { word: "and".to_owned(), start_ms: 420, end_ms: 700 },
            WordTimestamp { word: "boom".to_owned(), start_ms: 720, end_ms: 1_200 },
        ];
        let words_new = vec![
            WordTimestamp { word: "Stop".to_owned(), start_ms: 0, end_ms: 500 },
            WordTimestamp { word: "and".to_owned(), start_ms: 520, end_ms: 900 },
            WordTimestamp { word: "boom".to_owned(), start_ms: 950, end_ms: 1_600 },
        ];
        let rules = vec![WordActionRule {
            trigger_word: "boom".to_owned(),
            occurrence: 0,
            kind: ActionCueKind::SfxImpact,
            offset_ms: 0,
            duration_ms: 250,
            label: "impact_boom".to_owned(),
        }];
        let bound = bind_word_action_cues(&words_ref, &rules).map_err(|e| e.to_string())?;
        let warp =
            warp_cues_to_new_voice(&words_ref, &words_new, &bound).map_err(|e| e.to_string())?;
        let bridge_req = ShortToMultiRollRequest {
            title: req.get("title").and_then(Value::as_str).unwrap_or("Voice Warp Short").to_owned(),
            layout: ShortLayoutMode::Full3DVertical,
            total_duration_ms: 10_000,
            beats: vec![ShortBeatInput {
                label: "hook".to_owned(),
                start_ms: 0,
                end_ms: 5_000,
                narration: "Stop and boom!".to_owned(),
                tension_0_to_1: 0.9,
                visual_cue: Some("zoom_in".to_owned()),
                sfx_cue: Some("boom".to_owned()),
            }],
            bound_cues: warp.warped_cues.clone(),
            prototype_preview_ms: 5_000,
        };
        let bundle =
            lower_short_blueprint_to_multi_roll(&bridge_req).map_err(|e| e.to_string())?;
        Ok(json!({
            "bound_cue_count": bound.len(),
            "warped_cue_count": warp.warped_cues.len(),
            "max_shift_ms": warp.max_shift_ms,
            "passes_hook_coverage": bundle.prototype_slice.passes_hook_coverage,
            "pattern_interrupt_avg_ms": bundle.pattern_interrupt_avg_ms,
        }))
    })
}
