// SPDX-License-Identifier: Apache-2.0

//! End-to-end perceptual visual and audio golden regression gates for M19/M20 pipelines:
//! - Camera IDT (`SonySLog3`) + Tetrahedral 3D LUT
//! - Film Emulation (halation, grain, vignette, chromatic aberration)
//! - Spatial Binaural panning (Woodworth ITD/ILD + stereo correlation)
//! - 3-Band LR4 Multiband Dynamics
//! - 2.5D Parallax Camera compositing (CoC blur + back-to-front alpha)

use capstudio_audio::{
    BinauralPanConfig, MultibandDynamicsConfig, analyze_stereo_field,
    apply_binaural_pan_mono_to_stereo, process_multiband_dynamics_mono,
};
use capstudio_qa::{
    VisualRegressionThresholds, evaluate_golden_frame, generate_gradient_rgba8,
};
use capstudio_render::{
    ParallaxCamera25D, ParallaxLayerSpec, composite_parallax_25d_rgba8, validate_parallax_25d_wgsl,
};
use capstudio_shaders::camera_idt_lut::{
    CameraLogProfile, apply_camera_idt_lut_rgba8, validate_camera_idt_lut_wgsl,
};
use capstudio_shaders::{
    CubeLut3D, FilmEmulationUniforms, apply_film_emulation_rgba8, validate_film_emulation_wgsl,
};

fn corrupt_rgba(frame: &[u8]) -> Vec<u8> {
    let mut bad = frame.to_vec();
    for px in bad.as_chunks_mut::<4>().0.iter_mut().step_by(2) {
        px[0] = 255u8.saturating_sub(px[0]);
        px[2] = px[2].saturating_add(90);
    }
    bad
}

#[test]
fn camera_idt_tetrahedral_lut_golden_passes_and_detects_corruption() {
    validate_camera_idt_lut_wgsl().expect("camera IDT WGSL validates");
    let (w, h) = (32, 32);
    let base = generate_gradient_rgba8(w, h, 23).expect("gradient");
    let identity_lut = CubeLut3D::identity(5).expect("identity 5^3 LUT");

    let mut run_a = base.clone();
    let mut run_b = base;
    apply_camera_idt_lut_rgba8(&mut run_a, CameraLogProfile::SonySLog3, None, Some(&identity_lut), 0.0, 1.0)
        .expect("IDT pass A");
    apply_camera_idt_lut_rgba8(&mut run_b, CameraLogProfile::SonySLog3, None, Some(&identity_lut), 0.0, 1.0)
        .expect("IDT pass B");

    let thr = VisualRegressionThresholds::strict_shader_golden();
    let pass = evaluate_golden_frame("m20_camera_idt_lut", &run_a, &run_b, w, h, thr)
        .expect("eval IDT golden");
    assert!(pass.passed, "deterministic IDT+LUT must pass: {pass:?}");
    assert!(pass.ssimulacra2_score >= 99.9);

    let bad = corrupt_rgba(&run_a);
    let fail = evaluate_golden_frame("m20_camera_idt_lut_corrupt", &run_a, &bad, w, h, thr)
        .expect("eval corrupted IDT");
    assert!(!fail.passed, "corrupted IDT+LUT must fail gate: {fail:?}");
}

#[test]
fn film_emulation_golden_passes_and_detects_corruption() {
    validate_film_emulation_wgsl().expect("film emulation WGSL validates");
    let (w, h) = (32, 32);
    let base = generate_gradient_rgba8(w, h, 41).expect("gradient");
    let uniforms = FilmEmulationUniforms::default();

    let run_a = apply_film_emulation_rgba8(w as u32, h as u32, &base, &uniforms).expect("film A");
    let run_b = apply_film_emulation_rgba8(w as u32, h as u32, &base, &uniforms).expect("film B");

    let thr = VisualRegressionThresholds::strict_shader_golden();
    let pass = evaluate_golden_frame("m19_film_emulation", &run_a, &run_b, w, h, thr)
        .expect("eval film golden");
    assert!(pass.passed, "deterministic film emulation must pass: {pass:?}");
    assert!((pass.rgba_hybrid_score - 1.0).abs() < 1e-6);

    let bad = corrupt_rgba(&run_a);
    let fail = evaluate_golden_frame("m19_film_emulation_corrupt", &run_a, &bad, w, h, thr)
        .expect("eval corrupted film");
    assert!(!fail.passed, "corrupted film emulation must fail gate: {fail:?}");
}

#[test]
fn parallax_25d_golden_passes_and_detects_corruption() {
    validate_parallax_25d_wgsl().expect("parallax 2.5D WGSL validates");
    let (w, h) = (32_usize, 32_usize);
    let bg_px = generate_gradient_rgba8(w, h, 7).expect("bg gradient");
    let fg_px = generate_gradient_rgba8(w, h, 99).expect("fg gradient");
    let bg = ParallaxLayerSpec {
        layer_id: "bg".into(),
        z_depth: 5.0,
        opacity: 1.0,
        width: w as u32,
        height: h as u32,
    };
    let fg = ParallaxLayerSpec {
        layer_id: "fg".into(),
        z_depth: 1.8,
        opacity: 0.75,
        width: w as u32,
        height: h as u32,
    };
    let cam = ParallaxCamera25D {
        offset_x: 0.2,
        offset_y: -0.1,
        aperture_strength: 0.8,
        ..ParallaxCamera25D::default()
    };

    let (out_a, rep_a) =
        composite_parallax_25d_rgba8(&[(&bg, &bg_px), (&fg, &fg_px)], w as u32, h as u32, &cam)
            .expect("parallax A");
    let (out_b, rep_b) =
        composite_parallax_25d_rgba8(&[(&bg, &bg_px), (&fg, &fg_px)], w as u32, h as u32, &cam)
            .expect("parallax B");
    assert_eq!(rep_a.pixel_checksum, rep_b.pixel_checksum);
    assert_eq!(rep_a.layers_composited, 2);

    let thr = VisualRegressionThresholds::strict_shader_golden();
    let pass = evaluate_golden_frame("m20_parallax_25d", &out_a, &out_b, w, h, thr)
        .expect("eval parallax golden");
    assert!(pass.passed, "deterministic parallax must pass: {pass:?}");

    let bad = corrupt_rgba(&out_a);
    let fail = evaluate_golden_frame("m20_parallax_25d_corrupt", &out_a, &bad, w, h, thr)
        .expect("eval corrupted parallax");
    assert!(!fail.passed, "corrupted parallax must fail gate: {fail:?}");
}

#[test]
fn spatial_binaural_itd_ild_golden_and_antiphase_fail_closed() {
    let sr = 48_000_u32;
    let frames = 2_400_usize;
    let mono: Vec<f32> = (0..frames)
        .map(|i| 0.5 * (std::f32::consts::TAU * 800.0 * (i as f32) / (sr as f32)).sin())
        .collect();

    // Hard-right (+90 deg): Right ear must be louder than Left ear (ILD).
    let cfg_right = BinauralPanConfig {
        azimuth_deg: 90.0,
        elevation_deg: 0.0,
        distance_m: 1.0,
        sample_rate: sr,
        ..BinauralPanConfig::default()
    };
    let stereo = apply_binaural_pan_mono_to_stereo(&mono, &cfg_right).expect("binaural right");
    assert_eq!(stereo.len(), frames * 2);

    let (mut l_sq, mut r_sq) = (0.0_f64, 0.0_f64);
    for pair in stereo.as_chunks::<2>().0 {
        l_sq += f64::from(pair[0]) * f64::from(pair[0]);
        r_sq += f64::from(pair[1]) * f64::from(pair[1]);
    }
    assert!(r_sq > l_sq * 1.2, "ILD expected R > L for +90 deg: r_sq={r_sq}, l_sq={l_sq}");

    // ITD impulse test: first non-zero sample on R must arrive before L for +90 deg.
    let mut impulse = vec![0.0_f32; 256];
    impulse[16] = 1.0;
    let imp_stereo = apply_binaural_pan_mono_to_stereo(&impulse, &cfg_right).expect("impulse pan");
    let first_l = imp_stereo.as_chunks::<2>().0.iter().position(|p| p[0].abs() > 1e-3).expect("L arrival");
    let first_r = imp_stereo.as_chunks::<2>().0.iter().position(|p| p[1].abs() > 1e-3).expect("R arrival");
    assert!(first_r < first_l, "ITD expected R before L for +90 deg: R={first_r}, L={first_l}");

    // Corrupted anti-phase stereo must fail mono compatibility check.
    let antiphase: Vec<f32> = mono.iter().flat_map(|&s| [s, -s]).collect();
    let bad_field = analyze_stereo_field(&antiphase, sr).expect("analyze antiphase");
    assert!(!bad_field.mono_compatible, "anti-phase stereo must not be mono compatible");
    assert!(bad_field.correlation_full < -0.9);
}

#[test]
fn multiband_dynamics_golden_compresses_loud_signal_and_rejects_nan() {
    let cfg = MultibandDynamicsConfig::default();
    let sr = cfg.sample_rate;
    let loud: Vec<f32> = (0..4_800)
        .map(|i| 0.8 * (std::f32::consts::TAU * 440.0 * (i as f32) / (sr as f32)).sin())
        .collect();
    let (out, report) = process_multiband_dynamics_mono(&loud, &cfg).expect("multiband process");
    assert_eq!(out.len(), loud.len());
    assert!(report.max_gain_reduction_db[1] > 1.0, "mid band should compress loud 440 Hz sine: {report:?}");
    assert!(report.peak_out_dbfs.is_finite());

    let mut poisoned = loud;
    poisoned[10] = f32::NAN;
    assert!(
        process_multiband_dynamics_mono(&poisoned, &cfg).is_err(),
        "NaN sample must fail closed"
    );
}
