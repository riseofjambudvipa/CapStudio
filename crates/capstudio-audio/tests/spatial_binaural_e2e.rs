// SPDX-License-Identifier: Apache-2.0

use std::f32::consts::TAU;

use capstudio_audio::spatial_binaural::{
    BinauralPanConfig, analyze_stereo_field, apply_binaural_pan_mono_to_stereo,
};
use capstudio_audio::AudioError;

fn sine_mono(sample_rate: u32, frames: usize, freq_hz: f32, amp: f32) -> Vec<f32> {
    (0..frames)
        .map(|n| (TAU * freq_hz * n as f32 / sample_rate as f32).sin() * amp)
        .collect()
}

fn channel_rms(stereo: &[f32], ch: usize) -> f32 {
    let frames = stereo.len() / 2;
    let sum_sq: f64 = stereo
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| {
            let v = pair[ch] as f64;
            v * v
        })
        .sum();
    (sum_sq / frames as f64).sqrt() as f32
}

#[test]
fn center_pan_produces_identical_channels_and_unit_correlation() {
    let sr = 48_000;
    let mono = sine_mono(sr, 4_800, 440.0, 0.5);
    let cfg = BinauralPanConfig {
        azimuth_deg: 0.0,
        elevation_deg: 0.0,
        distance_m: 1.0,
        sample_rate: sr,
        ..BinauralPanConfig::default()
    };

    let stereo = apply_binaural_pan_mono_to_stereo(&mono, &cfg).expect("center pan succeeds");
    assert_eq!(stereo.len(), mono.len() * 2);
    for pair in stereo.as_chunks::<2>().0 {
        assert!((pair[0] - pair[1]).abs() < 1e-6, "center pan L != R");
    }

    let report = analyze_stereo_field(&stereo, sr).expect("analyze center stereo");
    assert!((report.correlation_full - 1.0).abs() < 1e-4);
    assert!((report.correlation_low_150hz - 1.0).abs() < 1e-4 || report.correlation_low_150hz > 0.99);
    assert!(report.side_to_mid_ratio < 1e-5);
    assert!(report.mono_compatible);
}

#[test]
fn hard_right_pan_delays_and_attenuates_left_ear() {
    let sr = 48_000;
    let mut impulse = vec![0.0_f32; 2_048];
    impulse[100] = 1.0;

    let cfg = BinauralPanConfig {
        azimuth_deg: 90.0,
        elevation_deg: 0.0,
        distance_m: 1.0,
        sample_rate: sr,
        enable_pinna_shelf: false,
        ..BinauralPanConfig::default()
    };

    let stereo = apply_binaural_pan_mono_to_stereo(&impulse, &cfg).expect("hard right impulse");
    let peak_idx = |ch: usize| -> usize {
        stereo
            .as_chunks::<2>()
            .0
            .iter()
            .enumerate()
            .max_by(|a, b| a.1[ch].abs().total_cmp(&b.1[ch].abs()))
            .map(|(idx, _)| idx)
            .expect("non-empty stereo")
    };
    let left_peak = peak_idx(0);
    let right_peak = peak_idx(1);
    assert!(
        left_peak > right_peak,
        "expected left ear delayed relative to right: L={left_peak}, R={right_peak}"
    );

    // High-frequency tone verifies head-shadow attenuation on far (left) ear.
    let hf_mono = sine_mono(sr, 4_800, 4_000.0, 0.5);
    let hf_stereo = apply_binaural_pan_mono_to_stereo(&hf_mono, &cfg).expect("hard right hf");
    let rms_l = channel_rms(&hf_stereo, 0);
    let rms_r = channel_rms(&hf_stereo, 1);
    assert!(
        rms_l < rms_r * 0.7,
        "expected significant left-ear attenuation: rms_l={rms_l}, rms_r={rms_r}"
    );
}

#[test]
fn inverted_polarity_flags_mono_incompatible() {
    let sr = 48_000;
    let frames = 4_800;
    let mut inverted = Vec::with_capacity(frames * 2);
    for n in 0..frames {
        let l = (TAU * 100.0 * n as f32 / sr as f32).sin() * 0.4;
        inverted.push(l);
        inverted.push(-l);
    }

    let report = analyze_stereo_field(&inverted, sr).expect("analyze inverted stereo");
    assert!((report.correlation_full + 1.0).abs() < 1e-4);
    assert!(report.correlation_low_150hz < -0.99);
    assert!(!report.mono_compatible);
    assert!(report.side_rms_db > report.mid_rms_db + 40.0);
}

#[test]
fn fails_closed_on_invalid_inputs() {
    let mut cfg = BinauralPanConfig::default();
    assert!(matches!(
        apply_binaural_pan_mono_to_stereo(&[f32::NAN, 0.0], &cfg),
        Err(AudioError::InvalidArgument(_))
    ));
    assert!(matches!(
        apply_binaural_pan_mono_to_stereo(&[0.0, f32::INFINITY], &cfg),
        Err(AudioError::InvalidArgument(_))
    ));
    assert!(matches!(
        apply_binaural_pan_mono_to_stereo(&[], &cfg),
        Err(AudioError::InvalidBufferLayout(_))
    ));

    cfg.sample_rate = 0;
    assert!(matches!(
        apply_binaural_pan_mono_to_stereo(&[0.0; 16], &cfg),
        Err(AudioError::InvalidSampleRate(0))
    ));

    assert!(matches!(
        analyze_stereo_field(&[0.0, 0.0, 0.0], 48_000),
        Err(AudioError::InvalidBufferLayout(_))
    ));
    assert!(matches!(
        analyze_stereo_field(&[0.0, 0.0], 0),
        Err(AudioError::InvalidSampleRate(0))
    ));
    assert!(matches!(
        analyze_stereo_field(&[f32::NAN, 0.0], 48_000),
        Err(AudioError::InvalidArgument(_))
    ));
    assert!(matches!(
        analyze_stereo_field(&[], 48_000),
        Err(AudioError::InvalidBufferLayout(_))
    ));
}
