// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for Milestone 35.3: word-level Action/FX cue binding,
//! voice-warp retiming, and Short-Blueprint-to-MultiRoll bridge lowering.

use capstudio_autopilot::{
    bind_word_action_cues, lower_short_blueprint_to_multi_roll, warp_cues_to_new_voice,
    ActionCueKind, AutopilotError, RollKind, RollLayoutMode, RollPacingPreset, ShortBeatInput,
    ShortLayoutMode, ShortToMultiRollRequest, WordActionRule, WordTimestamp,
};

fn wt(word: &str, start_ms: u64, end_ms: u64) -> WordTimestamp {
    WordTimestamp { word: word.to_owned(), start_ms, end_ms }
}

fn rule(word: &str, occ: usize, kind: ActionCueKind, off: i64, dur: u64, lbl: &str) -> WordActionRule {
    WordActionRule {
        trigger_word: word.to_owned(),
        occurrence: occ,
        kind,
        offset_ms: off,
        duration_ms: dur,
        label: lbl.to_owned(),
    }
}

fn sample_ref_words() -> Vec<WordTimestamp> {
    vec![
        wt("Watch", 0, 350),
        wt("this", 350, 620),
        wt("trick", 620, 1_050),
        wt("clap", 1_500, 1_850),
        wt("twice", 1_850, 2_250),
        wt("before", 2_400, 2_850),
        wt("the", 2_850, 3_050),
        wt("big", 3_050, 3_400),
        wt("drop", 3_400, 3_950),
        wt("and", 4_200, 4_500),
        wt("then", 4_500, 4_900),
        wt("Wait...", 4_900, 5_600),
        wt("CLAP!", 5_920, 6_400),
        wt("Boom!", 6_500, 7_200),
    ]
}

fn sample_short_beats() -> Vec<ShortBeatInput> {
    vec![
        ShortBeatInput {
            label: "hook".to_owned(),
            start_ms: 0,
            end_ms: 3_000,
            narration: "You have been editing shorts completely backwards!".to_owned(),
            tension_0_to_1: 0.9,
            visual_cue: Some("fast zoom into timeline".to_owned()),
            sfx_cue: Some("whoosh_hit".to_owned()),
        },
        ShortBeatInput {
            label: "setup".to_owned(),
            start_ms: 3_000,
            end_ms: 7_000,
            narration: "Watch what happens when we clap on the beat with exact timing.".to_owned(),
            tension_0_to_1: 0.7,
            visual_cue: Some("split comparison".to_owned()),
            sfx_cue: Some("clap_impact".to_owned()),
        },
        ShortBeatInput {
            label: "payoff".to_owned(),
            start_ms: 7_000,
            end_ms: 12_000,
            narration: "Every flash frame and freeze hit locks straight onto the voice.".to_owned(),
            tension_0_to_1: 0.95,
            visual_cue: Some("kinetic caption burst".to_owned()),
            sfx_cue: Some("boom_sub".to_owned()),
        },
    ]
}

#[test]
fn binds_case_insensitive_occurrence_and_clamps_negative_offsets() {
    let words = sample_ref_words();
    let rules = vec![
        rule("clap", 1, ActionCueKind::SfxImpact, 0, 250, "c_clap_sfx"),
        rule("ClAp", 1, ActionCueKind::FlashFrame, 0, 60, "a_clap_flash"),
        rule("clap?", 1, ActionCueKind::FreezeFrame, 0, 180, "b_clap_freeze"),
        rule("watch", 0, ActionCueKind::CameraPunchIn, -400, 300, "hook_punch_in"),
    ];

    let cues = bind_word_action_cues(&words, &rules).expect("cues should bind");
    assert_eq!(cues.len(), 4);
    assert_eq!((cues[0].label.as_str(), cues[0].time_ms, cues[0].end_ms), ("hook_punch_in", 0, 300));
    assert_eq!((cues[1].label.as_str(), cues[1].time_ms, cues[1].kind), ("a_clap_flash", 5_920, ActionCueKind::FlashFrame));
    assert_eq!((cues[2].label.as_str(), cues[2].time_ms, cues[2].kind), ("b_clap_freeze", 5_920, ActionCueKind::FreezeFrame));
    assert_eq!((cues[3].label.as_str(), cues[3].time_ms, cues[3].end_ms), ("c_clap_sfx", 5_920, 6_170));
    assert_eq!(cues[3].kind, ActionCueKind::SfxImpact);

    assert!(matches!(bind_word_action_cues(&[], &rules), Err(AutopilotError::InvalidJobSpec { .. })));
}

#[test]
fn warps_bound_cues_onto_faster_retimed_voice_take() {
    let ref_words = sample_ref_words();
    // Roughly 1.5x faster voice take with altered pacing on "CLAP!".
    let new_words = vec![
        wt("Watch", 0, 230),
        wt("this", 230, 410),
        wt("trick", 410, 700),
        wt("clap", 1_000, 1_230),
        wt("twice", 1_230, 1_500),
        wt("before", 1_600, 1_900),
        wt("the", 1_900, 2_030),
        wt("big", 2_030, 2_260),
        wt("drop", 2_260, 2_630),
        wt("and", 2_800, 3_000),
        wt("then", 3_000, 3_260),
        wt("wait", 3_260, 3_730),
        wt("clap", 3_950, 4_260),
        wt("boom", 4_330, 4_800),
    ];

    let rules = vec![
        rule("clap", 0, ActionCueKind::CaptionPop, 0, 200, "first_clap"),
        rule("clap", 1, ActionCueKind::FaceSwap { expression_id: 7 }, 0, 250, "second_clap_face"),
    ];
    let cues = bind_word_action_cues(&ref_words, &rules).expect("bound cues");

    let report = warp_cues_to_new_voice(&ref_words, &new_words, &cues).expect("warp succeeds");
    assert_eq!((report.ref_duration_ms, report.new_duration_ms), (7_200, 4_800));
    assert!(report.anchor_count >= 14);
    assert_eq!(report.warped_cues.len(), 2);
    assert_eq!((report.warped_cues[0].time_ms, report.warped_cues[1].time_ms), (1_000, 3_950));
    assert!(report.warped_cues[0].end_ms >= report.warped_cues[0].time_ms);
    assert!(report.warped_cues[1].end_ms >= report.warped_cues[1].time_ms);
    assert!(report.warped_cues[0].time_ms <= report.warped_cues[1].time_ms);
    assert_eq!(report.max_shift_ms, -1_970);
}

#[test]
fn lowers_short_blueprint_for_all_layouts_and_rejects_empty_beats() {
    let bound_cues = bind_word_action_cues(
        &sample_ref_words(),
        &[
            rule("clap", 0, ActionCueKind::SfxImpact, 0, 150, "early_clap"),
            rule("clap", 1, ActionCueKind::FlashFrame, 0, 60, "late_clap"),
        ],
    )
    .expect("cues");

    for (layout, preview_ms, expected_cues) in [
        (ShortLayoutMode::Full3DVertical, 5_000, 1),
        (ShortLayoutMode::GameplaySplitBottom, 10_000, 2),
        (ShortLayoutMode::ExplainerKinetic, 5_000, 1),
    ] {
        let req = ShortToMultiRollRequest {
            title: "Viral Editing Breakdown".to_owned(),
            layout,
            total_duration_ms: 12_000,
            beats: sample_short_beats(),
            bound_cues: bound_cues.clone(),
            prototype_preview_ms: preview_ms,
        };
        let bundle = lower_short_blueprint_to_multi_roll(&req).expect("lowering succeeds");
        assert_eq!(bundle.multi_roll_plan.preset, RollPacingPreset::ViralShort);
        assert_eq!(bundle.prototype_slice.preview_ms, preview_ms);
        assert_eq!(bundle.prototype_slice.cue_count, expected_cues);
        assert!(bundle.prototype_slice.clip_count >= 1);
        assert!(bundle.prototype_slice.passes_hook_coverage);
        assert!(bundle.pattern_interrupt_avg_ms > 0);

        if layout == ShortLayoutMode::GameplaySplitBottom {
            assert!(bundle.multi_roll_plan.placements.iter().filter(|p| p.roll_kind != RollKind::SRoll).all(|p| p.layout_mode == RollLayoutMode::SplitScreen));
        }
        if layout == ShortLayoutMode::ExplainerKinetic {
            assert!(bundle.multi_roll_plan.placements.iter().all(|p| p.roll_kind != RollKind::ARoll));
        }
    }

    let bad = ShortToMultiRollRequest {
        title: "Empty".to_owned(),
        layout: ShortLayoutMode::Full3DVertical,
        total_duration_ms: 12_000,
        beats: Vec::new(),
        bound_cues: Vec::new(),
        prototype_preview_ms: 5_000,
    };
    assert!(matches!(lower_short_blueprint_to_multi_roll(&bad), Err(AutopilotError::InvalidJobSpec { .. })));
}
