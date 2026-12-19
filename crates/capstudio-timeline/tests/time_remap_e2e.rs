// SPDX-License-Identifier: Apache-2.0

// =============================================================================
// CapStudio — Time Remapping E2E Tests
// Module:      crates/capstudio-timeline/tests/time_remap_e2e.rs
// Purpose:     End-to-end positive and fail-closed negative tests for speed
//              ramping, Gauss-Legendre integration, freeze-frames, frame-pair
//              blend weights, and audio rate segment planning.
// License:     SPDX-License-Identifier: Apache-2.0
// Copyright:   2026 CapStudio Contributors
// =============================================================================

use capstudio_api::{ApiError, RationalTime};
use capstudio_timeline::{EasingCurve, SpeedRampCurve, SpeedRampPoint, TimeRemapMode};

fn rt(num: i64, den: i64) -> RationalTime {
    RationalTime::new(num, den).expect("valid rational time")
}

fn pt(t: i64, speed: f64, easing: EasingCurve) -> SpeedRampPoint {
    SpeedRampPoint {
        output_time: rt(t, 1),
        speed_multiplier: speed,
        easing,
    }
}

#[test]
fn constant_2x_doubles_source_time_and_computes_exact_frames() {
    let curve = SpeedRampCurve {
        points: vec![
            pt(0, 2.0, EasingCurve::Linear),
            pt(5, 2.0, EasingCurve::Linear),
        ],
        mode: TimeRemapMode::FrameBlend,
        preserve_audio_pitch: true,
        allow_reverse: false,
    };

    let plan = curve.plan_time_remap(30.0, 10.0, 11).unwrap();
    assert_eq!(plan.mode, TimeRemapMode::FrameBlend);
    assert!((plan.total_output_s - 5.0).abs() < 1e-12);
    assert!((plan.total_source_s - 10.0).abs() < 1e-6);
    assert_eq!(plan.samples.len(), 11);
    assert_eq!(plan.audio_segments.len(), 1);
    assert!((plan.audio_segments[0].avg_speed - 2.0).abs() < 1e-9);
    assert!((plan.audio_segments[0].tempo_ratio - 2.0).abs() < 1e-9);
    assert!(plan.audio_segments[0].preserve_pitch);

    for s in &plan.samples {
        assert!((s.source_time_s - 2.0 * s.output_time_s).abs() < 1e-6);
        assert!((s.instantaneous_speed - 2.0).abs() < 1e-9);
        assert!((s.pitch_ratio - 1.0).abs() < 1e-12);
    }

    // At 6fps with 121 samples over 5s: sample[1] is 1/24s -> src 1/12s -> frame 0.5
    let blend_plan = curve.plan_time_remap(6.0, 10.0, 121).unwrap();
    let s = &blend_plan.samples[1];
    assert_eq!(s.frame_a, 0);
    assert_eq!(s.frame_b, 1);
    assert!((s.blend_alpha - 0.5).abs() < 1e-5);
}

#[test]
fn cubic_bezier_speed_ramp_is_monotonic_with_piecewise_audio_segments() {
    let ease = EasingCurve::CubicBezier {
        x1: 0.42,
        y1: 0.0,
        x2: 0.58,
        y2: 1.0,
    };
    let curve = SpeedRampCurve {
        points: vec![
            pt(0, 1.0, ease),
            pt(2, 4.0, ease),
            pt(4, 0.5, EasingCurve::Linear),
        ],
        mode: TimeRemapMode::OpticalFlowHint,
        preserve_audio_pitch: false,
        allow_reverse: false,
    };

    let plan = curve.plan_time_remap(60.0, 12.0, 81).unwrap();
    assert_eq!(plan.audio_segments.len(), 2);

    for w in plan.samples.windows(2) {
        assert!(w[1].source_time_s > w[0].source_time_s);
    }
    for s in &plan.samples {
        assert!((s.pitch_ratio - s.instantaneous_speed).abs() < 1e-9);
    }

    assert!((plan.audio_segments[0].avg_speed - 2.5).abs() < 1e-4);
    assert!((plan.audio_segments[1].avg_speed - 2.25).abs() < 1e-4);
    assert!(!plan.audio_segments[0].preserve_pitch);
    assert!(!plan.audio_segments[1].preserve_pitch);
    assert!((plan.total_source_s - 9.5).abs() < 1e-4);
}

#[test]
fn freeze_frame_hold_keeps_source_time_constant() {
    let curve = SpeedRampCurve {
        points: vec![
            pt(0, 1.0, EasingCurve::Hold),
            pt(2, 0.0, EasingCurve::Hold),
            pt(5, 1.0, EasingCurve::Hold),
            pt(7, 1.0, EasingCurve::Linear),
        ],
        mode: TimeRemapMode::Nearest,
        preserve_audio_pitch: false,
        allow_reverse: false,
    };

    for t in [2.0, 3.5, 5.0] {
        assert!((curve.integrate_source_time(t).unwrap() - 2.0).abs() < 1e-12);
    }
    assert!((curve.integrate_source_time(7.0).unwrap() - 4.0).abs() < 1e-12);

    let plan = curve.plan_time_remap(24.0, 5.0, 15).unwrap();
    assert!((plan.audio_segments[1].avg_speed - 0.0).abs() < 1e-12);
    assert!((plan.audio_segments[1].tempo_ratio - 0.0).abs() < 1e-12);
}

#[test]
fn rejects_invalid_curves_and_plan_arguments() {
    let assert_inv = |points: Vec<SpeedRampPoint>, allow_reverse: bool| {
        let c = SpeedRampCurve {
            points,
            mode: TimeRemapMode::Nearest,
            preserve_audio_pitch: true,
            allow_reverse,
        };
        assert!(matches!(c.validate(), Err(ApiError::InvariantViolation(_))));
    };

    assert_inv(vec![], false);
    assert_inv(vec![pt(3, 1.0, EasingCurve::Linear), pt(1, 1.0, EasingCurve::Linear)], false);
    assert_inv(vec![pt(2, 1.0, EasingCurve::Linear), pt(2, 2.0, EasingCurve::Linear)], false);
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_inv(vec![pt(0, bad, EasingCurve::Linear), pt(2, 1.0, EasingCurve::Linear)], true);
    }
    assert_inv(vec![pt(0, -1.0, EasingCurve::Linear), pt(2, 1.0, EasingCurve::Linear)], false);
    assert_inv(vec![pt(0, 32.1, EasingCurve::Linear), pt(2, 1.0, EasingCurve::Linear)], false);

    let valid = SpeedRampCurve {
        points: vec![pt(0, 1.0, EasingCurve::Linear), pt(2, 1.0, EasingCurve::Linear)],
        mode: TimeRemapMode::FrameBlend,
        preserve_audio_pitch: true,
        allow_reverse: false,
    };
    for (fps, dur, count) in [(0.0, 5.0, 10), (-24.0, 5.0, 10), (24.0, 5.0, 1), (24.0, 5.0, 4097)] {
        assert!(matches!(valid.plan_time_remap(fps, dur, count), Err(ApiError::InvariantViolation(_))));
    }
}
