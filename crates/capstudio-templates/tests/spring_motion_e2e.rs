// SPDX-License-Identifier: Apache-2.0

//! Milestone 33.1 E2E tests — Analytical Spring Physics & Shutter-Angle Motion Blur.

use capstudio_templates::{
    KineticGraphicKind, KineticMotionRequest, SpringConfig, SpringRegime, evaluate_kinetic_motion,
    evaluate_spring, is_within_vroll_safe_zone, validate_spring_config,
};

#[test]
fn spring_physics_matches_exact_analytical_vectors() {
    let under = SpringConfig {
        mass: 1.0,
        stiffness: 100.0,
        damping: 4.0,
        initial_pos: 0.0,
        initial_vel: 0.0,
        target: 1.0,
        ..SpringConfig::default()
    };
    let su = evaluate_spring(&under, 0.25).expect("underdamped spring");
    assert_eq!(su.regime, SpringRegime::Underdamped);
    assert!((su.position - 1.387_963).abs() < 1e-4, "pos={}", su.position);
    assert!((su.velocity - 3.950_437).abs() < 1e-4, "vel={}", su.velocity);

    let crit = SpringConfig { damping: 20.0, ..under };
    let sc = evaluate_spring(&crit, 0.25).expect("critical spring");
    assert_eq!(sc.regime, SpringRegime::CriticallyDamped);
    assert!((sc.position - 0.712_703).abs() < 1e-4, "pos={}", sc.position);
    assert!((sc.velocity - 2.052_125).abs() < 1e-4, "vel={}", sc.velocity);

    let over = SpringConfig { damping: 40.0, ..under };
    let so = evaluate_spring(&over, 0.25).expect("overdamped spring");
    assert_eq!(so.regime, SpringRegime::Overdamped);
    assert!((so.position - 0.448_647).abs() < 1e-4, "pos={}", so.position);
    assert!((so.velocity - 1.477_107).abs() < 1e-4, "vel={}", so.velocity);
}

#[test]
fn kinetic_motion_clamps_to_safe_zone_and_fails_closed() {
    let req = KineticMotionRequest {
        kind: KineticGraphicKind::SafeLowerThird,
        spring: SpringConfig {
            mass: 1.0,
            stiffness: 120.0,
            damping: 10.0,
            initial_pos: 0.0,
            initial_vel: 0.0,
            target: 1.0,
            ..SpringConfig::default()
        },
        time_sec: 0.18,
        fps: 60.0,
        shutter_angle_deg: 180.0,
        shutter_phase_deg: -90.0,
        blur_samples: 8,
        counter_target: 100.0,
    };
    let frame = evaluate_kinetic_motion(&req).expect("valid kinetic frame");
    assert_eq!(frame.blur_samples.len(), 8);
    assert!(is_within_vroll_safe_zone(frame.safe_rect));

    assert!(validate_spring_config(&SpringConfig { mass: 0.0, ..req.spring }).is_err());
    assert!(validate_spring_config(&SpringConfig { stiffness: f64::NAN, ..req.spring }).is_err());
    assert!(evaluate_spring(&req.spring, f64::NAN).is_err());
}
