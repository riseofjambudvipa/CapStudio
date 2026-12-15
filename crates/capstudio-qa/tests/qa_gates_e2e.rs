// SPDX-License-Identifier: Apache-2.0

//! End-to-end positive and negative tests for Milestone 8.6 (Perceptual Visual Regression)
//! and Milestone 8.7 (ITU-R BT.1359 Flash + 1 kHz Beep A/V Sync).

use capstudio_qa::{
    AvSyncTestSpec, QaError, VisualRegressionThresholds, analyze_av_sync, evaluate_golden_frame,
    generate_flash_beep_signal, generate_gradient_rgba8, render_cube_lut_golden_rgba8,
    render_transition_golden_rgba8,
};
use capstudio_shaders::{CubeLut3D, TransitionKind};

#[test]
fn perceptual_visual_gate_passes_wgsl_transition_and_cube_lut_and_catches_corruption() {
    let w = 64;
    let h = 64;

    // 1. WGSL linear-light Crossfade golden parity
    let golden_transition =
        render_transition_golden_rgba8(TransitionKind::Crossfade, 0.5, w, h)
            .expect("render transition golden");
    let report = evaluate_golden_frame(
        "wgsl_crossfade_mid",
        &golden_transition,
        &golden_transition,
        w,
        h,
        VisualRegressionThresholds::strict_shader_golden(),
    )
    .expect("evaluate identical transition");
    assert!(report.passed, "identical golden must pass: {report:?}");
    assert!(report.ssimulacra2_score >= 99.9);
    assert!((report.rgba_hybrid_score - 1.0).abs() < 1e-6);

    // 2. Corrupted transition candidate must fail strict perceptual gate
    let mut corrupted = golden_transition.clone();
    for px in corrupted.as_chunks_mut::<4>().0.iter_mut().step_by(2) {
        px[0] = px[0].saturating_add(90);
        px[2] = px[2].saturating_sub(80);
    }
    let fail_report = evaluate_golden_frame(
        "wgsl_crossfade_corrupted",
        &golden_transition,
        &corrupted,
        w,
        h,
        VisualRegressionThresholds::strict_shader_golden(),
    )
    .expect("evaluate corrupted transition");
    assert!(
        !fail_report.passed,
        "corrupted shader output must fail gate: {fail_report:?}"
    );
    assert!(fail_report.ssimulacra2_score < 90.0);

    // 3. 3D .cube LUT identity golden
    let identity_lut = CubeLut3D::identity(5).expect("identity 5^3 LUT");
    let lut_golden =
        render_cube_lut_golden_rgba8(&identity_lut, 1.0, w, h).expect("render LUT golden");
    let lut_report = evaluate_golden_frame(
        "cube_lut_identity",
        &lut_golden,
        &lut_golden,
        w,
        h,
        VisualRegressionThresholds::strict_shader_golden(),
    )
    .expect("evaluate LUT golden");
    assert!(lut_report.passed);
}

#[test]
fn rgba_hybrid_compare_detects_alpha_caption_and_emoji_overlay_regression() {
    let w = 64;
    let h = 64;
    let mut ref_overlay = vec![0u8; w * h * 4];
    for y in 20..44 {
        for x in 10..54 {
            let idx = (y * w + x) * 4;
            ref_overlay[idx] = 255;
            ref_overlay[idx + 1] = 210;
            ref_overlay[idx + 2] = 40;
            ref_overlay[idx + 3] = 200;
        }
    }

    let pass_report = evaluate_golden_frame(
        "alpha_caption_emoji_identical",
        &ref_overlay,
        &ref_overlay,
        w,
        h,
        VisualRegressionThresholds::strict_shader_golden(),
    )
    .expect("evaluate alpha overlay");
    assert!(pass_report.passed);
    assert!((pass_report.rgba_hybrid_score - 1.0).abs() < 1e-6);

    let mut broken_alpha = ref_overlay.clone();
    for y in 20..44 {
        for x in 10..54 {
            let idx = (y * w + x) * 4;
            broken_alpha[idx + 3] = 40;
        }
    }
    let fail_report = evaluate_golden_frame(
        "alpha_caption_emoji_broken_alpha",
        &ref_overlay,
        &broken_alpha,
        w,
        h,
        VisualRegressionThresholds::strict_shader_golden(),
    )
    .expect("evaluate broken alpha overlay");
    assert!(!fail_report.passed);
    assert!(fail_report.rgba_hybrid_score < 0.99);
}

#[test]
fn visual_gate_rejects_invalid_dimensions_lengths_and_thresholds() {
    let frame = generate_gradient_rgba8(16, 16, 0).expect("16x16 gradient");
    let err_dim = evaluate_golden_frame(
        "too_small",
        &frame[..16],
        &frame[..16],
        2,
        2,
        VisualRegressionThresholds::strict_shader_golden(),
    );
    assert!(matches!(err_dim, Err(QaError::InvalidDimensions { .. })));

    let err_len = evaluate_golden_frame(
        "bad_len",
        &frame,
        &frame[..64],
        16,
        16,
        VisualRegressionThresholds::strict_shader_golden(),
    );
    assert!(matches!(err_len, Err(QaError::BufferLengthMismatch { .. })));

    let bad_threshold = VisualRegressionThresholds {
        min_ssimulacra2: 105.0,
        min_rgba_hybrid_score: 0.99,
    };
    let err_thr = evaluate_golden_frame("bad_thr", &frame, &frame, 16, 16, bad_threshold);
    assert!(matches!(err_thr, Err(QaError::InvalidThreshold { .. })));
}

#[test]
fn itu_bt1359_av_sync_passes_zero_skew_and_8ms_skew_and_rejects_18ms_and_drift() {
    let spec = AvSyncTestSpec::default();

    let aligned = generate_flash_beep_signal(spec, 0.0, 0.0).expect("generate aligned signal");
    let aligned_report =
        analyze_av_sync(spec, &aligned.video_luma_frames, &aligned.audio_mono_pcm)
            .expect("analyze aligned signal");
    assert!(aligned_report.passed, "aligned signal must pass: {aligned_report:?}");
    assert_eq!(aligned_report.measurements.len(), 5);
    assert!(
        aligned_report.max_abs_skew_ms < 1.0,
        "expected < 1 ms residual error, got {} ms",
        aligned_report.max_abs_skew_ms
    );
    assert!(aligned_report.drift_10s_ms.abs() < 0.5);

    let within_tol = generate_flash_beep_signal(spec, 8.0, 0.0).expect("generate +8ms signal");
    let within_report = analyze_av_sync(
        spec,
        &within_tol.video_luma_frames,
        &within_tol.audio_mono_pcm,
    )
    .expect("analyze +8ms signal");
    assert!(within_report.passed);
    assert!((within_report.max_abs_skew_ms - 8.0).abs() < 1.0);

    let bad_skew = generate_flash_beep_signal(spec, 18.0, 0.0).expect("generate +18ms signal");
    let bad_skew_report =
        analyze_av_sync(spec, &bad_skew.video_luma_frames, &bad_skew.audio_mono_pcm)
            .expect("analyze +18ms signal");
    assert!(!bad_skew_report.passed);
    assert!(bad_skew_report.max_abs_skew_ms > 15.0);

    let bad_drift = generate_flash_beep_signal(spec, 0.0, 4.5).expect("generate drift signal");
    let bad_drift_report = analyze_av_sync(
        spec,
        &bad_drift.video_luma_frames,
        &bad_drift.audio_mono_pcm,
    )
    .expect("analyze drift signal");
    assert!(!bad_drift_report.passed);
    assert!(bad_drift_report.drift_10s_ms > 2.0);
}

#[test]
fn av_sync_rejects_missing_audio_beeps_and_invalid_specs() {
    let spec = AvSyncTestSpec::default();
    let aligned = generate_flash_beep_signal(spec, 0.0, 0.0).expect("generate signal");
    let silent_audio = vec![0.0_f32; aligned.audio_mono_pcm.len()];
    let err_silent = analyze_av_sync(spec, &aligned.video_luma_frames, &silent_audio);
    assert!(matches!(err_silent, Err(QaError::PulseCountMismatch { .. })));

    let mut bad_spec = spec;
    bad_spec.fps_den = 0;
    assert!(matches!(
        generate_flash_beep_signal(bad_spec, 0.0, 0.0),
        Err(QaError::InvalidSyncSpec(_))
    ));
}
