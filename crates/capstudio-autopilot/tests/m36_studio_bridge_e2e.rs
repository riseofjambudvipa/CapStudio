// SPDX-License-Identifier: Apache-2.0

//! Integration tests for Milestone 36.3 (`studio_shot_bridge`).

use capstudio_autopilot::{
    ActionCueKind, AutopilotError, BoundActionCue, DuckingEnvelopeSpec, MediaQaInput, RollKind,
    ShotBridgeInput, StudioBridgeLayout, StudioBridgeRequest, StudioWorkflowStage,
    advance_studio_stage, can_resume_frame_cache, compute_render_cache_stamp,
    evaluate_media_qa_gate, lower_studio_shots_to_multi_roll,
};

fn shot(idx: usize, start_ms: u64, end_ms: u64, speaker: &str, text: &str, tension: f32) -> ShotBridgeInput {
    ShotBridgeInput {
        shot_index: idx,
        start_ms,
        end_ms,
        speaker_id: speaker.to_owned(),
        caption_text: text.to_owned(),
        tension_0_to_1: tension,
        is_clue_insert: false,
        sfx_cues: Vec::new(),
        ghost_voice_active: false,
        silence_drop_ms: 0,
    }
}

fn sample_shots() -> Vec<ShotBridgeInput> {
    let mut s0 = shot(0, 0, 2_500, "host", "Wait, listen to this hum.", 0.45);
    s0.sfx_cues.push("sub_boom".to_owned());
    let mut s1 = shot(1, 2_500, 5_500, "whisper", "Do not open port 44.", 0.85);
    s1.is_clue_insert = true;
    s1.sfx_cues.push("glitch_riser".to_owned());
    s1.ghost_voice_active = true;
    s1.silence_drop_ms = 400;
    let s2 = shot(2, 5_500, 8_000, "host", "The log updated itself.", 0.92);
    vec![s0, s1, s2]
}

#[test]
fn studio_shot_bridge_lowers_multi_speaker_shots_and_validates_inputs() {
    let req = StudioBridgeRequest {
        title: "Ghost in the Rack".to_owned(),
        total_duration_ms: 8_000,
        layout: StudioBridgeLayout::TechHorrorVertical9x16,
        shots: sample_shots(),
        bound_cues: vec![BoundActionCue {
            time_ms: 200,
            end_ms: 500,
            trigger_word: "wait".to_owned(),
            kind: ActionCueKind::CameraPunchIn,
            label: "hook_push".to_owned(),
        }],
        prototype_preview_ms: 5_000,
        ducking: DuckingEnvelopeSpec::default(),
    };

    let Ok(bundle) = lower_studio_shots_to_multi_roll(&req) else {
        panic!("expected valid studio bridge bundle");
    };
    assert_eq!(bundle.speaker_switch_count, 2);
    assert_eq!(bundle.ducking.duck_db, -10.0);
    assert_eq!(bundle.ducking.pre_roll_ms, 150);
    assert_eq!(bundle.ducking.release_ms, 350);
    assert!(bundle.prototype_slice.passes_hook_coverage);
    assert_eq!(bundle.prototype_slice.cue_count, 1);

    assert_eq!(
        bundle
            .multi_roll_plan
            .placements
            .iter()
            .filter(|p| p.roll_kind == RollKind::CRoll && p.trigger_keyword == "clue_insert")
            .count(),
        1
    );
    assert!(bundle.multi_roll_plan.placements.iter().any(|p| p.trigger_keyword == "ghost_voice"));
    assert!(bundle.multi_roll_plan.placements.iter().any(|p| p.trigger_keyword == "silence_drop"));
    assert_eq!(bundle.s_roll_sfx_count, bundle.multi_roll_plan.stats.s_roll_cue_count);

    // Negative validation cases.
    assert!(matches!(
        lower_studio_shots_to_multi_roll(&StudioBridgeRequest { shots: Vec::new(), ..req.clone() }),
        Err(AutopilotError::InvalidJobSpec { .. })
    ));
    assert!(matches!(
        lower_studio_shots_to_multi_roll(&StudioBridgeRequest { total_duration_ms: 0, ..req.clone() }),
        Err(AutopilotError::InvalidJobSpec { .. })
    ));
    assert!(matches!(
        lower_studio_shots_to_multi_roll(&StudioBridgeRequest {
            ducking: DuckingEnvelopeSpec { duck_db: 2.0, ..DuckingEnvelopeSpec::default() },
            ..req.clone()
        }),
        Err(AutopilotError::InvalidJobSpec { .. })
    ));
    let mut bad_shots = sample_shots();
    bad_shots[0].tension_0_to_1 = 1.5;
    assert!(matches!(
        lower_studio_shots_to_multi_roll(&StudioBridgeRequest { shots: bad_shots, ..req }),
        Err(AutopilotError::InvalidJobSpec { .. })
    ));
}

#[test]
fn workflow_state_machine_enforces_sequential_human_and_qa_gates() {
    use StudioWorkflowStage as S;
    assert!(matches!(
        advance_studio_stage(S::Init, S::ScriptApproved, true, true),
        Err(AutopilotError::InvalidStageTransition { .. })
    ));
    assert!(advance_studio_stage(S::ResearchVerified, S::ScriptApproved, false, true).is_err());
    assert!(advance_studio_stage(S::ScriptApproved, S::StyleSelected, false, true).is_err());
    assert!(advance_studio_stage(S::StyleSelected, S::StoryboardApproved, false, true).is_err());
    assert!(advance_studio_stage(S::Built, S::ReviewPassed, true, false).is_err());
    assert!(advance_studio_stage(S::ReviewPassed, S::MixedAndRendered, true, false).is_err());

    let mut cur = S::Init;
    for next in [
        S::ResearchVerified,
        S::ScriptApproved,
        S::StyleSelected,
        S::StoryboardApproved,
        S::Built,
        S::ReviewPassed,
        S::MixedAndRendered,
        S::Delivered,
    ] {
        assert_eq!(advance_studio_stage(cur, next, true, true), Ok(next));
        cur = next;
    }
    assert_eq!(cur, S::Delivered);
}

#[test]
fn render_cache_stamp_is_deterministic_and_detects_invalidation() {
    let (Ok(a), Ok(b), Ok(c), Ok(d)) = (
        compute_render_cache_stamp("scene_v1_spec", 1080, 1920, 30, 240),
        compute_render_cache_stamp("scene_v1_spec", 1080, 1920, 30, 240),
        compute_render_cache_stamp("scene_v2_spec", 1080, 1920, 30, 240),
        compute_render_cache_stamp("scene_v1_spec", 1080, 1920, 60, 240),
    ) else {
        panic!("expected valid cache stamps");
    };
    assert_eq!(a.spec_digest_hex.len(), 16);
    assert!(can_resume_frame_cache(&a, &b));
    assert!(!can_resume_frame_cache(&a, &c));
    assert!(!can_resume_frame_cache(&a, &d));
    assert!(compute_render_cache_stamp("", 1080, 1920, 30, 240).is_err());
    assert!(compute_render_cache_stamp("spec", 0, 1920, 30, 240).is_err());
}

#[test]
fn media_qa_gate_validates_delivery_thresholds_and_flash_allowlist() {
    let base = MediaQaInput {
        width: 1080,
        height: 1920,
        fps: 30,
        duration_ms: 1_000,
        actual_frames: 30,
        integrated_lufs: -14.0,
        true_peak_dbtp: -2.0,
        frame_mean_luma: vec![80.0, 82.0, 120.0, 81.0, 79.0],
        allow_flash_frames: vec![],
    };
    let Ok(spike_fail) = evaluate_media_qa_gate(&base) else {
        panic!("expected QA report");
    };
    assert!(!spike_fail.passed);
    assert_eq!(spike_fail.brightness_spike_indices, vec![2]);

    let Ok(allow_ok) = evaluate_media_qa_gate(&MediaQaInput { allow_flash_frames: vec![2], ..base.clone() }) else {
        panic!("expected allowlisted QA report");
    };
    assert!(allow_ok.passed);
    assert!(allow_ok.violations.is_empty());

    let Ok(bad) = evaluate_media_qa_gate(&MediaQaInput {
        width: 1920,
        height: 1080,
        actual_frames: 25,
        integrated_lufs: -10.5,
        true_peak_dbtp: -0.5,
        frame_mean_luma: vec![10.0, 80.0, 80.0],
        ..base
    }) else {
        panic!("expected failing QA report");
    };
    assert!(!bad.passed);
    assert_eq!(bad.dark_frame_indices, vec![0]);
    assert!(bad.violations.len() >= 5);
}
