// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for Milestone 39.3 STFT spectral voice mastering.

use std::f32::consts::TAU;

use capstudio_audio::{SpectralVoiceMasterConfig, process_spectral_voice_master};

const SR: u32 = 48_000;

fn sine(freq_hz: f32, amp: f32, len: usize) -> Vec<f32> {
    (0..len)
        .map(|n| (TAU * freq_hz * n as f32 / SR as f32).sin() * amp)
        .collect()
}

fn band_rms_goertzel(samples: &[f32], freq_hz: f32) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let omega = TAU * freq_hz / SR as f32;
    let coeff = 2.0 * omega.cos();
    let (mut s1, mut s2) = (0.0_f64, 0.0_f64);
    for &x in samples {
        let s0 = f64::from(x) + f64::from(coeff) * s1 - s2;
        s2 = s1;
        s1 = s0;
    }
    let power = s1 * s1 + s2 * s2 - f64::from(coeff) * s1 * s2;
    (power.max(0.0).sqrt() / samples.len() as f64) as f32
}

#[test]
fn bypass_is_bit_exact_zero_lsb() {
    let input = sine(1_000.0, 0.35, 4_096);
    let cfg = SpectralVoiceMasterConfig {
        bypass: true,
        ..Default::default()
    };
    let report = process_spectral_voice_master(&input, &cfg).expect("bypass");
    assert!(report.bypassed);
    assert_eq!(report.latency_samples, 0);
    for (a, b) in input.iter().zip(report.processed_samples.iter()) {
        assert_eq!(a.to_bits(), b.to_bits());
    }

    let zero_cfg = SpectralVoiceMasterConfig {
        dereverb_strength: 0.0,
        deesser_max_reduction_db: 0.0,
        plosive_max_reduction_db: 0.0,
        ..Default::default()
    };
    let zreport = process_spectral_voice_master(&input, &zero_cfg).expect("zero bypass");
    assert!(zreport.bypassed);
    for (a, b) in input.iter().zip(zreport.processed_samples.iter()) {
        assert_eq!(a.to_bits(), b.to_bits());
    }
}

#[test]
fn stft_unity_round_trip_preserves_signal() {
    let input = sine(1_000.0, 0.4, 8_192);
    // Tiny de-esser threshold with zero sibilance ensures STFT executes with unity bin gains.
    let cfg = SpectralVoiceMasterConfig {
        dereverb_strength: 0.0,
        deesser_max_reduction_db: 6.0,
        plosive_max_reduction_db: 0.0,
        ..Default::default()
    };
    let report = process_spectral_voice_master(&input, &cfg).expect("unity round-trip");
    assert!(!report.bypassed);
    assert_eq!(report.processed_samples.len(), input.len());
    let max_err = input
        .iter()
        .zip(report.processed_samples.iter())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0_f32, f32::max);
    assert!(max_err < 1e-4, "expected max_err < 1e-4, got {max_err}");
}

#[test]
fn deesser_attenuates_7khz_sibilance_and_preserves_1khz_tone() {
    let len = 12_000;
    let tone = sine(1_000.0, 0.15, len);
    let sib = sine(7_000.0, 0.35, len);
    let input: Vec<f32> = tone.iter().zip(sib.iter()).map(|(a, b)| a + b).collect();

    let cfg = SpectralVoiceMasterConfig {
        dereverb_strength: 0.0,
        deesser_max_reduction_db: 8.0,
        plosive_max_reduction_db: 0.0,
        ..Default::default()
    };
    let report = process_spectral_voice_master(&input, &cfg).expect("deesser");
    assert!(report.deesser_peak_reduction_db > 1.0);

    let slice = &report.processed_samples[2_000..len - 2_000];
    let in_slice = &input[2_000..len - 2_000];
    let in_1k = band_rms_goertzel(in_slice, 1_000.0);
    let out_1k = band_rms_goertzel(slice, 1_000.0);
    let delta_1k_db = 20.0 * (out_1k / in_1k).log10();
    assert!(
        delta_1k_db.abs() < 0.5,
        "1 kHz tone drifted by {delta_1k_db:.3} dB"
    );

    let in_7k = band_rms_goertzel(in_slice, 7_000.0);
    let out_7k = band_rms_goertzel(slice, 7_000.0);
    let red_7k_db = 20.0 * (in_7k / out_7k).log10();
    assert!(red_7k_db > 2.0, "expected 7 kHz reduction > 2 dB, got {red_7k_db:.2} dB");
}

#[test]
fn plosive_suppressor_attenuates_60hz_burst_and_preserves_1khz_tone() {
    let len = 12_000;
    let mut input = sine(1_000.0, 0.15, len);
    let burst_start = 4_000;
    let burst_end = 8_000;
    for (i, sample) in input[burst_start..burst_end].iter_mut().enumerate() {
        *sample += (TAU * 60.0 * i as f32 / SR as f32).sin() * 0.65;
    }

    let cfg = SpectralVoiceMasterConfig {
        dereverb_strength: 0.0,
        deesser_max_reduction_db: 0.0,
        plosive_max_reduction_db: 18.0,
        plosive_cutoff_hz: 120.0,
        ..Default::default()
    };
    let report = process_spectral_voice_master(&input, &cfg).expect("plosive");
    assert!(report.plosive_peak_reduction_db > 2.0);

    let in_burst = &input[burst_start + 512..burst_end - 512];
    let out_burst = &report.processed_samples[burst_start + 512..burst_end - 512];

    let in_1k = band_rms_goertzel(in_burst, 1_000.0);
    let out_1k = band_rms_goertzel(out_burst, 1_000.0);
    let delta_1k_db = 20.0 * (out_1k / in_1k).log10();
    assert!(
        delta_1k_db.abs() < 0.5,
        "1 kHz tone drifted by {delta_1k_db:.3} dB"
    );

    let in_60 = band_rms_goertzel(in_burst, 60.0);
    let out_60 = band_rms_goertzel(out_burst, 60.0);
    let red_60_db = 20.0 * (in_60 / out_60).log10();
    assert!(red_60_db > 2.0, "expected 60 Hz reduction > 2 dB, got {red_60_db:.2} dB");
}
