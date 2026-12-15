// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_api::{ApiError, Clip, CommandBus, RationalTime, TimelineCommand, Track, TrackKind};
use capstudio_timeline::{
    AnimatableProperty, EasingCurve, Keyframe, KeyframeCommand, KeyframeTrack, TimelineEngine,
    TimelineSnapshot,
};

fn rt(num: i64, den: i64) -> RationalTime {
    RationalTime::new(num, den).unwrap()
}

fn setup_engine_with_clip() -> TimelineEngine {
    let mut engine = TimelineEngine::new();
    engine
        .execute(TimelineCommand::AddTrack(Track {
            id: "v1".into(),
            name: "Main Video".into(),
            kind: TrackKind::Video,
        }))
        .unwrap();
    engine
        .execute(TimelineCommand::AddClip(Clip {
            id: "c1".into(),
            track_id: "v1".into(),
            asset_ref: "media://clip.mp4".into(),
            start: RationalTime::ZERO,
            duration: rt(10, 1),
            source_in: RationalTime::ZERO,
        }))
        .unwrap();
    engine
}

#[test]
fn boundary_clamping_hold_and_linear_interpolation() {
    let empty = KeyframeTrack::new();
    assert_eq!(empty.evaluate(rt(0, 1)), 0.0);
    assert_eq!(empty.evaluate(rt(5, 1)), 0.0);

    let mut track = KeyframeTrack::new();
    track
        .set_keyframe(Keyframe::new(rt(2, 1), 10.0, EasingCurve::Linear).unwrap())
        .unwrap();
    // Single keyframe clamps everywhere.
    assert_eq!(track.evaluate(rt(0, 1)), 10.0);
    assert_eq!(track.evaluate(rt(2, 1)), 10.0);
    assert_eq!(track.evaluate(rt(99, 1)), 10.0);

    // Add second keyframe with Hold, and third keyframe at t=8s.
    track
        .set_keyframe(Keyframe::new(rt(4, 1), 50.0, EasingCurve::Hold).unwrap())
        .unwrap();
    track
        .set_keyframe(Keyframe::new(rt(8, 1), 100.0, EasingCurve::Linear).unwrap())
        .unwrap();

    // Clamping before first and after last.
    assert_eq!(track.evaluate(rt(-1, 1)), 10.0);
    assert_eq!(track.evaluate(rt(1, 1)), 10.0);
    assert_eq!(track.evaluate(rt(8, 1)), 100.0);
    assert_eq!(track.evaluate(rt(20, 1)), 100.0);

    // Linear segment [2s, 4s]: 10 -> 50.
    assert!((track.evaluate(rt(3, 1)) - 30.0).abs() < 1e-12);

    // Hold segment [4s, 8s): stays at 50 until exact t=8s.
    assert_eq!(track.evaluate(rt(4, 1)), 50.0);
    assert_eq!(track.evaluate(rt(7_999, 1_000)), 50.0);
    assert_eq!(track.evaluate(rt(8, 1)), 100.0);
}

#[test]
fn kurbo_cubic_bezier_symmetry_monotonic_endpoints_and_precision() {
    // Symmetric CSS ease-in-out: (0.42, 0.0, 0.58, 1.0)
    let curve = EasingCurve::CubicBezier {
        x1: 0.42,
        y1: 0.0,
        x2: 0.58,
        y2: 1.0,
    };
    let track = KeyframeTrack::from_keyframes(vec![
        Keyframe::new(rt(0, 1), 0.0, curve).unwrap(),
        Keyframe::new(rt(1, 1), 100.0, EasingCurve::Linear).unwrap(),
    ])
    .unwrap();

    // Exact endpoints.
    assert_eq!(track.evaluate(rt(0, 1)), 0.0);
    assert_eq!(track.evaluate(rt(1, 1)), 100.0);

    // Exact midpoint symmetry: y(0.5) == 50.0 within 1e-6.
    let mid = track.evaluate(rt(1, 2));
    assert!(
        (mid - 50.0).abs() <= 1e-6,
        "expected symmetric midpoint 50.0, got {mid}"
    );

    // Full symmetry y(x) + y(1 - x) == 100.0 and monotonicity across 100 samples.
    let mut prev = -1.0_f64;
    for i in 0..=100_i64 {
        let v = track.evaluate(rt(i, 100));
        let mirror = track.evaluate(rt(100 - i, 100));
        assert!(
            ((v + mirror) - 100.0).abs() <= 1e-6,
            "symmetry broken at i={i}: {v} + {mirror} != 100"
        );
        assert!(
            v >= prev - 1e-12,
            "monotonicity broken at i={i}: {v} < {prev}"
        );
        prev = v;
    }

    // Degenerate flat-tangent curve (x1=1, y1=0, x2=0, y2=1) must still converge cleanly.
    let steep = EasingCurve::CubicBezier {
        x1: 1.0,
        y1: 0.0,
        x2: 0.0,
        y2: 1.0,
    };
    let steep_track = KeyframeTrack::from_keyframes(vec![
        Keyframe::new(rt(0, 1), 0.0, steep).unwrap(),
        Keyframe::new(rt(1, 1), 1.0, EasingCurve::Linear).unwrap(),
    ])
    .unwrap();
    let steep_mid = steep_track.evaluate(rt(1, 2));
    assert!((steep_mid - 0.5).abs() <= 1e-6);

    // Overshoot curve (y2 > 1.0) is permitted and exceeds target before settling.
    let overshoot = EasingCurve::CubicBezier {
        x1: 0.34,
        y1: 1.56,
        x2: 0.64,
        y2: 1.0,
    };
    let overshoot_track = KeyframeTrack::from_keyframes(vec![
        Keyframe::new(rt(0, 1), 0.0, overshoot).unwrap(),
        Keyframe::new(rt(1, 1), 1.0, EasingCurve::Linear).unwrap(),
    ])
    .unwrap();
    assert!(overshoot_track.evaluate(rt(1, 2)) > 1.0);
    assert_eq!(overshoot_track.evaluate(rt(1, 1)), 1.0);
}

#[test]
fn spring_underdamped_critically_damped_and_overdamped_convergence() {
    // 1. Underdamped (k=100, m=1, c=6 -> zeta = 0.3 < 1): overshoots 100.0 then settles.
    let under = KeyframeTrack::from_keyframes(vec![
        Keyframe::new(
            rt(0, 1),
            0.0,
            EasingCurve::Spring {
                stiffness: 100.0,
                damping: 6.0,
                mass: 1.0,
                initial_velocity: 0.0,
            },
        )
        .unwrap(),
        Keyframe::new(rt(10, 1), 100.0, EasingCurve::Linear).unwrap(),
    ])
    .unwrap();

    let mut max_under = 0.0_f64;
    for ms in 0..=2_000_i64 {
        let v = under.evaluate(rt(ms, 1_000));
        if v > max_under {
            max_under = v;
        }
    }
    assert!(
        max_under > 120.0,
        "underdamped spring should overshoot target 100.0, max={max_under}"
    );
    let settled_under = under.evaluate(rt(5, 1));
    assert!(
        (settled_under - 100.0).abs() < 1e-3,
        "underdamped spring should converge near 100.0 by 5s, got {settled_under}"
    );

    // 2. Critically damped (k=100, m=1, c=20 -> zeta = 1.0): monotonic, no overshoot.
    let critical = KeyframeTrack::from_keyframes(vec![
        Keyframe::new(
            rt(0, 1),
            0.0,
            EasingCurve::Spring {
                stiffness: 100.0,
                damping: 20.0,
                mass: 1.0,
                initial_velocity: 0.0,
            },
        )
        .unwrap(),
        Keyframe::new(rt(10, 1), 100.0, EasingCurve::Linear).unwrap(),
    ])
    .unwrap();

    let mut prev = -1.0_f64;
    for step in 0..=200_i64 {
        let v = critical.evaluate(rt(step, 50));
        assert!(v >= prev - 1e-12, "critically damped must be monotonic");
        assert!(v <= 100.0 + 1e-12, "critically damped must not overshoot");
        prev = v;
    }
    assert!((critical.evaluate(rt(3, 1)) - 100.0).abs() < 1e-6);

    // 3. Overdamped (k=100, m=1, c=40 -> zeta = 2.0 > 1): monotonic, slower than critical.
    let over = KeyframeTrack::from_keyframes(vec![
        Keyframe::new(
            rt(0, 1),
            0.0,
            EasingCurve::Spring {
                stiffness: 100.0,
                damping: 40.0,
                mass: 1.0,
                initial_velocity: 0.0,
            },
        )
        .unwrap(),
        Keyframe::new(rt(10, 1), 100.0, EasingCurve::Linear).unwrap(),
    ])
    .unwrap();

    let mut prev_over = -1.0_f64;
    for step in 0..=200_i64 {
        let v = over.evaluate(rt(step, 50));
        assert!(v >= prev_over - 1e-12, "overdamped must be monotonic");
        assert!(v <= 100.0 + 1e-12, "overdamped must not overshoot");
        prev_over = v;
    }
    // At t = 0.2s, overdamped lags behind critically damped.
    assert!(over.evaluate(rt(1, 5)) < critical.evaluate(rt(1, 5)));
    assert!((over.evaluate(rt(5, 1)) - 100.0).abs() < 1e-3);

    // 4. Verify initial_velocity matches finite-difference slope at t = 0+.
    let with_vel = KeyframeTrack::from_keyframes(vec![
        Keyframe::new(
            rt(0, 1),
            0.0,
            EasingCurve::Spring {
                stiffness: 100.0,
                damping: 12.0,
                mass: 1.0,
                initial_velocity: 250.0,
            },
        )
        .unwrap(),
        Keyframe::new(rt(5, 1), 100.0, EasingCurve::Linear).unwrap(),
    ])
    .unwrap();
    let eps = 1e-6_f64;
    let v_eps = with_vel.evaluate(rt(1, 1_000_000));
    let slope = (v_eps - 0.0) / eps;
    assert!(
        (slope - 250.0).abs() < 0.1,
        "initial velocity mismatch: expected ~250, got {slope}"
    );
}

#[test]
fn spring_o1_random_access_scrub_parity() {
    let track = KeyframeTrack::from_keyframes(vec![
        Keyframe::new(
            rt(0, 1),
            10.0,
            EasingCurve::Spring {
                stiffness: 180.0,
                damping: 14.0,
                mass: 1.2,
                initial_velocity: 40.0,
            },
        )
        .unwrap(),
        Keyframe::new(rt(4, 1), 240.0, EasingCurve::Linear).unwrap(),
    ])
    .unwrap();

    // Forward pass across 120 NTSC frames.
    let times: Vec<RationalTime> = (0..120_i64)
        .map(|f| RationalTime::from_frames(f, 30_000, 1_001).unwrap())
        .collect();
    let forward: Vec<f64> = times.iter().map(|&t| track.evaluate(t)).collect();

    // Reverse scrub pass must be bit-for-bit identical.
    for (idx, &t) in times.iter().enumerate().rev() {
        assert_eq!(track.evaluate(t).to_bits(), forward[idx].to_bits());
    }

    // Deterministic pseudo-random jump order must be bit-for-bit identical.
    let jump_indices = [119, 0, 57, 12, 103, 44, 88, 3, 71, 29, 95, 1];
    for idx in jump_indices {
        assert_eq!(track.evaluate(times[idx]).to_bits(), forward[idx].to_bits());
    }
}

#[test]
fn rejects_nan_inf_invalid_bezier_and_invalid_spring_parameters() {
    // NaN / Inf keyframe values.
    for bad_val in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(matches!(
            Keyframe::new(rt(0, 1), bad_val, EasingCurve::Linear),
            Err(ApiError::InvariantViolation(_))
        ));
    }

    // Invalid CubicBezier x1/x2 outside [0, 1] or non-finite control points.
    let bad_beziers = [
        EasingCurve::CubicBezier { x1: -0.01, y1: 0.0, x2: 0.5, y2: 1.0 },
        EasingCurve::CubicBezier { x1: 1.01, y1: 0.0, x2: 0.5, y2: 1.0 },
        EasingCurve::CubicBezier { x1: 0.5, y1: 0.0, x2: -0.1, y2: 1.0 },
        EasingCurve::CubicBezier { x1: 0.5, y1: 0.0, x2: 1.5, y2: 1.0 },
        EasingCurve::CubicBezier { x1: f64::NAN, y1: 0.0, x2: 0.5, y2: 1.0 },
        EasingCurve::CubicBezier { x1: 0.5, y1: f64::INFINITY, x2: 0.5, y2: 1.0 },
    ];
    for curve in bad_beziers {
        assert!(matches!(
            Keyframe::new(rt(0, 1), 1.0, curve),
            Err(ApiError::InvariantViolation(_))
        ));
    }

    // Invalid Spring parameters: non-positive stiffness/mass, negative damping, NaN/Inf.
    let bad_springs = [
        EasingCurve::Spring { stiffness: 0.0, damping: 10.0, mass: 1.0, initial_velocity: 0.0 },
        EasingCurve::Spring { stiffness: -50.0, damping: 10.0, mass: 1.0, initial_velocity: 0.0 },
        EasingCurve::Spring { stiffness: 100.0, damping: 10.0, mass: 0.0, initial_velocity: 0.0 },
        EasingCurve::Spring { stiffness: 100.0, damping: 10.0, mass: -1.0, initial_velocity: 0.0 },
        EasingCurve::Spring { stiffness: 100.0, damping: -0.1, mass: 1.0, initial_velocity: 0.0 },
        EasingCurve::Spring { stiffness: f64::NAN, damping: 10.0, mass: 1.0, initial_velocity: 0.0 },
        EasingCurve::Spring { stiffness: 100.0, damping: 10.0, mass: 1.0, initial_velocity: f64::INFINITY },
    ];
    for curve in bad_springs {
        assert!(matches!(
            Keyframe::new(rt(0, 1), 1.0, curve),
            Err(ApiError::InvariantViolation(_))
        ));
    }

    // Duplicate timestamps rejected in from_keyframes.
    let dup = KeyframeTrack::from_keyframes(vec![
        Keyframe::new(rt(1, 2), 1.0, EasingCurve::Linear).unwrap(),
        Keyframe::new(rt(2, 4), 2.0, EasingCurve::Linear).unwrap(),
    ]);
    assert!(matches!(dup, Err(ApiError::InvariantViolation(_))));
}

#[test]
fn timeline_engine_keyframe_atomic_undo_redo_and_snapshot_serialization() {
    let mut engine = setup_engine_with_clip();
    let baseline_snapshot = engine.snapshot().clone();

    // Negative: setting or removing a keyframe on an unknown clip fails with NotFound.
    assert!(matches!(
        engine.execute_keyframe(KeyframeCommand::SetKeyframe {
            clip_id: "missing".into(),
            property: AnimatableProperty::Opacity,
            keyframe: Keyframe::new(rt(0, 1), 1.0, EasingCurve::Linear).unwrap(),
        }),
        Err(ApiError::NotFound(_))
    ));

    // Grouped multi-property animation edit (1-click Undo/Redo).
    engine
        .execute(TimelineCommand::BeginGroup {
            label: "caption-bounce-entrance".into(),
        })
        .unwrap();

    let props = [
        (AnimatableProperty::PosX, 0.0, 120.0),
        (AnimatableProperty::PosY, 50.0, 0.0),
        (AnimatableProperty::ScaleX, 0.5, 1.0),
        (AnimatableProperty::ScaleY, 0.5, 1.0),
        (AnimatableProperty::RotationDeg, -15.0, 0.0),
        (AnimatableProperty::Opacity, 0.0, 1.0),
        (AnimatableProperty::CaptionBounce, 0.0, 1.0),
    ];

    for (prop, start_val, end_val) in props {
        engine
            .execute_keyframe(KeyframeCommand::SetKeyframe {
                clip_id: "c1".into(),
                property: prop,
                keyframe: Keyframe::new(
                    rt(0, 1),
                    start_val,
                    EasingCurve::Spring {
                        stiffness: 220.0,
                        damping: 18.0,
                        mass: 1.0,
                        initial_velocity: 0.0,
                    },
                )
                .unwrap(),
            })
            .unwrap();
        engine
            .execute_keyframe(KeyframeCommand::SetKeyframe {
                clip_id: "c1".into(),
                property: prop,
                keyframe: Keyframe::new(rt(2, 1), end_val, EasingCurve::Linear).unwrap(),
            })
            .unwrap();
    }
    engine.execute(TimelineCommand::CommitGroup).unwrap();

    let animated_snapshot = engine.snapshot().clone();
    assert_eq!(animated_snapshot.keyframe_tracks["c1"].len(), 7);
    assert!(
        engine
            .evaluate_property("c1", AnimatableProperty::CaptionBounce, rt(1, 2))
            .unwrap()
            .unwrap()
            > 0.0
    );

    // JSON snapshot serialization roundtrip preserves all keyframe tracks identically.
    let json = serde_json::to_string(&animated_snapshot).unwrap();
    let decoded: TimelineSnapshot = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, animated_snapshot);

    // 1-click Undo reverts all 14 keyframes atomically back to baseline.
    engine.execute(TimelineCommand::Undo).unwrap();
    assert_eq!(engine.snapshot(), &baseline_snapshot);
    assert_eq!(
        engine
            .evaluate_property("c1", AnimatableProperty::CaptionBounce, rt(1, 2))
            .unwrap(),
        None
    );

    // 1-click Redo restores all 7 animated properties identically.
    engine.execute(TimelineCommand::Redo).unwrap();
    assert_eq!(engine.snapshot(), &animated_snapshot);

    // Standalone RemoveKeyframe + Undo/Redo roundtrip.
    engine
        .execute_keyframe(KeyframeCommand::RemoveKeyframe {
            clip_id: "c1".into(),
            property: AnimatableProperty::Opacity,
            time: rt(2, 1),
        })
        .unwrap();
    assert_eq!(
        engine
            .snapshot()
            .keyframe_track("c1", AnimatableProperty::Opacity)
            .unwrap()
            .len(),
        1
    );
    engine.execute(TimelineCommand::Undo).unwrap();
    assert_eq!(engine.snapshot(), &animated_snapshot);

    // Removing a clip cleans up its keyframe tracks, and Undo restores both clip + keyframes.
    engine
        .execute(TimelineCommand::RemoveClip {
            clip_id: "c1".into(),
        })
        .unwrap();
    assert!(!engine.snapshot().keyframe_tracks.contains_key("c1"));
    engine.execute(TimelineCommand::Undo).unwrap();
    assert_eq!(engine.snapshot(), &animated_snapshot);
}
