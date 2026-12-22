// SPDX-License-Identifier: Apache-2.0

//! End-to-end perceptual visual, VFX, spatial audio, timeline, and interchange/HDR
//! golden regression gates for Milestone 22 pipelines (M22.1–M22.5):
//! - M22.1 ASC CDL v1.2 + ACES RGC (`validate_asc_cdl_rgc_wgsl`, `apply_asc_cdl_rgc_rgba8`)
//! - M22.2 8-DoF Planar Homography DLT + RANSAC (`estimate_planar_homography_ransac`)
//! - M22.3 First-Order Ambisonics AmbiX SO(3) (`encode_mono_to_foa_ambix`, `rotate_foa_so3`, `decode_foa_to_stereo_binaural`)
//! - M22.4 Bilingual Script-to-Timeline Smith–Waterman (`align_script_to_timeline`)
//! - M22.5 CMX 3600 EDL + FCPXML 1.14 + HDR10+ ST 2094-40 (`emit_cmx3600_edl`, `parse_cmx3600_edl`, `Hdr10PlusMetadata`)

use std::f32::consts::TAU;

use capstudio_audio::ambisonics_foa::{
    FoaRotationDeg, FoaSourceConfig, decode_foa_to_stereo_binaural, encode_mono_to_foa_ambix,
    rotate_foa_so3,
};
use capstudio_container::hdr10plus_meta::Hdr10PlusMetadata;
use capstudio_interchange::cmx3600_edl::{
    Cmx3600Edl, EdlAscCdl, EdlEvent, EdlM2Speed, EdlTransition, edl_to_fcpxml_114_metadata_note,
    emit_cmx3600_edl, parse_cmx3600_edl,
};
use capstudio_interchange::timecode::Timebase;
use capstudio_qa::{VisualRegressionThresholds, evaluate_golden_frame, generate_gradient_rgba8};
use capstudio_shaders::asc_cdl_rgc::{
    AcesRgcParams, AscCdlParams, AscCdlRgcConfig, RgcDirection, apply_asc_cdl_rgc_rgba8,
    validate_asc_cdl_rgc_wgsl,
};
use capstudio_timeline::script_align::{
    ScriptAlignConfig, ScriptLine, TakeTranscript, TranscriptToken, align_script_to_timeline,
};
use capstudio_vfx::planar_homography::{
    PlanarHomographyConfig, Point2D, PointCorrespondence, estimate_planar_homography_ransac,
};

fn corrupt_rgba(frame: &[u8]) -> Vec<u8> {
    let mut bad = frame.to_vec();
    for px in bad.as_chunks_mut::<4>().0.iter_mut().step_by(2) {
        px[0] = 255_u8.saturating_sub(px[0]);
        px[1] = px[1].saturating_add(75);
    }
    bad
}

#[test]
fn m22_1_asc_cdl_rgc_golden_passes_and_detects_tamper() {
    validate_asc_cdl_rgc_wgsl().expect("ASC CDL + ACES RGC WGSL validates");
    let (w, h) = (32_u32, 32_u32);
    let base = generate_gradient_rgba8(w as usize, h as usize, 22).expect("gradient");
    let cfg = AscCdlRgcConfig {
        cdl: AscCdlParams {
            slope: [1.08, 1.0, 0.94],
            offset: [0.01, 0.0, -0.01],
            power: [1.0, 1.02, 0.98],
            saturation: 1.05,
        },
        rgc: AcesRgcParams {
            enabled: true,
            direction: RgcDirection::Forward,
            ..AcesRgcParams::default()
        },
    };

    let (run_a, rep_a) = apply_asc_cdl_rgc_rgba8(&base, w, h, &cfg).expect("CDL run A");
    let (run_b, rep_b) = apply_asc_cdl_rgc_rgba8(&base, w, h, &cfg).expect("CDL run B");
    assert_eq!(rep_a.compressed_pixels, rep_b.compressed_pixels);

    let thr = VisualRegressionThresholds::strict_shader_golden();
    let pass = evaluate_golden_frame("m22_asc_cdl_rgc", &run_a, &run_b, w as usize, h as usize, thr)
        .expect("eval golden");
    assert!(pass.passed && pass.ssimulacra2_score >= 99.9);

    let bad = corrupt_rgba(&run_a);
    let fail = evaluate_golden_frame("m22_asc_cdl_rgc_corrupt", &run_a, &bad, w as usize, h as usize, thr)
        .expect("eval corrupt");
    assert!(!fail.passed, "corrupted CDL output must fail golden gate");
}

#[test]
fn m22_2_planar_homography_ransac_rejects_outliers_and_degeneracy() {
    let pts = [
        (0.0, 0.0),
        (120.0, 0.0),
        (120.0, 90.0),
        (0.0, 90.0),
        (60.0, 45.0),
        (30.0, 70.0),
    ];
    let mut corrs: Vec<PointCorrespondence> = pts
        .iter()
        .map(|&(x, y)| PointCorrespondence {
            src: Point2D { x, y },
            dst: Point2D {
                x: x * 1.1 + 10.0,
                y: y * 0.95 + 5.0,
            },
        })
        .collect();
    corrs.push(PointCorrespondence {
        src: Point2D { x: 15.0, y: 15.0 },
        dst: Point2D { x: 500.0, y: 450.0 },
    });
    corrs.push(PointCorrespondence {
        src: Point2D { x: 90.0, y: 20.0 },
        dst: Point2D { x: -200.0, y: 310.0 },
    });

    let res = estimate_planar_homography_ransac(&corrs, &PlanarHomographyConfig::default())
        .expect("RANSAC homography");
    assert_eq!(res.inlier_count, 6);
    assert!(res.mean_reprojection_error_px < 1e-3);

    // Collinear degeneracy must fail closed.
    let collinear: Vec<PointCorrespondence> = (0..4)
        .map(|i| PointCorrespondence {
            src: Point2D {
                x: i as f64 * 10.0,
                y: 0.0,
            },
            dst: Point2D {
                x: i as f64 * 10.0,
                y: 5.0,
            },
        })
        .collect();
    assert!(estimate_planar_homography_ransac(&collinear, &PlanarHomographyConfig::default()).is_err());
}

#[test]
fn m22_3_ambisonics_foa_conserves_energy_under_so3_rotation() {
    let mono: Vec<f32> = (0..512_usize)
        .map(|i| 0.4 * (TAU * 440.0 * (i as f32) / 48_000.0).sin())
        .collect();
    let encoded = encode_mono_to_foa_ambix(
        &mono,
        &FoaSourceConfig {
            azimuth_deg: 35.0,
            elevation_deg: 15.0,
            distance_m: 1.5,
            sample_rate: 48_000,
        },
    )
    .expect("encode FOA");
    let rotated = rotate_foa_so3(
        &encoded,
        &FoaRotationDeg {
            yaw_deg: 45.0,
            pitch_deg: -20.0,
            roll_deg: 15.0,
        },
    )
    .expect("rotate FOA");
    assert!((rotated.total_energy() - encoded.total_energy()).abs() < 1e-4);

    let stereo = decode_foa_to_stereo_binaural(&rotated).expect("decode binaural");
    assert_eq!(stereo.left.len(), mono.len());
    assert_eq!(stereo.right.len(), mono.len());
    assert!(stereo.left.iter().all(|s| s.is_finite()));
    assert!(stereo.right.iter().all(|s| s.is_finite()));
}

#[test]
fn m22_4_script_to_timeline_aligns_english_and_hindi_devanagari() {
    let tok = |w: &str, s: u64, e: u64| TranscriptToken {
        text: w.to_string(),
        start_ms: s,
        end_ms: e,
    };
    let lines = vec![
        ScriptLine {
            line_id: "en_1".into(),
            text: "Welcome to CapStudio".into(),
        },
        ScriptLine {
            line_id: "hi_1".into(),
            text: "नमस्ते आज हम एडिटिंग शुरू करते हैं".into(),
        },
    ];
    let takes = vec![
        TakeTranscript {
            take_id: "take_1".into(),
            tokens: vec![
                tok("Welcome", 100, 350),
                tok("to", 360, 480),
                tok("CapStudio", 500, 900),
            ],
        },
        TakeTranscript {
            take_id: "take_2".into(),
            tokens: vec![
                tok("नमस्ते", 200, 450),
                tok("आज", 470, 620),
                tok("हम", 640, 780),
                tok("एडिटिंग", 800, 1_100),
                tok("शुरू", 1_120, 1_350),
                tok("करते", 1_370, 1_600),
                tok("हैं", 1_620, 1_800),
            ],
        },
    ];
    let plan = align_script_to_timeline(&lines, &takes, &ScriptAlignConfig::default())
        .expect("align script");
    assert_eq!(plan.segments.len(), 2);
    assert!(plan.unmatched_line_ids.is_empty());
    assert!(plan.mean_coverage >= 0.99);
}

#[test]
fn m22_5_edl_fcpxml_114_and_hdr10plus_t35_roundtrip_bit_exact() {
    let edl = Cmx3600Edl {
        title: "M22_GOLDEN".into(),
        drop_frame: false,
        timebase: Timebase::FPS_24,
        events: vec![EdlEvent {
            event_number: 1,
            reel: "A001".into(),
            track: "V".into(),
            transition: EdlTransition::Cut,
            src_in: "01:00:00:00".into(),
            src_out: "01:00:05:00".into(),
            rec_in: "01:00:00:00".into(),
            rec_out: "01:00:05:00".into(),
            clip_name: Some("HERO_01".into()),
            asc_cdl: Some(EdlAscCdl {
                slope: [1.05, 1.0, 0.95],
                offset: [0.0, 0.0, 0.0],
                power: [1.0, 1.0, 1.0],
                saturation: Some(1.04),
            }),
            m2_speed: Some(EdlM2Speed {
                reel: "A001".into(),
                fps: 48.0,
                source_in_tc: "01:00:00:00".into(),
            }),
        }],
    };
    let text = emit_cmx3600_edl(&edl).expect("emit EDL");
    let reparsed = parse_cmx3600_edl(&text, Timebase::FPS_24).expect("reparse EDL");
    assert_eq!(reparsed, edl);

    let fcpxml = edl_to_fcpxml_114_metadata_note(&reparsed).expect("FCPXML 1.14");
    assert!(fcpxml.contains("version=\"1.14\"") && fcpxml.contains("</fcpxml>"));

    let meta = Hdr10PlusMetadata {
        target_display_max_luminance_nits: 1_000.0,
        max_rgb_nits: [900.0, 850.0, 800.0],
        percentile_values_nits: vec![10.0, 100.0, 500.0],
        knee_point_x: 1_024,
        knee_point_y: 1_536,
        bezier_curve_anchors: vec![512, 1_024, 2_048, 3_072],
    };
    let t35 = meta.to_t35_bytes().expect("encode T.35");
    let decoded = Hdr10PlusMetadata::from_t35_bytes(&t35).expect("decode T.35");
    assert_eq!(decoded, meta);
}
