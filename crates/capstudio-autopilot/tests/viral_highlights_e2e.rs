// SPDX-License-Identifier: Apache-2.0

use capstudio_autopilot::{
    HighlightSpanInput, ViralHighlightRequest, select_viral_highlights,
};

#[test]
fn wis_dp_selects_optimal_non_overlapping_highlights_with_cooldown() {
    let req = ViralHighlightRequest {
        candidates: vec![
            HighlightSpanInput {
                span_id: "c1_strong_hook".to_owned(),
                start_ms: 0,
                end_ms: 30_000,
                transcript_text: "Why do 90% of editors miss this 1 secret?".to_owned(),
                acoustic_excitement: 0.85,
                shot_boundary_score: 0.90,
                pause_filler_ratio: 0.05,
            },
            HighlightSpanInput {
                span_id: "c2_overlap_cold_start".to_owned(),
                start_ms: 15_000,
                end_ms: 45_000,
                transcript_text: "And then he showed a slow chart".to_owned(),
                acoustic_excitement: 0.40,
                shot_boundary_score: 0.30,
                pause_filler_ratio: 0.30,
            },
            HighlightSpanInput {
                span_id: "c3_after_cooldown".to_owned(),
                start_ms: 36_000,
                end_ms: 66_000,
                transcript_text: "How to cut render time by 3x without GPU glitches?".to_owned(),
                acoustic_excitement: 0.92,
                shot_boundary_score: 0.80,
                pause_filler_ratio: 0.04,
            },
            HighlightSpanInput {
                span_id: "c4_too_short".to_owned(),
                start_ms: 70_000,
                end_ms: 74_000,
                transcript_text: "Stop!".to_owned(),
                acoustic_excitement: 1.0,
                shot_boundary_score: 1.0,
                pause_filler_ratio: 0.0,
            },
        ],
        max_clips: 3,
        min_cooldown_ms: 5_000,
        target_clip_duration_ms: 30_000,
        min_clip_duration_ms: 10_000,
        max_clip_duration_ms: 90_000,
    };

    let plan_a = select_viral_highlights(&req).expect("wis dp ok");
    let plan_b = select_viral_highlights(&req).expect("deterministic ok");
    assert_eq!(plan_a, plan_b, "highlight selection must be bit-deterministic");
    assert_eq!(plan_a.evaluated_candidates, 3);
    assert_eq!(plan_a.selected_clips.len(), 2);
    assert_eq!(plan_a.selected_clips[0].span_id, "c1_strong_hook");
    assert_eq!(plan_a.selected_clips[1].span_id, "c3_after_cooldown");
    assert!(
        plan_a.selected_clips[1].start_ms >= plan_a.selected_clips[0].end_ms + req.min_cooldown_ms
    );
}

#[test]
fn invalid_highlight_request_fails_closed() {
    let empty = ViralHighlightRequest {
        candidates: Vec::new(),
        max_clips: 3,
        min_cooldown_ms: 1_000,
        target_clip_duration_ms: 30_000,
        min_clip_duration_ms: 10_000,
        max_clip_duration_ms: 60_000,
    };
    assert!(select_viral_highlights(&empty).is_err());
}
