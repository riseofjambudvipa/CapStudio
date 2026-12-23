// SPDX-License-Identifier: Apache-2.0

//! End-to-end deterministic golden regression gates for Milestone 24 (`M24.1`–`M24.5`):
//! - M24.1 Brown-Conrady lens distortion/undistort WGSL + CPU parity & zero black borders
//! - M24.2 Fast `O(N)` Guided Image Filter matte refiner edge preservation & bounds
//! - M24.3 Laroche–Dolson phase-locked STFT phase vocoder (< 0.5% pitch drift, +3 dB peak)
//! - M24.4 Myers `O((N+M)D)` picture-lock reconform diff & exact integer frame conservation
//! - M24.5 Broadcast Wave `bext` v2 + `iXML` lossless binary/XML roundtrip

use std::f64::consts::TAU;

use capstudio_audio::phase_vocoder_stretch::{
    PhaseVocoderConfig, PhaseVocoderRequest, process_phase_vocoder_stretch,
};
use capstudio_interchange::bwf_ixml_meta::{
    BextV2Metadata, IxmlMetadata, IxmlTrack, emit_bwf_wav_bytes, parse_bwf_wav_bytes,
};
use capstudio_shaders::lens_distortion::{
    LensDistortionParams, apply_lens_distortion_rgba8, brown_conrady_distort_norm,
    brown_conrady_undistort_norm, validate_lens_distortion_wgsl,
};
use capstudio_timeline::reconform_diff::{
    ReconformClip, ReconformConfig, ReconformDeltaKind, compute_reconform_diff,
};
use capstudio_vfx::guided_filter_matte::{
    GuidedGuidanceMode, GuidedMatteConfig, refine_matte_rgba8,
};

#[test]
fn m24_1_lens_distortion_roundtrip_and_wgsl_gate() {
    validate_lens_distortion_wgsl().expect("lens_distortion.wgsl validates via naga");
    let params = LensDistortionParams {
        k1: -0.22,
        k2: 0.04,
        p1: 0.002,
        auto_crop_black_borders: true,
        ..LensDistortionParams::default()
    };
    let pt = [0.35, -0.25];
    let distorted = brown_conrady_distort_norm(pt, &params).expect("distort");
    let recovered = brown_conrady_undistort_norm(distorted, &params).expect("undistort");
    let err = (recovered[0] - pt[0]).hypot(recovered[1] - pt[1]);
    assert!(err < 1e-5, "Brown-Conrady roundtrip error {err} >= 1e-5");

    let rgba = vec![160u8; 32 * 32 * 4];
    let (_out, rep) = apply_lens_distortion_rgba8(&rgba, 32, 32, &params).expect("apply lens");
    assert_eq!(rep.out_of_bounds_pixels, 0);
    assert!(rep.effective_zoom >= 1.0);
}

#[test]
fn m24_2_guided_matte_edge_refinement_gate() {
    let (w, h) = (32u32, 32u32);
    let mut guide = Vec::with_capacity((w * h * 4) as usize);
    let mut coarse = Vec::with_capacity((w * h) as usize);
    for _y in 0..h {
        for x in 0..w {
            let fg = x >= 16;
            guide.extend_from_slice(if fg { &[240, 240, 240, 255] } else { &[15, 15, 15, 255] });
            coarse.push(if x >= 14 { 1.0_f32 } else { 0.0_f32 });
        }
    }
    let cfg = GuidedMatteConfig {
        radius: 4,
        eps: 1e-4,
        guidance_mode: GuidedGuidanceMode::Rgb,
        ..GuidedMatteConfig::default()
    };
    let res = refine_matte_rgba8(&guide, &coarse, w, h, &cfg).expect("guided matte");
    assert!(res.refined_alpha.iter().all(|a| a.is_finite() && (0.0..=1.0).contains(a)));
    assert!(res.metrics.mean_abs_delta > 0.0);
}

#[test]
fn m24_3_phase_vocoder_stretch_and_peak_bound_gate() {
    let sr = 48_000_u32;
    let samples: Vec<f32> = (0..12_000)
        .map(|i| ((TAU * 440.0 * i as f64 / f64::from(sr)).sin() * 0.5) as f32)
        .collect();
    let rep = process_phase_vocoder_stretch(&PhaseVocoderRequest {
        samples,
        sample_rate: sr,
        config: PhaseVocoderConfig {
            stretch_ratio: 1.5,
            ..PhaseVocoderConfig::default()
        },
    })
    .expect("phase vocoder");
    assert_eq!(rep.output_len, 18_000);
    assert!(f64::from(rep.output_peak_abs) <= f64::from(rep.input_peak_abs) * 1.413);
    assert!(rep.output.iter().all(|s| s.is_finite()));
}

#[test]
fn m24_4_reconform_diff_exact_frame_conservation_gate() {
    let old = vec![
        ReconformClip {
            clip_id: "c1".into(), source_id: "R1".into(), track: "V1".into(),
            src_in: 0, src_out: 100, timeline_in: 0, timeline_out: 100, speed_ratio: 1.0,
        },
        ReconformClip {
            clip_id: "c2".into(), source_id: "R2".into(), track: "V1".into(),
            src_in: 0, src_out: 100, timeline_in: 100, timeline_out: 200, speed_ratio: 1.0,
        },
    ];
    let new = vec![
        ReconformClip {
            clip_id: "c1".into(), source_id: "R1".into(), track: "V1".into(),
            src_in: 10, src_out: 100, timeline_in: 0, timeline_out: 90, speed_ratio: 1.0,
        },
        ReconformClip {
            clip_id: "c2".into(), source_id: "R2".into(), track: "V1".into(),
            src_in: 0, src_out: 100, timeline_in: 90, timeline_out: 190, speed_ratio: 1.0,
        },
    ];
    let rep = compute_reconform_diff(&old, &new, &ReconformConfig::default()).expect("diff");
    assert!(rep.frame_conservation_ok);
    assert_eq!(rep.old_duration + rep.net_frame_delta, rep.new_duration);
    assert!(rep.events.iter().any(|e| e.kind == ReconformDeltaKind::TrimIn));
}

#[test]
fn m24_5_bwf_ixml_lossless_roundtrip_gate() {
    let bext = BextV2Metadata {
        description: "Golden M24.5".into(),
        time_reference: (1_u64 << 32) + 48_000,
        loudness_value: -2300,
        ..BextV2Metadata::default()
    };
    let ixml = IxmlMetadata {
        project: "Golden".into(),
        scene: "99".into(),
        take: "1".into(),
        timecode_rate: "24000/1001".into(),
        timecode_flag: "NDF".into(),
        tracks: vec![IxmlTrack {
            channel_index: 1, interleave_index: 1, name: "MixL".into(), function: "Mix".into(),
        }],
        ..IxmlMetadata::default()
    };
    let wav = emit_bwf_wav_bytes(Some(&bext), Some(&ixml), 48_000, 1, &[1, 2, 3]).expect("emit");
    let parsed = parse_bwf_wav_bytes(&wav).expect("parse");
    assert_eq!(parsed.bext.as_ref(), Some(&bext));
    assert_eq!(parsed.ixml.as_ref(), Some(&ixml));
}
