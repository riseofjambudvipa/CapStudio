// SPDX-License-Identifier: Apache-2.0

use std::f64::consts::TAU;

use capstudio_audio::{
    DEFAULT_MIN_PSR, MulticamSyncConfig, MulticamSyncRequest, MulticamSyncStatus,
    sync_multicam_audio, sync_multicam_audio_json,
};

fn make_speech_like_noise(len: usize, seed: u64) -> Vec<f32> {
    let mut state = seed;
    let mut out = Vec::with_capacity(len);
    for n in 0..len {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        let white = ((state >> 33) as f64 / (u32::MAX as f64) * 2.0 - 1.0) * 0.45;
        let harmonic = (TAU * 420.0 * n as f64 / 48_000.0).sin() * 0.25
            + (TAU * 1_150.0 * n as f64 / 48_000.0).sin() * 0.2
            + (TAU * 2_400.0 * n as f64 / 48_000.0).sin() * 0.15;
        let env = 0.3 + 0.7 * (TAU * 3.5 * n as f64 / 48_000.0).sin().abs();
        out.push(((white + harmonic) * env) as f32);
    }
    out
}

fn sample_linear(sig: &[f32], pos: f64) -> f32 {
    if pos < 0.0 || pos >= (sig.len().saturating_sub(1)) as f64 {
        return 0.0;
    }
    let idx = pos.floor() as usize;
    let frac = pos - idx as f64;
    let a = sig[idx] as f64;
    let b = sig[idx + 1] as f64;
    (a + (b - a) * frac) as f32
}

#[test]
fn recovers_known_subsample_delay_within_quarter_sample() {
    let len = 16_384;
    let reference = make_speech_like_noise(len, 0x1234_5678);
    let true_delay = 142.35_f64;
    let target: Vec<f32> = (0..len)
        .map(|n| sample_linear(&reference, n as f64 - true_delay))
        .collect();

    let report = sync_multicam_audio(&MulticamSyncRequest {
        reference,
        target,
        config: MulticamSyncConfig {
            sample_rate: 48_000,
            min_psr: DEFAULT_MIN_PSR,
            ..Default::default()
        },
    })
    .expect("sync_multicam_audio succeeds");

    assert!(report.accepted, "expected accepted lock, got {report:?}");
    assert_eq!(report.status, MulticamSyncStatus::Accepted);
    assert!(report.psr >= DEFAULT_MIN_PSR);
    assert!(
        (report.offset_samples - true_delay).abs() < 0.25,
        "expected delay ~{true_delay}, got {} (psr={})",
        report.offset_samples,
        report.psr
    );
    assert!(report.drift_ppm.abs() < 25.0, "drift={}", report.drift_ppm);
}

#[test]
fn recovers_clock_drift_ppm_on_resampled_signal() {
    let len = 48_000;
    let reference = make_speech_like_noise(len + 2_000, 0xCAFE_BABE);
    let true_offset = 64.0_f64;
    let true_drift_ppm = 500.0_f64; // +500 ppm lag growth
    let drift = true_drift_ppm * 1e-6;
    let target: Vec<f32> = (0..len)
        .map(|n| sample_linear(&reference, (n as f64) * (1.0 - drift) - true_offset))
        .collect();
    let ref_trim = reference[..len].to_vec();

    let report = sync_multicam_audio(&MulticamSyncRequest {
        reference: ref_trim,
        target,
        config: MulticamSyncConfig {
            sample_rate: 48_000,
            window_samples: 4_096,
            hop_samples: 2_048,
            ..Default::default()
        },
    })
    .expect("drift estimation succeeds");

    assert!(report.accepted);
    assert!(report.inlier_count >= 5);
    assert!(
        (report.drift_ppm - true_drift_ppm).abs() < 60.0,
        "expected drift ~{true_drift_ppm} ppm, got {} ppm",
        report.drift_ppm
    );
    assert!(
        (report.offset_samples - true_offset).abs() < 1.5,
        "expected offset ~{true_offset}, got {}",
        report.offset_samples
    );
}

#[test]
fn fails_closed_on_silent_and_uncorrelated_signals() {
    let silence = vec![0.0_f32; 8_192];
    let tone = make_speech_like_noise(8_192, 0x1111);
    let silent_report = sync_multicam_audio(&MulticamSyncRequest {
        reference: silence,
        target: tone.clone(),
        config: MulticamSyncConfig::default(),
    })
    .expect("silent check succeeds");
    assert!(!silent_report.accepted);
    assert_eq!(silent_report.status, MulticamSyncStatus::Silent);

    let mut state = 0x9999_8888_7777u64;
    let other_noise: Vec<f32> = (0..8_192)
        .map(|_| {
            state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            ((state >> 33) as f64 / (u32::MAX as f64) * 2.0 - 1.0) as f32 * 0.5
        })
        .collect();
    let uncorr_report = sync_multicam_audio(&MulticamSyncRequest {
        reference: tone,
        target: other_noise,
        config: MulticamSyncConfig {
            min_psr: 6.0,
            ..Default::default()
        },
    })
    .expect("uncorrelated check succeeds");
    assert!(!uncorr_report.accepted, "got {uncorr_report:?}");
    assert_eq!(uncorr_report.status, MulticamSyncStatus::LowConfidence);
    assert!(uncorr_report.psr < 6.0);
}

#[test]
fn json_roundtrip_accepts_request_and_emits_valid_fields() {
    let len = 4_096;
    let reference = make_speech_like_noise(len, 0xBEEF);
    let delay = 25.25_f64;
    let target: Vec<f32> = (0..len)
        .map(|n| sample_linear(&reference, n as f64 - delay))
        .collect();

    let ref_json: Vec<String> = reference.iter().map(|v| format!("{v:.6}")).collect();
    let tgt_json: Vec<String> = target.iter().map(|v| format!("{v:.6}")).collect();
    let payload = format!(
        "{{\"reference\":[{}],\"target\":[{}],\"config\":{{\"sample_rate\":48000,\"min_psr\":6.0}}}}",
        ref_json.join(","),
        tgt_json.join(",")
    );

    let out = sync_multicam_audio_json(&payload).expect("json sync succeeds");
    assert!(out.contains("\"accepted\":true"), "output: {out}");
    assert!(out.contains("\"status\":\"accepted\""), "output: {out}");
    assert!(out.contains("\"offset_samples\":"), "output: {out}");
    assert!(out.contains("\"drift_ppm\":"), "output: {out}");
}
