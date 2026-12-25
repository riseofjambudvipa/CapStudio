// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for M29.1 Multi-Roll Director Engine (A-Roll, B-Roll, C-Roll,
//! V-Roll, S-Roll, J-Cut/L-Cut, and fail-closed validation).

use capstudio_autopilot::{
    plan_multi_roll, MultiRollRequest, RollCutStyle, RollKind, RollPacingPreset, RollScriptBeat,
};

fn sample_beats() -> Vec<RollScriptBeat> {
    vec![
        RollScriptBeat {
            start_ms: 0,
            end_ms: 3_000,
            text: "Hook: 3 editing secrets that double watch time in 2026".to_owned(),
            speaker_id: "host".to_owned(),
        },
        RollScriptBeat {
            start_ms: 3_000,
            end_ms: 6_500,
            text: "Watch the host reaction when we switch to B-Cam close detail".to_owned(),
            speaker_id: "guest".to_owned(),
        },
        RollScriptBeat {
            start_ms: 6_500,
            end_ms: 10_000,
            text: "Show studio footage of the timeline pacing vs old workflow".to_owned(),
            speaker_id: "host".to_owned(),
        },
        RollScriptBeat {
            start_ms: 10_000,
            end_ms: 14_000,
            text: "Step 2: stack 40% B-Roll and animated V-Roll callouts".to_owned(),
            speaker_id: "host".to_owned(),
        },
    ]
}

#[test]
fn viral_short_plans_all_five_rolls_and_jl_cuts_without_same_lane_overlap() {
    let plan = plan_multi_roll(&MultiRollRequest {
        title: "Creator Retention Playbook".to_owned(),
        preset: RollPacingPreset::ViralShort,
        total_duration_ms: 14_000,
        cadence_ms: None,
        has_talking_head_a_roll: true,
        enable_jl_cuts: true,
        enable_s_roll_sfx: true,
        beats: sample_beats(),
    })
    .expect("valid viral short multi-roll plan");

    assert_eq!(plan.aspect_ratio, "9:16");
    assert!(plan.placements.iter().any(|p| p.roll_kind == RollKind::ARoll));
    assert!(plan.placements.iter().any(|p| p.roll_kind == RollKind::BRoll));
    assert!(plan.placements.iter().any(|p| p.roll_kind == RollKind::CRoll));
    assert!(plan.placements.iter().any(|p| p.roll_kind == RollKind::VRoll));
    assert!(plan.placements.iter().any(|p| p.roll_kind == RollKind::SRoll));
    assert!(plan.stats.j_cut_count >= 1);
    assert!(plan.stats.l_cut_count >= 1);
    assert!(plan.stats.retention_score_0_100 >= 85);

    // Verify zero overlap on any individual track_index.
    for track in 1..=5_u8 {
        let mut lane: Vec<_> = plan
            .placements
            .iter()
            .filter(|p| p.track_index == track)
            .collect();
        lane.sort_by_key(|p| p.start_ms);
        for pair in lane.windows(2) {
            assert!(
                pair[0].end_ms <= pair[1].start_ms,
                "overlap on track {track}: {:?} vs {:?}",
                pair[0],
                pair[1]
            );
        }
    }
}

#[test]
fn faceless_explainer_omits_talking_head_a_roll_and_maximizes_b_and_v_rolls() {
    let plan = plan_multi_roll(&MultiRollRequest {
        title: "How Black Holes Bend Time".to_owned(),
        preset: RollPacingPreset::FacelessExplainer,
        total_duration_ms: 14_000,
        cadence_ms: Some(3_000),
        has_talking_head_a_roll: false,
        enable_jl_cuts: false,
        enable_s_roll_sfx: true,
        beats: sample_beats(),
    })
    .expect("valid faceless plan");

    assert_eq!(plan.aspect_ratio, "16:9");
    assert_eq!(plan.stats.a_roll_pct, 0.0);
    assert!(plan.stats.b_roll_pct > 50.0);
    assert!(plan.stats.v_roll_pct > 30.0);
    assert!(plan
        .placements
        .iter()
        .all(|p| p.cut_style != RollCutStyle::JCut && p.cut_style != RollCutStyle::LCut));
}

#[test]
fn multi_roll_rejects_invalid_inputs_fail_closed() {
    // Empty title
    assert!(plan_multi_roll(&MultiRollRequest {
        title: "   ".to_owned(),
        preset: RollPacingPreset::PodcastMultiCam,
        total_duration_ms: 10_000,
        cadence_ms: None,
        has_talking_head_a_roll: true,
        enable_jl_cuts: true,
        enable_s_roll_sfx: true,
        beats: sample_beats(),
    })
    .is_err());

    // Overlapping beats
    assert!(plan_multi_roll(&MultiRollRequest {
        title: "Overlap Test".to_owned(),
        preset: RollPacingPreset::YouTubeDocumentary,
        total_duration_ms: 10_000,
        cadence_ms: None,
        has_talking_head_a_roll: true,
        enable_jl_cuts: true,
        enable_s_roll_sfx: true,
        beats: vec![
            RollScriptBeat {
                start_ms: 0,
                end_ms: 4_000,
                text: "First beat".to_owned(),
                speaker_id: "host".to_owned(),
            },
            RollScriptBeat {
                start_ms: 3_500,
                end_ms: 7_000,
                text: "Overlapping second beat".to_owned(),
                speaker_id: "host".to_owned(),
            },
        ],
    })
    .is_err());
}
