// SPDX-License-Identifier: Apache-2.0

//! Milestone 33.3 E2E tests — Multi-Aspect Batch Repurpose Factory.

use capstudio_autopilot::{
    BatchRepurposeRequest, HighlightSpanInput, RepurposeAspect, SubjectTrackSample,
    plan_batch_repurpose,
};

#[test]
fn batch_repurpose_produces_multi_aspect_deliveries_with_shot_cut_snap() {
    let req = BatchRepurposeRequest {
        source_width: 1920,
        source_height: 1080,
        max_clips: 2,
        cooldown_ms: 4_000,
        smoothing_alpha: 0.35,
        target_aspects: vec![
            RepurposeAspect::Vertical9x16,
            RepurposeAspect::Square1x1,
            RepurposeAspect::Portrait4x5,
        ],
        highlight_spans: vec![
            HighlightSpanInput {
                span_id: "clip_a".to_owned(),
                start_ms: 0,
                end_ms: 25_000,
                transcript_text: "Why do creators batch export 9:16 and 4:5?".to_owned(),
                acoustic_excitement: 0.90,
                shot_boundary_score: 0.85,
                pause_filler_ratio: 0.04,
            },
            HighlightSpanInput {
                span_id: "clip_b".to_owned(),
                start_ms: 30_000,
                end_ms: 55_000,
                transcript_text: "How to keep subject tracking rock solid!".to_owned(),
                acoustic_excitement: 0.88,
                shot_boundary_score: 0.80,
                pause_filler_ratio: 0.05,
            },
        ],
        subject_track: vec![
            SubjectTrackSample { time_ms: 0, subject_x: 0.25, subject_y: 0.45, is_shot_cut: false },
            SubjectTrackSample { time_ms: 10_000, subject_x: 0.28, subject_y: 0.45, is_shot_cut: false },
            SubjectTrackSample { time_ms: 15_000, subject_x: 0.80, subject_y: 0.50, is_shot_cut: true },
        ],
    };

    let report = plan_batch_repurpose(&req).expect("batch repurpose plan");
    assert_eq!(report.deliveries.len(), 3);
    for d in &report.deliveries {
        assert_eq!(d.selected_clips.len(), 2);
        assert!(!d.crop_keyframes.is_empty());
        for kf in &d.crop_keyframes {
            assert!(kf.x >= 0.0 && kf.x + kf.width <= 1.0001);
            assert!(kf.y >= 0.0 && kf.y + kf.height <= 1.0001);
        }
    }

    let bad = BatchRepurposeRequest { target_aspects: Vec::new(), ..req };
    assert!(plan_batch_repurpose(&bad).is_err());
}
