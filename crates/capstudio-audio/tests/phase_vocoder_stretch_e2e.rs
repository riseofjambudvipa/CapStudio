// SPDX-License-Identifier: Apache-2.0

//! E2E verification for M24.3 Laroche–Dolson phase-locked STFT phase vocoder.

use std::f64::consts::TAU;

use capstudio_audio::phase_vocoder_stretch::{
    DENORMAL_FLUSH_THRESHOLD_CHECK, MAX_PITCH_SEMITONES, MAX_STRETCH_RATIO, MIN_STRETCH_RATIO,
    PhaseVocoderConfig, PhaseVocoderRequest, process_phase_vocoder_stretch,
};

fn generate_sine(sample_rate: u32, seconds: f64, freq_hz: f64, amp: f32) -> Vec<f32> {
    let n = (f64::from(sample_rate) * seconds).round() as usize;
    (0..n)
        .map(|i| ((TAU * freq_hz * i as f64 / f64::from(sample_rate)).sin() * f64::from(amp)) as f32)
        .collect()
}

fn estimate_dominant_freq_hz(samples: &[f32], sample_rate: u32) -> f64 {
    // Measure positive zero-crossing rate in steady interior region (skip 15% edges).
    let start = samples.len() / 6;
    let end = samples.len() * 5 / 6;
    let slice = &samples[start..end];
    let mut crossings = Vec::new();
    for i in 1..slice.len() {
        let a = f64::from(slice[i - 1]);
        let b = f64::from(slice[i]);
        if a <= 0.0 && b > 0.0 {
            let frac = -a / (b - a);
            crossings.push((i - 1) as f64 + frac);
        }
    }
    assert!(
        crossings.len() >= 10,
        "expected >= 10 zero crossings, found {}",
        crossings.len()
    );
    let span_samples = crossings[crossings.len() - 1] - crossings[0];
    let cycles = (crossings.len() - 1) as f64;
    cycles * f64::from(sample_rate) / span_samples
}

#[test]
fn time_stretch_preserves_sine_frequency_within_half_percent_and_bounds_peak() {
    let sr = 48_000_u32;
    let freq = 440.0_f64;
    let input = generate_sine(sr, 0.5, freq, 0.6);

    for ratio in [0.5_f32, 1.5_f32, 2.0_f32] {
        let req = PhaseVocoderRequest {
            samples: input.clone(),
            sample_rate: sr,
            config: PhaseVocoderConfig {
                stretch_ratio: ratio,
                ..PhaseVocoderConfig::default()
            },
        };
        let report = process_phase_vocoder_stretch(&req).expect("phase vocoder stretch");
        let expected_len = (input.len() as f64 * f64::from(ratio)).round() as usize;
        assert!(
            report.output_len.abs_diff(expected_len) <= report.synthesis_hop,
            "length mismatch for ratio {ratio}: got {} expected {expected_len}",
            report.output_len
        );

        let measured_hz = estimate_dominant_freq_hz(&report.output, sr);
        let drift_pct = ((measured_hz - freq).abs() / freq) * 100.0;
        assert!(
            drift_pct < 0.5,
            "freq drift {drift_pct:.3}% >= 0.5% for ratio {ratio} (measured {measured_hz:.2} Hz)"
        );

        let max_allowed_peak = f64::from(report.input_peak_abs) * 10.0_f64.powf(3.0 / 20.0) + 1e-4;
        assert!(
            f64::from(report.output_peak_abs) <= max_allowed_peak,
            "peak {} exceeded +3 dB bound {max_allowed_peak}",
            report.output_peak_abs
        );

        for &s in &report.output {
            assert!(s.is_finite(), "non-finite output sample");
            assert!(
                s == 0.0 || f64::from(s).abs() >= DENORMAL_FLUSH_THRESHOLD_CHECK,
                "denormal leaked: {s:e}"
            );
        }
    }
}

#[test]
fn pitch_shift_scales_frequency_accurately_and_preserves_duration() {
    let sr = 48_000_u32;
    let base_freq = 440.0_f64;
    let input = generate_sine(sr, 0.5, base_freq, 0.5);

    for semitones in [-7.0_f32, 7.0_f32, 12.0_f32] {
        let req = PhaseVocoderRequest {
            samples: input.clone(),
            sample_rate: sr,
            config: PhaseVocoderConfig {
                stretch_ratio: 1.0,
                pitch_semitones: semitones,
                ..PhaseVocoderConfig::default()
            },
        };
        let report = process_phase_vocoder_stretch(&req).expect("pitch shift");
        assert_eq!(report.output_len, input.len());

        let expected_hz = base_freq * 2.0_f64.powf(f64::from(semitones) / 12.0);
        let measured_hz = estimate_dominant_freq_hz(&report.output, sr);
        let drift_pct = ((measured_hz - expected_hz).abs() / expected_hz) * 100.0;
        assert!(
            drift_pct < 0.5,
            "pitch shift {semitones} st drift {drift_pct:.3}% >= 0.5% (expected {expected_hz:.2}, got {measured_hz:.2})"
        );
    }
}

#[test]
fn percussive_transients_trigger_spectral_flux_phase_reset() {
    let sr = 48_000_u32;
    let mut pcm = vec![0.0_f32; 24_000];
    // Insert 3 sharp broadband percussive hits spaced 6000 samples apart.
    for &hit in &[4_000usize, 10_000, 16_000] {
        for i in 0..256 {
            let env = (-f64::from(i as u32) / 40.0).exp();
            let s = ((TAU * 1_200.0 * i as f64 / f64::from(sr)).sin()
                + 0.5 * (TAU * 3_700.0 * i as f64 / f64::from(sr)).sin())
                * env
                * 0.6;
            pcm[hit + i] = s as f32;
        }
    }

    let req = PhaseVocoderRequest {
        samples: pcm,
        sample_rate: sr,
        config: PhaseVocoderConfig {
            stretch_ratio: 1.5,
            transient_reset: true,
            transient_threshold: 2.5,
            ..PhaseVocoderConfig::default()
        },
    };
    let report = process_phase_vocoder_stretch(&req).expect("transient stretch");
    assert!(
        report.transient_resets >= 2,
        "expected >= 2 transient phase resets, got {}",
        report.transient_resets
    );
    assert!(report.output_peak_abs > 0.2);
}

#[test]
fn silence_and_invalid_inputs_behave_fail_closed() {
    let silence_req = PhaseVocoderRequest {
        samples: vec![0.0; 4_096],
        sample_rate: 48_000,
        config: PhaseVocoderConfig {
            stretch_ratio: 2.0,
            ..PhaseVocoderConfig::default()
        },
    };
    let silence_rep = process_phase_vocoder_stretch(&silence_req).expect("silence stretch");
    assert_eq!(silence_rep.output_len, 8_192);
    assert!(silence_rep.output.iter().all(|&s| s == 0.0));

    // Reject out-of-bounds stretch_ratio.
    let bad_stretch = PhaseVocoderRequest {
        samples: vec![0.1; 2_048],
        sample_rate: 48_000,
        config: PhaseVocoderConfig {
            stretch_ratio: MIN_STRETCH_RATIO - 0.1,
            ..PhaseVocoderConfig::default()
        },
    };
    assert!(process_phase_vocoder_stretch(&bad_stretch).is_err());

    let bad_stretch_hi = PhaseVocoderRequest {
        samples: vec![0.1; 2_048],
        sample_rate: 48_000,
        config: PhaseVocoderConfig {
            stretch_ratio: MAX_STRETCH_RATIO + 0.5,
            ..PhaseVocoderConfig::default()
        },
    };
    assert!(process_phase_vocoder_stretch(&bad_stretch_hi).is_err());

    // Reject out-of-bounds pitch_semitones.
    let bad_pitch = PhaseVocoderRequest {
        samples: vec![0.1; 2_048],
        sample_rate: 48_000,
        config: PhaseVocoderConfig {
            pitch_semitones: MAX_PITCH_SEMITONES + 1.0,
            ..PhaseVocoderConfig::default()
        },
    };
    assert!(process_phase_vocoder_stretch(&bad_pitch).is_err());

    // Reject NaN in PCM.
    let nan_req = PhaseVocoderRequest {
        samples: vec![0.1, f32::NAN, 0.2],
        sample_rate: 48_000,
        config: PhaseVocoderConfig::default(),
    };
    assert!(process_phase_vocoder_stretch(&nan_req).is_err());

    // Reject sample_rate == 0.
    let bad_sr = PhaseVocoderRequest {
        samples: vec![0.1; 1_024],
        sample_rate: 0,
        config: PhaseVocoderConfig::default(),
    };
    assert!(process_phase_vocoder_stretch(&bad_sr).is_err());
}
