// SPDX-License-Identifier: Apache-2.0

use std::f32::consts::TAU;

use capstudio_audio::{
    BandDynamicsConfig, MultibandDynamicsConfig, process_multiband_dynamics_mono,
};

fn sine_wave(sample_rate: u32, seconds: f32, freq_hz: f32, amp: f32) -> Vec<f32> {
    let frames = (sample_rate as f32 * seconds) as usize;
    (0..frames)
        .map(|n| (TAU * freq_hz * n as f32 / sample_rate as f32).sin() * amp)
        .collect()
}

fn rms(samples: &[f32]) -> f32 {
    let sum_sq: f64 = samples.iter().map(|&s| (s as f64) * (s as f64)).sum();
    (sum_sq / samples.len().max(1) as f64).sqrt() as f32
}

#[test]
fn loud_low_sine_compresses_band_zero_only() {
    let sr = 48_000;
    let input = sine_wave(sr, 0.5, 100.0, 0.9);
    let cfg = MultibandDynamicsConfig {
        sample_rate: sr,
        low_mid_hz: 250.0,
        mid_high_hz: 2_500.0,
        bands: [
            BandDynamicsConfig {
                threshold_db: -18.0,
                ratio: 4.0,
                knee_db: 4.0,
                attack_ms: 5.0,
                release_ms: 80.0,
                makeup_gain_db: 0.0,
            },
            BandDynamicsConfig {
                threshold_db: -18.0,
                ratio: 4.0,
                knee_db: 4.0,
                attack_ms: 5.0,
                release_ms: 80.0,
                makeup_gain_db: 0.0,
            },
            BandDynamicsConfig {
                threshold_db: -18.0,
                ratio: 4.0,
                knee_db: 4.0,
                attack_ms: 5.0,
                release_ms: 80.0,
                makeup_gain_db: 0.0,
            },
        ],
    };

    let (output, report) = process_multiband_dynamics_mono(&input, &cfg).expect("process ok");
    assert_eq!(output.len(), input.len());
    assert!(output.iter().all(|s| s.is_finite()));
    assert!(
        report.max_gain_reduction_db[0] > 6.0,
        "expected significant low-band compression, got {}",
        report.max_gain_reduction_db[0]
    );
    assert!(
        report.max_gain_reduction_db[1] < 0.1,
        "expected mid band clean, got {}",
        report.max_gain_reduction_db[1]
    );
    assert!(
        report.max_gain_reduction_db[2] < 0.01,
        "expected high band clean, got {}",
        report.max_gain_reduction_db[2]
    );
    assert!(report.band_rms_out_dbfs[0] < report.band_rms_in_dbfs[0] - 3.0);
    assert!(report.peak_out_dbfs.is_finite());
}

#[test]
fn unity_bypass_preserves_signal_energy_with_zero_gain_reduction() {
    let sr = 48_000;
    let mut input = sine_wave(sr, 0.25, 120.0, 0.3);
    let mid = sine_wave(sr, 0.25, 1_000.0, 0.3);
    let high = sine_wave(sr, 0.25, 6_000.0, 0.2);
    for ((s, m), h) in input.iter_mut().zip(mid).zip(high) {
        *s += m + h;
    }

    let cfg = MultibandDynamicsConfig {
        sample_rate: sr,
        low_mid_hz: 250.0,
        mid_high_hz: 2_500.0,
        bands: [BandDynamicsConfig::bypass(); 3],
    };

    let (output, report) = process_multiband_dynamics_mono(&input, &cfg).expect("bypass ok");
    assert_eq!(output.len(), input.len());
    assert!(output.iter().all(|s| s.is_finite()));
    assert_eq!(report.max_gain_reduction_db, [0.0; 3]);

    // Compare steady-state RMS after filter warm-up (skip first 50 ms).
    let skip = (sr as f32 * 0.05) as usize;
    let in_rms = rms(&input[skip..]);
    let out_rms = rms(&output[skip..]);
    let ratio = out_rms / in_rms;
    assert!(
        (ratio - 1.0).abs() < 0.02,
        "expected flat LR4 bypass RMS ratio ~1.0, got {ratio} (in={in_rms}, out={out_rms})"
    );
}

#[test]
fn invalid_configs_and_buffers_are_rejected() {
    let valid_wave = sine_wave(48_000, 0.05, 440.0, 0.5);
    let base = MultibandDynamicsConfig::default();

    // Empty input buffer.
    assert!(process_multiband_dynamics_mono(&[], &base).is_err());

    // Non-finite sample.
    let mut bad_samples = valid_wave.clone();
    bad_samples[10] = f32::NAN;
    assert!(process_multiband_dynamics_mono(&bad_samples, &base).is_err());

    // Low sample rate.
    let mut bad_sr = base;
    bad_sr.sample_rate = 4_000;
    assert!(process_multiband_dynamics_mono(&valid_wave, &bad_sr).is_err());

    // Reversed / equal crossover frequencies.
    let mut bad_xover = base;
    bad_xover.low_mid_hz = 2_000.0;
    bad_xover.mid_high_hz = 2_000.0;
    assert!(process_multiband_dynamics_mono(&valid_wave, &bad_xover).is_err());

    // Crossover below 20 Hz.
    let mut low_xover = base;
    low_xover.low_mid_hz = 10.0;
    assert!(process_multiband_dynamics_mono(&valid_wave, &low_xover).is_err());

    // Crossover at or above Nyquist.
    let mut hi_xover = base;
    hi_xover.mid_high_hz = 24_000.0;
    assert!(process_multiband_dynamics_mono(&valid_wave, &hi_xover).is_err());

    // Ratio < 1.0.
    let mut bad_ratio = base;
    bad_ratio.bands[1].ratio = 0.5;
    assert!(process_multiband_dynamics_mono(&valid_wave, &bad_ratio).is_err());

    // Negative knee.
    let mut bad_knee = base;
    bad_knee.bands[2].knee_db = -1.0;
    assert!(process_multiband_dynamics_mono(&valid_wave, &bad_knee).is_err());

    // Zero attack / infinite release.
    let mut bad_attack = base;
    bad_attack.bands[0].attack_ms = 0.0;
    assert!(process_multiband_dynamics_mono(&valid_wave, &bad_attack).is_err());

    let mut bad_release = base;
    bad_release.bands[0].release_ms = f32::INFINITY;
    assert!(process_multiband_dynamics_mono(&valid_wave, &bad_release).is_err());
}
