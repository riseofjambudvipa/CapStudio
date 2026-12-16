// SPDX-License-Identifier: Apache-2.0

//! End-to-end positive and negative tests for the offline broadcast voice enhancer
//! and spectral Wiener denoiser (`capstudio_audio::voice_enhance`).

use std::f32::consts::TAU;

use capstudio_audio::voice_enhance::{
    VoiceEnhanceConfig, VoiceEnhancePreset, enhance_voice_mono,
};
use capstudio_audio::AudioError;

fn xorshift64(state: &mut u64) -> f32 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    ((x >> 40) as f32 / ((1u32 << 24) as f32)) * 2.0 - 1.0
}

fn dft_magnitude_at_hz(samples: &[f32], sample_rate_hz: u32, freq_hz: f32) -> f32 {
    let (mut re, mut im) = (0.0_f64, 0.0_f64);
    let step = std::f64::consts::TAU * f64::from(freq_hz) / f64::from(sample_rate_hz);
    for (i, &s) in samples.iter().enumerate() {
        let angle = step * i as f64;
        re += f64::from(s) * angle.cos();
        im -= f64::from(s) * angle.sin();
    }
    ((re * re + im * im).sqrt() / samples.len().max(1) as f64) as f32
}

fn rms(samples: &[f32]) -> f32 {
    let sq: f64 = samples.iter().map(|&s| f64::from(s) * f64::from(s)).sum();
    (sq / samples.len().max(1) as f64).sqrt() as f32
}

/// Builds a 1.5 s mono clip at 48 kHz:
/// - 0.0..0.4 s: noise + 30 Hz rumble pause
/// - 0.4..1.1 s: 440 Hz speech-like tone (with 880 Hz harmonic) + white noise + 30 Hz rumble
/// - 1.1..1.5 s: noise + 30 Hz rumble pause
fn synthesize_noisy_speech_with_rumble(sr: u32) -> Vec<f32> {
    let total = (sr as usize * 3) / 2;
    let speech_start = (sr as usize * 4) / 10;
    let speech_end = (sr as usize * 11) / 10;
    let mut rng = 0x9E37_79B9_7F4A_7C15_u64;
    let mut out = Vec::with_capacity(total);

    for i in 0..total {
        let t = i as f32 / sr as f32;
        let rumble = 0.25 * (TAU * 30.0 * t).sin();
        let noise = 0.045 * xorshift64(&mut rng);
        let speech = if (speech_start..speech_end).contains(&i) {
            0.35 * (TAU * 440.0 * t).sin() + 0.12 * (TAU * 880.0 * t).sin()
        } else {
            0.0
        };
        out.push(speech + rumble + noise);
    }
    out
}

#[test]
fn positive_removes_30hz_rumble_improves_snr_and_bounds_output() {
    let sr = 48_000_u32;
    let input = synthesize_noisy_speech_with_rumble(sr);
    let cfg = VoiceEnhanceConfig::from_preset(VoiceEnhancePreset::PodcastWarm, sr);

    let (output, report) = enhance_voice_mono(&input, &cfg).expect("enhance noisy speech");

    assert_eq!(output.len(), input.len());
    assert_eq!(report.samples_processed, input.len());
    assert!(report.input_rms_db.is_finite());
    assert!(report.output_rms_db.is_finite());
    assert!(report.peak_dbfs.is_finite() && report.peak_dbfs <= 0.001);
    assert!(output.iter().all(|s| s.is_finite() && (-1.0..=1.0).contains(s)));

    // Verify 30 Hz rumble is strongly attenuated (> 12 dB) while 440 Hz speech survives.
    let rumble_in = dft_magnitude_at_hz(&input, sr, 30.0);
    let rumble_out = dft_magnitude_at_hz(&output, sr, 30.0);
    let rumble_atten_db = 20.0 * (rumble_in / rumble_out.max(1e-9)).log10();
    assert!(
        rumble_atten_db > 12.0,
        "expected >12 dB 30 Hz rumble attenuation, got {rumble_atten_db:.2} dB"
    );

    let voice_out = dft_magnitude_at_hz(&output[24_000..48_000], sr, 440.0);
    assert!(voice_out > 0.05, "440 Hz speech tone should be preserved, got {voice_out}");

    // Verify measurable SNR gain both in telemetry and in pause-vs-speech RMS ratio.
    assert!(
        report.estimated_snr_gain_db > 1.5,
        "expected measurable SNR gain, got {:.2} dB",
        report.estimated_snr_gain_db
    );
    let snr_in_db = 20.0 * (rms(&input[24_000..48_000]) / rms(&input[2_000..16_000])).log10();
    let snr_out_db = 20.0 * (rms(&output[24_000..48_000]) / rms(&output[2_000..16_000])).log10();
    assert!(
        snr_out_db > snr_in_db + 3.0,
        "expected real acoustic SNR gain > 3 dB (in={snr_in_db:.2} dB, out={snr_out_db:.2} dB)"
    );
}

#[test]
fn positive_all_four_presets_and_brickwall_clamp_succeed() {
    let sr = 48_000_u32;
    let input = synthesize_noisy_speech_with_rumble(sr);

    for preset in [
        VoiceEnhancePreset::PodcastWarm,
        VoiceEnhancePreset::ShortsCrisp,
        VoiceEnhancePreset::NoiseGateClean,
        VoiceEnhancePreset::Custom,
    ] {
        let cfg = VoiceEnhanceConfig::from_preset(preset, sr);
        let (out, report) = enhance_voice_mono(&input, &cfg).expect("preset enhance");
        assert_eq!(out.len(), input.len());
        assert_eq!(report.samples_processed, input.len());
        assert!(report.estimated_snr_gain_db > 0.5, "preset {preset:?} should improve SNR");
        assert!(out.iter().all(|s| s.is_finite() && (-1.0..=1.0).contains(s)));
    }

    // Overdriven hot signal must remain strictly bounded inside [-1.0, 1.0].
    let hot: Vec<f32> = (0..16_000)
        .map(|i| 2.5 * (TAU * 1_000.0 * i as f32 / sr as f32).sin())
        .collect();
    let cfg = VoiceEnhanceConfig::from_preset(VoiceEnhancePreset::ShortsCrisp, sr);
    let (clamped, report) = enhance_voice_mono(&hot, &cfg).expect("clamp hot signal");
    assert!(clamped.iter().all(|s| (-1.0..=1.0).contains(s)));
    assert!(report.peak_dbfs <= 0.001);
}

#[test]
fn positive_presence_eq_boosts_3khz_vocal_band() {
    let sr = 48_000_u32;
    let tone: Vec<f32> = (0..12_000)
        .map(|i| 0.15 * (TAU * 3_000.0 * i as f32 / sr as f32).sin())
        .collect();

    let flat_cfg = VoiceEnhanceConfig {
        preset: VoiceEnhancePreset::Custom,
        sample_rate_hz: sr,
        noise_reduction: 0.0,
        highpass_hz: 80.0,
        presence_boost_db: 0.0,
        compressor_threshold_db: 0.0,
        compressor_ratio: 1.0,
    };
    let boosted_cfg = VoiceEnhanceConfig {
        presence_boost_db: 6.0,
        ..flat_cfg
    };

    let (flat_out, _) = enhance_voice_mono(&tone, &flat_cfg).expect("flat 3 kHz");
    let (boosted_out, _) = enhance_voice_mono(&tone, &boosted_cfg).expect("boosted 3 kHz");
    let gain_db = 20.0 * (rms(&boosted_out[2_000..]) / rms(&flat_out[2_000..])).log10();
    assert!(
        (gain_db - 6.0).abs() < 0.75,
        "expected ~6 dB 3 kHz presence boost, got {gain_db:.2} dB"
    );
}

#[test]
fn negative_rejects_empty_non_finite_and_invalid_config_bounds() {
    let valid_cfg = VoiceEnhanceConfig::default();
    let ok_pcm = vec![0.1_f32; 1_024];

    // Empty, NaN, and Inf sample guards.
    assert!(matches!(
        enhance_voice_mono(&[], &valid_cfg),
        Err(AudioError::InvalidArgument(_))
    ));
    assert!(matches!(
        enhance_voice_mono(&[0.0, f32::NAN, 0.1], &valid_cfg),
        Err(AudioError::InvalidArgument(_))
    ));
    assert!(matches!(
        enhance_voice_mono(&[0.0, f32::INFINITY, 0.1], &valid_cfg),
        Err(AudioError::InvalidArgument(_))
    ));
    assert!(matches!(
        enhance_voice_mono(&[0.0, f32::NEG_INFINITY, 0.1], &valid_cfg),
        Err(AudioError::InvalidArgument(_))
    ));

    // Invalid sample rates.
    for bad_sr in [0_u32, 4_000, 500_000] {
        let cfg = VoiceEnhanceConfig { sample_rate_hz: bad_sr, ..valid_cfg };
        assert!(matches!(
            enhance_voice_mono(&ok_pcm, &cfg),
            Err(AudioError::InvalidSampleRate(sr)) if sr == bad_sr
        ));
    }

    // Out-of-range noise reduction, compressor ratio, highpass, presence EQ, and threshold.
    let invalid_configs = [
        VoiceEnhanceConfig { noise_reduction: -0.05, ..valid_cfg },
        VoiceEnhanceConfig { noise_reduction: 1.05, ..valid_cfg },
        VoiceEnhanceConfig { noise_reduction: f32::NAN, ..valid_cfg },
        VoiceEnhanceConfig { compressor_ratio: 0.9, ..valid_cfg },
        VoiceEnhanceConfig { compressor_ratio: 12.5, ..valid_cfg },
        VoiceEnhanceConfig { highpass_hz: 15.0, ..valid_cfg },
        VoiceEnhanceConfig { highpass_hz: 300.0, ..valid_cfg },
        VoiceEnhanceConfig { presence_boost_db: -8.0, ..valid_cfg },
        VoiceEnhanceConfig { presence_boost_db: 14.0, ..valid_cfg },
        VoiceEnhanceConfig { compressor_threshold_db: -45.0, ..valid_cfg },
        VoiceEnhanceConfig { compressor_threshold_db: 1.0, ..valid_cfg },
    ];
    for bad_cfg in invalid_configs {
        assert!(matches!(
            enhance_voice_mono(&ok_pcm, &bad_cfg),
            Err(AudioError::InvalidArgument(_))
        ));
    }
}
