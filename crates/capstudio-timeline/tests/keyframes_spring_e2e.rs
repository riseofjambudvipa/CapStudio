// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_api::RationalTime;
use capstudio_timeline::{EasingCurve, Keyframe, KeyframeTrack};

fn rt(num: i64, den: i64) -> RationalTime {
    RationalTime::new(num, den).unwrap()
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
