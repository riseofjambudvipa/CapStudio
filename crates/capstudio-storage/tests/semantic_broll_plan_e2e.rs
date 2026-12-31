// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Positive and negative E2E tests for the IntelliSearch Semantic Auto-B-Roll
//! Cutaway Planner (`SigLIP 2` Apache-2.0 + FTS5 BM25 Hybrid RRF + beat snap).

use capstudio_storage::semantic_broll_plan::{
    BrollCandidate, BrollCueWindow, BrollPlanConfig, MAX_BROLL_RAM_MIB,
    plan_semantic_broll_cutaways, validate_broll_model_firewall,
};

fn sample_cues() -> Vec<BrollCueWindow> {
    vec![
        BrollCueWindow {
            cue_id: "cue_01".to_owned(),
            start_ms: 1_000,
            end_ms: 4_500,
            query_text: "golden hour mountain drone".to_owned(),
        },
        BrollCueWindow {
            cue_id: "cue_02".to_owned(),
            start_ms: 5_200,
            end_ms: 9_000,
            query_text: "espresso pour closeup".to_owned(),
        },
    ]
}

fn sample_candidates() -> Vec<BrollCandidate> {
    vec![
        BrollCandidate {
            media_id: "clip_drone_a".to_owned(),
            cue_id: "cue_01".to_owned(),
            clip_in_ms: 500,
            clip_duration_ms: 4_000,
            visual_cosine: 0.91,
            bm25_score: 7.4,
        },
        BrollCandidate {
            media_id: "clip_drone_b".to_owned(),
            cue_id: "cue_01".to_owned(),
            clip_in_ms: 0,
            clip_duration_ms: 3_500,
            visual_cosine: 0.60,
            bm25_score: 2.1,
        },
        BrollCandidate {
            media_id: "clip_drone_a".to_owned(),
            cue_id: "cue_02".to_owned(),
            clip_in_ms: 100,
            clip_duration_ms: 4_000,
            visual_cosine: 0.95,
            bm25_score: 9.0,
        },
        BrollCandidate {
            media_id: "clip_coffee_c".to_owned(),
            cue_id: "cue_02".to_owned(),
            clip_in_ms: 250,
            clip_duration_ms: 3_200,
            visual_cosine: 0.84,
            bm25_score: 8.2,
        },
    ]
}

#[test]
fn hybrid_rrf_beat_snap_and_dedup_emit_clean_cutaways() {
    let cfg = BrollPlanConfig::default();
    let beats = vec![1_080, 5_120, 8_000];
    let report = plan_semantic_broll_cutaways(&sample_cues(), &sample_candidates(), &beats, &cfg)
        .expect("valid semantic b-roll plan");

    assert!(!report.bypassed_zero_lsb);
    assert_eq!(report.cutaways.len(), 2);
    assert_eq!(report.cutaways[0].media_id, "clip_drone_a");
    assert_eq!(report.cutaways[0].timeline_start_ms, 1_080);
    assert!(report.cutaways[0].beat_snapped);
    // Deduplication prevents reusing clip_drone_a on cue_02.
    assert_eq!(report.cutaways[1].media_id, "clip_coffee_c");
    assert_eq!(report.cutaways[1].timeline_start_ms, 5_120);
    assert!(report.cutaways[1].beat_snapped);
    assert_eq!(report.beat_snapped_count, 2);
    assert!(report.cutaways[1].timeline_start_ms >= report.cutaways[0].timeline_end_ms + cfg.min_gap_ms);
    assert!(report.total_broll_ms >= 2_400);
}

#[test]
fn bypass_guarantees_exact_zero_lsb_no_op() {
    let cfg = BrollPlanConfig {
        bypass: true,
        ..BrollPlanConfig::default()
    };
    let report = plan_semantic_broll_cutaways(&sample_cues(), &sample_candidates(), &[1_050], &cfg)
        .expect("bypass plan succeeds");
    assert!(report.bypassed_zero_lsb);
    assert!(report.cutaways.is_empty());
    assert_eq!(report.total_broll_ms, 0);
    assert_eq!(report.beat_snapped_count, 0);
}

#[test]
fn firewall_blocks_noncommercial_gpl_and_homoglyph_models() {
    for (model, lic) in [
        ("apple/MobileCLIP-S2", "Apache-2.0"),
        ("EdgeSAM-Tiny", "MIT"),
        ("siglip2-base", "CC-BY-NC-4.0"),
        ("siglip2-base", "GPL-3.0"),
        ("siglip2-base", "AGPL-3.0"),
        ("siglip2-\u{0430}base", "Apache-2.0"),
        ("", "Apache-2.0"),
    ] {
        assert!(
            validate_broll_model_firewall(model, lic).is_err(),
            "expected firewall rejection for {model} ({lic})"
        );
    }
}

#[test]
fn rejects_ram_overflow_nan_scores_and_inverted_cue_windows() {
    let over_ram = BrollPlanConfig {
        estimated_ram_mib: MAX_BROLL_RAM_MIB + 1,
        ..BrollPlanConfig::default()
    };
    assert!(plan_semantic_broll_cutaways(&sample_cues(), &sample_candidates(), &[], &over_ram).is_err());

    let mut bad_cues = sample_cues();
    bad_cues[0].end_ms = bad_cues[0].start_ms;
    assert!(plan_semantic_broll_cutaways(&bad_cues, &sample_candidates(), &[], &BrollPlanConfig::default()).is_err());

    let mut bad_cands = sample_candidates();
    bad_cands[0].visual_cosine = f32::NAN;
    assert!(plan_semantic_broll_cutaways(&sample_cues(), &bad_cands, &[], &BrollPlanConfig::default()).is_err());
}
