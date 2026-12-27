// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for Milestone 35.2: pure-time choreography, analytical curves,
//! safe-zone contact-sheet sampling, parametric 9:16 archetypes, and fingerprint sensitivity.

use capstudio_code2video::{
    ArchetypeKind, ArchetypeRequest, ChartDatum, ChoreographyNode, Code2VideoError,
    CompiledSceneProgram, ElementKind, EntranceKind, ExitKind, MotionCurve, SceneElement,
    SceneProgram, StickmanGesture, VROLL_SAFE_X_MAX, VROLL_SAFE_X_MIN, VROLL_SAFE_Y_MAX,
    VROLL_SAFE_Y_MIN, compile_archetype, evaluate_node_at_time, parallel, sample_contact_sheet,
    sequence, stagger,
};

#[test]
fn new_motion_curves_satisfy_boundaries_and_three_spring_regimes() {
    let curves = [
        MotionCurve::EaseInOutCubic,
        MotionCurve::EaseOutExpo,
        MotionCurve::EaseOutBack { overshoot: 1.70158 },
        MotionCurve::CubicBezier { x1: 0.25, y1: 0.1, x2: 0.25, y2: 1.0 },
        MotionCurve::AnalyticalSpring { stiffness: 200.0, damping: 10.0, mass: 1.0 },
        MotionCurve::AnalyticalSpring { stiffness: 225.0, damping: 30.0, mass: 1.0 },
        MotionCurve::AnalyticalSpring { stiffness: 100.0, damping: 40.0, mass: 1.0 },
    ];
    for curve in curves {
        let (v0, vm, v1) = (
            curve.evaluate(0.0).expect("t=0"),
            curve.evaluate(0.5).expect("t=0.5"),
            curve.evaluate(1.0).expect("t=1"),
        );
        assert!(v0.abs() < 1e-4, "t=0 for {curve:?}: {v0}");
        assert!(vm.is_finite(), "t=0.5 for {curve:?}");
        assert!((v1 - 1.0).abs() < 0.08, "t=1 for {curve:?}: {v1}");
    }
    assert!(matches!(
        MotionCurve::AnalyticalSpring { stiffness: 100.0, damping: 10.0, mass: 0.0 }.evaluate(0.5),
        Err(Code2VideoError::InvalidMotionCurve { .. })
    ));
    let extreme = MotionCurve::AnalyticalSpring { stiffness: 1_000_000.0, damping: 5000.0, mass: 1.0 };
    let val = extreme.evaluate(1.0).expect("underflow-safe eval");
    assert!(val.is_finite() && (val - 1.0).abs() < 1e-3);
}

#[test]
fn pure_time_random_seek_is_bit_identical() {
    let node = ChoreographyNode {
        id: "hero".to_owned(),
        start_frame: 10,
        duration_frames: 90,
        base_x: 0.45,
        base_y: 0.40,
        curve: MotionCurve::AnalyticalSpring { stiffness: 220.0, damping: 18.0, mass: 1.0 },
        entrance: EntranceKind::PopSpring,
        exit: ExitKind::ShrinkOut,
        safe_zone_clamp: true,
    };
    let ord: Vec<_> = [0.1, 1.0, 2.5]
        .iter()
        .map(|&t| evaluate_node_at_time(&node, t, 30, true).expect("ord"))
        .collect();
    let scr: Vec<_> = [2.5, 0.1, 1.0, 2.5]
        .iter()
        .map(|&t| evaluate_node_at_time(&node, t, 30, true).expect("scr"))
        .collect();
    assert_eq!(scr[1], ord[0]);
    assert_eq!(scr[2], ord[1]);
    assert_eq!(scr[0], ord[2]);
    assert_eq!(scr[3], ord[2]);
}

#[test]
fn combinators_and_contact_sheet_enforce_vertical_safe_zone() {
    let mk = |id: &str, bx: f32, by: f32| ChoreographyNode {
        id: id.to_owned(),
        start_frame: 0,
        duration_frames: 60,
        base_x: bx,
        base_y: by,
        curve: MotionCurve::EaseOutCubic,
        entrance: EntranceKind::SlideUp,
        exit: ExitKind::FadeOut,
        safe_zone_clamp: true,
    };
    let seq = sequence(30, true, vec![mk("a", 0.01, 0.02), mk("b", 0.99, 0.99)], 10);
    assert_eq!((seq.nodes[0].start_frame, seq.nodes[1].start_frame, seq.total_frames), (0, 70, 130));
    let stg = stagger(30, true, vec![mk("a", 0.4, 0.4), mk("b", 0.4, 0.5)], 15);
    assert_eq!((stg.nodes[0].start_frame, stg.nodes[1].start_frame, stg.total_frames), (0, 15, 75));
    let par = parallel(30, true, vec![mk("a", 0.0, 0.0), mk("b", 1.0, 1.0)]);
    assert_eq!((par.nodes[0].start_frame, par.nodes[1].start_frame, par.total_frames), (0, 0, 60));

    let sheet = sample_contact_sheet(&par, &[0.5, 1.0]).expect("contact sheet");
    assert_eq!(sheet.len(), 2);
    for frame in &sheet {
        assert_eq!(frame.active_node_count, 2);
        assert!(frame.all_within_safe_zone);
        for (_, tf) in &frame.transforms {
            assert!(tf.x >= VROLL_SAFE_X_MIN - 1e-5 && tf.x <= VROLL_SAFE_X_MAX + 1e-5);
            assert!(tf.y >= VROLL_SAFE_Y_MIN - 1e-5 && tf.y <= VROLL_SAFE_Y_MAX + 1e-5);
        }
    }
}

#[test]
fn all_five_archetypes_compile_and_reject_empty_graph_values() {
    for kind in [
        ArchetypeKind::ExplodedBreakdown6Layer,
        ArchetypeKind::LockstepGrowthGraph,
        ArchetypeKind::BinaryHairlineTree,
        ArchetypeKind::FlatVectorScaleCompare,
        ArchetypeKind::BlockyStoryRig,
    ] {
        let req = ArchetypeRequest {
            kind,
            title: "Deterministic GPU Pipeline".to_owned(),
            labels: vec!["Stage A".to_owned(), "Stage B".to_owned()],
            values: vec![12.5, 48.0],
            duration_sec: 8.0,
            fps: 30,
            accent_hex: "#00D4FF".to_owned(),
        };
        let spec = compile_archetype(&req).expect("archetype compile");
        assert!(spec.anti_slop_verified);
        assert_eq!((spec.program.width, spec.program.height), (1080, 1920));
        assert_eq!(spec.contact_sheet_times_sec.len(), 4);
        let sheet = sample_contact_sheet(&spec.track, &spec.contact_sheet_times_sec).expect("sheet");
        assert!(sheet.iter().all(|f| f.all_within_safe_zone));
    }

    let empty_graph = ArchetypeRequest {
        kind: ArchetypeKind::LockstepGrowthGraph,
        title: "Revenue Growth".to_owned(),
        labels: vec!["Q1".to_owned()],
        values: vec![],
        duration_sec: 6.0,
        fps: 30,
        accent_hex: "#FFD700".to_owned(),
    };
    assert!(matches!(compile_archetype(&empty_graph), Err(Code2VideoError::InvalidElement { .. })));

    let em_dash_req = ArchetypeRequest {
        kind: ArchetypeKind::BlockyStoryRig,
        title: "Fast — Reliable".to_owned(),
        labels: vec![],
        values: vec![],
        duration_sec: 5.0,
        fps: 30,
        accent_hex: "#FF5500".to_owned(),
    };
    assert!(compile_archetype(&em_dash_req).is_err());
}

#[test]
fn fingerprint_changes_when_word_or_shader_intensity_mutates() {
    let base = SceneProgram {
        width: 1080,
        height: 1920,
        fps: 30,
        total_frames: 60,
        elements: vec![
            SceneElement {
                id: "cap".to_owned(),
                z_index: 10,
                start_frame: 0,
                end_frame: 60,
                kind: ElementKind::KineticTypography {
                    words: vec!["Hello".to_owned(), "World".to_owned()],
                    highlight_color_hex: "#FFD700".to_owned(),
                    sfx_trigger_per_word: true,
                    curve: MotionCurve::EaseOutCubic,
                },
            },
            SceneElement {
                id: "chart".to_owned(),
                z_index: 5,
                start_frame: 0,
                end_frame: 60,
                kind: ElementKind::AnimatedBarChart {
                    title: "FPS".to_owned(),
                    series: vec![ChartDatum { label: "GPU".to_owned(), target_value: 120.0 }],
                    curve: MotionCurve::Linear,
                },
            },
            SceneElement {
                id: "rig".to_owned(),
                z_index: 15,
                start_frame: 0,
                end_frame: 60,
                kind: ElementKind::StickmanActor { gesture: StickmanGesture::Celebrate, cycles: 1.5 },
            },
            SceneElement {
                id: "fx".to_owned(),
                z_index: 20,
                start_frame: 0,
                end_frame: 60,
                kind: ElementKind::WgslPostEffect {
                    shader_id: "gaussian_bloom".to_owned(),
                    intensity: 0.25,
                },
            },
        ],
    };

    let fp_base = CompiledSceneProgram::compile(&base).expect("base").fingerprint();
    let mut word_mut = base.clone();
    word_mut.elements[0].kind = ElementKind::KineticTypography {
        words: vec!["Hello".to_owned(), "Rust".to_owned()],
        highlight_color_hex: "#FFD700".to_owned(),
        sfx_trigger_per_word: true,
        curve: MotionCurve::EaseOutCubic,
    };
    assert_ne!(fp_base, CompiledSceneProgram::compile(&word_mut).expect("word").fingerprint());

    let mut fx_mut = base;
    fx_mut.elements[3].kind = ElementKind::WgslPostEffect {
        shader_id: "gaussian_bloom".to_owned(),
        intensity: 0.65,
    };
    assert_ne!(fp_base, CompiledSceneProgram::compile(&fx_mut).expect("fx").fingerprint());
}
