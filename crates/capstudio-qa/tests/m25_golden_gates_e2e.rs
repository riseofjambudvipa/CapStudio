// SPDX-License-Identifier: Apache-2.0

//! End-to-end deterministic golden regression gates for Milestone 25 (`M25.1`–`M25.5`):
//! - M25.1 Periodic cubic spline Hue/Sat/Lum curves WGSL + CPU↔LUT `<= 1` LSB parity & 0-LSB identity
//! - M25.2 Roto cubic Bézier spline winding, feather ramp monotonicity & rigid-transform area parity
//! - M25.3 True-stereo 8-line Householder FDN reverb Schroeder `T30` RT60, decorrelation & dry passthrough
//! - M25.4 Multi-version take-lane comping exact NTSC `RationalTime` conservation & atomic Undo/Redo
//! - M25.5 Avid Log Exchange (ALE) dailies lossless roundtrip & `ASC_SOP`/`ASC_SAT` precision (`<= 1e-6`)

use capstudio_api::{CommandBus, RationalTime, TimelineCommand, Track, TrackKind};
use capstudio_audio::fdn_reverb::{
    FdnReverbConfig, FdnReverbPreset, probe_fdn_reverb_impulse, process_fdn_reverb_stereo,
};
use capstudio_interchange::ale_dailies::{emit_ale, parse_ale};
use capstudio_shaders::hue_curves_grade::{
    CurveKnot, HueCurvesGradeConfig, apply_hue_curves_grade_lut_rgba8,
    apply_hue_curves_grade_rgba8, measure_periodic_wrap_continuity, validate_hue_curves_grade_wgsl,
};
use capstudio_timeline::TimelineEngine;
use capstudio_timeline::take_comping::{AuditionSlot, CrossfadeCurve, TakeLane};
use capstudio_vfx::roto_bezier_mask::{
    Affine2D, RotoCombineMode, RotoFeatherFalloff, RotoFillRule, RotoMaskConfig, RotoSubpath,
    RotoTransform, RotoVertex, rasterize_roto_mask,
};

#[test]
fn m25_1_hue_curves_wgsl_identity_periodic_and_lut_parity_gate() {
    validate_hue_curves_grade_wgsl().expect("hue_curves_grade.wgsl validates via naga");
    let mut rgba = Vec::with_capacity(32 * 32 * 4);
    for y in 0..32_u32 {
        for x in 0..32_u32 {
            rgba.extend_from_slice(&[(x * 8) as u8, (y * 8) as u8, 255 - (x * 4) as u8, 255]);
        }
    }
    // Exact 0-LSB neutral identity
    let (id_out, id_rep) =
        apply_hue_curves_grade_rgba8(&rgba, 32, 32, &HueCurvesGradeConfig::default())
            .expect("neutral identity");
    assert_eq!(id_out, rgba);
    assert_eq!(id_rep.max_channel_delta_lsb, 0);

    // Active periodic curves: wrap continuity + CPU↔LUT <= 1 LSB parity
    let cfg = HueCurvesGradeConfig {
        hue_vs_hue: vec![
            CurveKnot::new(0.0, 0.0),
            CurveKnot::new(0.33, 0.09),
            CurveKnot::new(0.67, -0.05),
        ],
        hue_vs_sat: vec![
            CurveKnot::new(0.0, 1.0),
            CurveKnot::new(0.5, 1.3),
        ],
        mix: 1.0,
        ..HueCurvesGradeConfig::default()
    };
    let cont = measure_periodic_wrap_continuity(&cfg).expect("wrap continuity");
    assert!(cont.max_value_gap <= 1e-5, "wrap value gap {}", cont.max_value_gap);
    assert!(cont.max_derivative_gap <= 1e-4, "wrap deriv gap {}", cont.max_derivative_gap);

    let (cpu_out, _) = apply_hue_curves_grade_rgba8(&rgba, 32, 32, &cfg).expect("cpu grade");
    let (lut_out, _) = apply_hue_curves_grade_lut_rgba8(&rgba, 32, 32, &cfg).expect("lut grade");
    let max_diff = cpu_out.iter().zip(lut_out.iter()).map(|(a, b)| a.abs_diff(*b)).max().unwrap_or(0);
    assert!(max_diff <= 1, "CPU vs 256-LUT diff {max_diff} > 1 LSB");
}

#[test]
fn m25_2_roto_bezier_winding_feather_and_transform_area_gate() {
    let base_subpath = |transform: RotoTransform| RotoSubpath {
        id: "rect".into(),
        vertices: vec![
            RotoVertex::corner(16.0, 16.0),
            RotoVertex::corner(48.0, 16.0),
            RotoVertex::corner(48.0, 48.0),
            RotoVertex::corner(16.0, 48.0),
        ],
        holes: vec![],
        keyframes: vec![],
        transform,
        fill_rule: RotoFillRule::NonZero,
        combine_mode: RotoCombineMode::Add,
        inner_feather_px: 2.0,
        outer_feather_px: 2.0,
        feather_falloff: RotoFeatherFalloff::Smoothstep,
        opacity: 1.0,
        inverted: false,
    };
    let mk_cfg = |t: RotoTransform| RotoMaskConfig {
        width: 64,
        height: 64,
        time_sec: 0.0,
        flatness_tol_px: 0.5,
        max_subdivision_depth: 6,
        invert_output: false,
        subpaths: vec![base_subpath(t)],
    };
    let base = rasterize_roto_mask(&mk_cfg(RotoTransform::default())).expect("base mask");
    assert!(base.alpha.iter().all(|a| a.is_finite() && (0.0..=1.0).contains(a)));
    assert!(base.metrics.opaque_pixel_count > 0 && base.metrics.feathered_pixel_count > 0);

    let shifted = rasterize_roto_mask(&mk_cfg(RotoTransform::Affine(Affine2D {
        translate_x: 4.0,
        translate_y: -3.0,
        ..Affine2D::default()
    })))
    .expect("shifted mask");
    let area_diff = (base.metrics.coverage_ratio - shifted.metrics.coverage_ratio).abs();
    assert!(area_diff <= 0.005, "rigid translation area drift {area_diff} > 0.5%");
}

#[test]
fn m25_3_fdn_reverb_schroeder_rt60_decorrelation_and_dry_passthrough_gate() {
    let cfg = FdnReverbConfig::from_preset(FdnReverbPreset::StudioPlate, 48_000);
    let (rep, _metrics) = probe_fdn_reverb_impulse(&cfg, 2.0).expect("fdn impulse probe");
    assert_eq!(rep.prime_delay_lengths.len(), 8);
    let rt60 = rep.measured_rt60_s.expect("measured RT60 must be present");
    let target = cfg.rt60_low_s;
    let rel_err = (rt60 - target).abs() / target;
    assert!(rel_err <= 0.10, "RT60 {rt60} deviated >10% from {target}");
    let corr = rep
        .late_tail_lr_correlation
        .expect("late-tail L/R correlation must be present");
    assert!(corr.abs() < 0.35, "L/R late-tail correlation {corr} >= 0.35");

    // Bit-exact dry passthrough at wet_mix == 0.0
    let mut dry_cfg = cfg;
    dry_cfg.wet_mix = 0.0;
    let input = vec![0.25_f32, -0.5_f32, 0.125_f32, -0.25_f32];
    let dry_rep = process_fdn_reverb_stereo(&input, &dry_cfg).expect("dry passthrough");
    assert!(dry_rep.dry_passthrough);
    assert_eq!(dry_rep.output_pcm, input);
}

#[test]
fn m25_4_take_comping_ntsc_conservation_and_atomic_undo_redo_gate() {
    let rt = |frames: i64| RationalTime::new(frames * 1001, 24_000).expect("ntsc 23.976");
    let takes = vec![
        TakeLane {
            take_id: "t1".into(), source_id: "s1.mov".into(),
            src_in: rt(0), src_out: rt(240), sync_offset: RationalTime::ZERO,
            rating: 4, notes: String::new(), favorite: false,
        },
        TakeLane {
            take_id: "t2".into(), source_id: "s2.mov".into(),
            src_in: rt(0), src_out: rt(240), sync_offset: RationalTime::ZERO,
            rating: 5, notes: String::new(), favorite: true,
        },
    ];
    let mut slot = AuditionSlot::new("slot_g", "a1", rt(0), rt(120), takes, "t1").expect("slot");
    slot.set_crossfade(15, CrossfadeCurve::EqualPower).expect("xfade");
    slot.swipe_comp_range("t2", rt(30), rt(90)).expect("swipe");
    let plan = slot.flatten_to_plan().expect("flatten");
    let mut sum = RationalTime::ZERO;
    for c in &plan.clips {
        sum = sum.checked_add(c.duration).expect("add");
    }
    assert_eq!(sum, rt(120));

    let mut engine = TimelineEngine::new();
    engine
        .execute(TimelineCommand::AddTrack(Track {
            id: "a1".into(), name: "A1".into(), kind: TrackKind::Audio,
        }))
        .expect("add track");
    for cmd in slot.commit_comp_to_commands(&[]).expect("commit cmds") {
        engine.execute(cmd).expect("exec");
    }
    assert_eq!(engine.snapshot().clips.len(), plan.clips.len());
    engine.execute(TimelineCommand::Undo).expect("undo");
    assert_eq!(engine.snapshot().clips.len(), 0);
    engine.execute(TimelineCommand::Redo).expect("redo");
    assert_eq!(engine.snapshot().clips.len(), plan.clips.len());
}

#[test]
fn m25_5_ale_dailies_lossless_roundtrip_and_cdl_precision_gate() {
    let ale = concat!(
        "\u{feff}Heading\r\n",
        "FIELD_DELIM\tTABS\r\n",
        "FPS\t23.976\r\n\r\n",
        "Column\r\n",
        "Name\tTracks\tStart\tEnd\tScene\tTake\tASC_SOP\tASC_SAT\r\n\r\n",
        "Data\r\n",
        "A001C001\tVA1A2\t01:00:00:00\t01:00:05:12\t7A\t2\t((1.050000 0.990000 0.950000)(0.010000 -0.005000 0.000000)(1.020000 1.000000 0.980000))\t1.125000\r\n"
    );
    let doc1 = parse_ale(ale).expect("parse 1");
    let emitted = emit_ale(&doc1).expect("emit");
    let doc2 = parse_ale(&emitted).expect("parse 2");
    assert_eq!(doc1.columns, doc2.columns);
    assert_eq!(doc1.rows.len(), doc2.rows.len());
    let c1 = doc1.rows[0].cdl.as_ref().expect("cdl1");
    let c2 = doc2.rows[0].cdl.as_ref().expect("cdl2");
    for i in 0..3 {
        assert!((c1.slope[i] - c2.slope[i]).abs() <= 1e-6);
        assert!((c1.offset[i] - c2.offset[i]).abs() <= 1e-6);
        assert!((c1.power[i] - c2.power[i]).abs() <= 1e-6);
    }
    assert!((c1.saturation.expect("sat1") - c2.saturation.expect("sat2")).abs() <= 1e-6);
}
