// SPDX-License-Identifier: Apache-2.0

use std::f64::consts::TAU;

use capstudio_audio::{
    DENORMAL_FLUSH_THRESHOLD, DialogueIsolateConfig, DynamicEqBandConfig,
    DynamicEqIsolateRequest, MIN_SPECTRAL_FLOOR_BETA, SplitDeEsserConfig,
    process_dynamic_eq_isolate, process_dynamic_eq_isolate_json,
};

fn rms(samples: &[f32]) -> f64 {
    let sum_sq: f64 = samples.iter().map(|&x| (x as f64) * (x as f64)).sum();
    (sum_sq / samples.len().max(1) as f64).sqrt()
}

#[test]
fn dynamic_eq_attenuates_loud_resonance_and_leaves_quiet_untouched() {
    let sr = 48_000u32;
    let len = 9_600usize;
    let loud_sine: Vec<f32> = (0..len)
        .map(|n| (TAU * 1_000.0 * n as f64 / sr as f64).sin() as f32 * 0.6)
        .collect();
    let quiet_sine: Vec<f32> = (0..len)
        .map(|n| (TAU * 1_000.0 * n as f64 / sr as f64).sin() as f32 * 0.01)
        .collect();

    let band = DynamicEqBandConfig {
        freq_hz: 1_000.0,
        q: 2.0,
        threshold_db: -20.0,
        max_cut_db: 12.0,
        attack_ms: 2.0,
        release_ms: 50.0,
        enabled: true,
    };
    let disabled_deesser = SplitDeEsserConfig {
        enabled: false,
        ..Default::default()
    };
    let disabled_isolate = DialogueIsolateConfig {
        enabled: false,
        ..Default::default()
    };

    let loud_out = process_dynamic_eq_isolate(&DynamicEqIsolateRequest {
        samples: loud_sine.clone(),
        sample_rate: sr,
        eq_bands: vec![band],
        deesser: disabled_deesser,
        isolate: disabled_isolate,
    })
    .expect("loud dynamic eq");

    let quiet_out = process_dynamic_eq_isolate(&DynamicEqIsolateRequest {
        samples: quiet_sine.clone(),
        sample_rate: sr,
        eq_bands: vec![band],
        deesser: disabled_deesser,
        isolate: disabled_isolate,
    })
    .expect("quiet dynamic eq");

    assert!(loud_out.eq_max_reduction_db[0] > 6.0);
    assert!(rms(&loud_out.output[len / 2..]) < rms(&loud_sine[len / 2..]) * 0.55);
    assert!(quiet_out.eq_max_reduction_db[0] < 0.1);
    let quiet_ratio = rms(&quiet_out.output[len / 2..]) / rms(&quiet_sine[len / 2..]);
    assert!((quiet_ratio - 1.0).abs() < 0.05, "quiet_ratio={quiet_ratio}");
}

#[test]
fn deesser_reduces_sibilant_burst_relative_to_vowel() {
    let sr = 48_000u32;
    let half = 4_800usize;
    let mut input = Vec::with_capacity(half * 2);
    // First half: 400 Hz vowel. Second half: 6.5 kHz sibilant burst.
    for n in 0..half {
        input.push((TAU * 400.0 * n as f64 / sr as f64).sin() as f32 * 0.4);
    }
    for n in 0..half {
        input.push((TAU * 6_500.0 * n as f64 / sr as f64).sin() as f32 * 0.4);
    }

    let report = process_dynamic_eq_isolate(&DynamicEqIsolateRequest {
        samples: input.clone(),
        sample_rate: sr,
        eq_bands: Vec::new(),
        deesser: SplitDeEsserConfig {
            enabled: true,
            low_hz: 4_500.0,
            high_hz: 9_000.0,
            ratio_threshold: 0.25,
            max_reduction_db: 12.0,
            attack_ms: 1.5,
            release_ms: 40.0,
        },
        isolate: DialogueIsolateConfig {
            enabled: false,
            ..Default::default()
        },
    })
    .expect("deesser runs");

    let vowel_in = rms(&input[1_000..half - 200]);
    let vowel_out = rms(&report.output[1_000..half - 200]);
    let sib_in = rms(&input[half + 1_000..half * 2 - 200]);
    let sib_out = rms(&report.output[half + 1_000..half * 2 - 200]);

    assert!(report.deesser_max_reduction_db > 6.0);
    assert!(vowel_out / vowel_in > 0.92, "vowel dulled: {vowel_out}/{vowel_in}");
    assert!(sib_out / sib_in < 0.55, "sibilance not reduced: {sib_out}/{sib_in}");
}

#[test]
fn stft_dialogue_isolator_improves_snr_without_nans_or_denormals() {
    let sr = 48_000u32;
    let len = 16_384usize;
    let mut state = 0xDEAD_BEEF_1234_5678u64;
    let mut speech = vec![0.0_f32; len];
    let mut noise = vec![0.0_f32; len];
    let mut mixed = vec![0.0_f32; len];

    for n in 0..len {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        let n_val = ((state >> 33) as f64 / u32::MAX as f64 * 2.0 - 1.0) * 0.08;
        noise[n] = n_val as f32;
        if n >= len / 3 && n < (len * 2) / 3 {
            let s_val = (TAU * 320.0 * n as f64 / sr as f64).sin() * 0.45
                + (TAU * 640.0 * n as f64 / sr as f64).sin() * 0.25;
            speech[n] = s_val as f32;
        }
        mixed[n] = speech[n] + noise[n];
    }

    let report = process_dynamic_eq_isolate(&DynamicEqIsolateRequest {
        samples: mixed.clone(),
        sample_rate: sr,
        eq_bands: Vec::new(),
        deesser: SplitDeEsserConfig {
            enabled: false,
            ..Default::default()
        },
        isolate: DialogueIsolateConfig {
            enabled: true,
            over_subtraction_alpha: 3.0,
            spectral_floor_beta: 0.001, // verifies clamping to >= 0.005
            noise_profile_frames: 8,
        },
    })
    .expect("stft isolate runs");

    assert!(report.stft_frames_processed > 10);
    assert!(report.effective_spectral_floor_beta >= MIN_SPECTRAL_FLOOR_BETA);
    for &s in &report.output {
        assert!(s.is_finite());
        assert!(s == 0.0 || (s as f64).abs() >= DENORMAL_FLUSH_THRESHOLD);
    }

    let snr_in = rms(&mixed[len / 3 + 512..len * 2 / 3 - 512]) / rms(&mixed[512..len / 3 - 512]);
    let snr_out =
        rms(&report.output[len / 3 + 512..len * 2 / 3 - 512]) / rms(&report.output[512..len / 3 - 512]);
    assert!(
        snr_out > snr_in * 1.5,
        "expected SNR improvement: in={snr_in:.2}, out={snr_out:.2}"
    );
}

#[test]
fn json_roundtrip_processes_samples_and_emits_telemetry() {
    let samples: Vec<String> = (0..2_048)
        .map(|n| format!("{:.6}", (TAU * 1_000.0 * n as f64 / 48_000.0).sin() * 0.5))
        .collect();
    let payload = format!(
        "{{\"samples\":[{}],\"sample_rate\":48000,\"eq_bands\":[{{\"freq_hz\":1000,\"q\":2.0,\"threshold_db\":-20,\"max_cut_db\":12,\"attack_ms\":2,\"release_ms\":40,\"enabled\":true}}],\"deesser\":{{\"enabled\":true}},\"isolate\":{{\"enabled\":true,\"spectral_floor_beta\":0.01}}}}",
        samples.join(",")
    );
    let out = process_dynamic_eq_isolate_json(&payload).expect("json isolate succeeds");
    assert!(out.contains("\"output\":["), "output missing samples");
    assert!(out.contains("\"eq_max_reduction_db\":["), "missing eq telemetry");
    assert!(out.contains("\"deesser_max_reduction_db\":"), "missing deesser telemetry");
    assert!(out.contains("\"stft_frames_processed\":"), "missing stft telemetry");
}
