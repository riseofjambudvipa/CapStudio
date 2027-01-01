// SPDX-License-Identifier: Apache-2.0
// Positive & negative regression tests for 1-Euro NaN resilience and DTW median kernel cap.

use capstudio_ai_offline::{
    median_filter_attention, plan_one_euro_reframe_916, OneEuroFilter, SubjectBoundingBox,
};

#[test]
fn one_euro_filter_and_reframe_resist_nan_poisoning() {
    let mut filter = OneEuroFilter::new(1.0, 0.05, 1.0).expect("valid filter");
    let _ = filter.filter(0.5, 1.0 / 30.0);
    // Negative: reset with NaN must be ignored, preserving finite state.
    filter.reset(f32::NAN);
    let out = filter.filter(0.6, 1.0 / 30.0);
    assert!(out.expect("finite output").is_finite());

    let detections = vec![
        Some(SubjectBoundingBox { x: 800.0, y: 200.0, width: 200.0, height: 400.0, confidence: 0.9 }),
        Some(SubjectBoundingBox { x: f32::NAN, y: f32::INFINITY, width: 200.0, height: 400.0, confidence: 0.9 }),
        Some(SubjectBoundingBox { x: 840.0, y: 200.0, width: 200.0, height: 400.0, confidence: 0.9 }),
    ];
    let shot_cuts = vec![false, false, false];
    let report = plan_one_euro_reframe_916(1920, 1080, &detections, &shot_cuts, 30.0, 1.0, 0.05)
        .expect("reframe plan should skip non-finite detections");
    assert_eq!(report.crops.len(), 3);
    assert!(report.crops.iter().all(|c| c.width > 0 && c.height > 0 && c.x + c.width <= 1920));
}

#[test]
fn dtw_median_filter_handles_normal_and_extreme_kernel_without_oom() {
    let weights = vec![0.1_f32, 0.9, 0.2, 0.8, 0.3, 0.7];
    // Positive: standard kernel 3.
    let smoothed = median_filter_attention(&weights, 2, 3, 3);
    assert_eq!(smoothed.len(), weights.len());

    // Negative: huge kernel must be capped without OOM panic.
    let capped = median_filter_attention(&weights, 2, 3, usize::MAX / 2);
    assert_eq!(capped.len(), weights.len());
    assert!(capped.iter().all(|v| v.is_finite()));
}
