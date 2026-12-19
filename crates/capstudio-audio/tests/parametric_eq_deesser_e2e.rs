// SPDX-License-Identifier: Apache-2.0

use std::f32::consts::{FRAC_1_SQRT_2, TAU};

use capstudio_audio::{
    AudioError, DeEsserConfig, EqBandKind, ParametricEq5Config, ParametricEqBand,
    compute_room_tone_match_gain_db, measure_room_tone, process_parametric_eq_and_deesser,
};

const SR: u32 = 48_000;

fn sine(sample_rate: u32, seconds: f32, freq_hz: f32, amp: f32) -> Vec<f32> {
    let n = (sample_rate as f32 * seconds) as usize;
    (0..n)
        .map(|i| (TAU * freq_hz * i as f32 / sample_rate as f32).sin() * amp)
        .collect()
}

fn rms_db(samples: &[f32]) -> f32 {
    let sum_sq: f64 = samples.iter().map(|&s| f64::from(s) * f64::from(s)).sum();
    let rms = (sum_sq / samples.len().max(1) as f64).sqrt() as f32;
    20.0 * rms.max(1e-9).log10()
}

fn bypassed_eq(sample_rate_hz: u32) -> ParametricEq5Config {
    let mut eq = ParametricEq5Config {
        sample_rate_hz,
        ..ParametricEq5Config::default()
    };
    for band in &mut eq.bands {
        band.enabled = false;
    }
    eq
}

#[test]
fn peaking_3khz_boosts_presence_while_preserving_200hz_and_hpf_cuts_rumble() {
    let deesser_off = DeEsserConfig {
        enabled: false,
        ..DeEsserConfig::default()
    };

    let mut eq_peak = bypassed_eq(SR);
    eq_peak.bands[2] = ParametricEqBand {
        enabled: true,
        kind: EqBandKind::Peaking,
        freq_hz: 3_000.0,
        q: 2.0,
        gain_db: 6.0,
    };

    let tone_3k = sine(SR, 0.5, 3_000.0, 0.15);
    let tone_200 = sine(SR, 0.5, 200.0, 0.15);

    let out_3k = process_parametric_eq_and_deesser(&tone_3k, &eq_peak, &deesser_off, None)
        .expect("process 3 kHz tone");
    let out_200 = process_parametric_eq_and_deesser(&tone_200, &eq_peak, &deesser_off, None)
        .expect("process 200 Hz tone");

    let delta_3k = rms_db(&out_3k.processed_samples[4_800..]) - rms_db(&tone_3k[4_800..]);
    let delta_200 = rms_db(&out_200.processed_samples[4_800..]) - rms_db(&tone_200[4_800..]);
    assert!(delta_3k > 4.5, "expected ~+6 dB boost at 3 kHz, got {delta_3k:.2} dB");
    assert!(delta_200.abs() < 0.5, "expected 200 Hz untouched, got {delta_200:.2} dB");

    let mut eq_hpf = bypassed_eq(SR);
    eq_hpf.bands[0] = ParametricEqBand {
        enabled: true,
        kind: EqBandKind::HighPass,
        freq_hz: 120.0,
        q: FRAC_1_SQRT_2,
        gain_db: 0.0,
    };

    let rumble = sine(SR, 0.5, 30.0, 0.4);
    let out_rumble = process_parametric_eq_and_deesser(&rumble, &eq_hpf, &deesser_off, None)
        .expect("process 30 Hz rumble");
    let delta_rumble = rms_db(&out_rumble.processed_samples[9_600..]) - rms_db(&rumble[9_600..]);
    assert!(delta_rumble < -18.0, "expected strong 30 Hz attenuation, got {delta_rumble:.2} dB");
}

#[test]
fn dynamic_deesser_attenuates_sibilance_without_damaging_vocal_fundamental() {
    let eq = bypassed_eq(SR);
    let deesser = DeEsserConfig {
        enabled: true,
        center_hz: 6_500.0,
        bandwidth_q: 2.5,
        threshold_db: -24.0,
        max_reduction_db: 12.0,
        attack_ms: 1.0,
        release_ms: 40.0,
    };

    let sib = sine(SR, 0.3, 6_500.0, 0.5);
    let out_sib = process_parametric_eq_and_deesser(&sib, &eq, &deesser, None)
        .expect("de-ess 6.5 kHz burst");
    let sib_delta = rms_db(&out_sib.processed_samples[4_800..]) - rms_db(&sib[4_800..]);
    assert!(out_sib.max_deesser_reduction_db > 10.0);
    assert!(sib_delta < -8.0, "expected strong sibilant attenuation, got {sib_delta:.2} dB");

    let fund = sine(SR, 0.3, 400.0, 0.5);
    let out_fund = process_parametric_eq_and_deesser(&fund, &eq, &deesser, None)
        .expect("de-ess 400 Hz fundamental");
    let fund_delta = rms_db(&out_fund.processed_samples[4_800..]) - rms_db(&fund[4_800..]);
    assert!(out_fund.max_deesser_reduction_db < 0.1);
    assert!(fund_delta.abs() < 0.2, "expected 400 Hz intact, got {fund_delta:.2} dB");
}

#[test]
fn room_tone_profiler_measures_floor_and_clamps_match_gain() {
    // 1.0 s clip with deterministic pseudo-noise floor + louder mid speech burst.
    let quiet_len = SR as usize;
    let mut quiet = vec![0.0_f32; quiet_len];
    let mut noisy = vec![0.0_f32; quiet_len];
    for i in 0..quiet_len {
        let wave = (TAU * 110.0 * i as f32 / SR as f32).sin();
        let is_speech = (SR as usize / 4..SR as usize * 3 / 4).contains(&i);
        quiet[i] = if is_speech { 0.35 * wave } else { 0.002 * wave };
        noisy[i] = if is_speech { 0.35 * wave } else { 0.020 * wave };
    }

    let prof_quiet = measure_room_tone(&quiet, SR).expect("measure quiet room tone");
    let prof_noisy = measure_room_tone(&noisy, SR).expect("measure noisy room tone");
    assert!(prof_quiet.quiet_window_count >= 1);
    let floor_diff = prof_noisy.noise_floor_dbfs - prof_quiet.noise_floor_dbfs;
    assert!((floor_diff - 20.0).abs() < 1.5, "expected ~20 dB diff, got {floor_diff:.2} dB");

    let gain = compute_room_tone_match_gain_db(&prof_quiet, prof_noisy.noise_floor_dbfs);
    assert!((gain - 18.0).abs() < 1e-4, "expected clamp at +18 dB, got {gain:.2} dB");
    let down_gain = compute_room_tone_match_gain_db(&prof_noisy, -90.0);
    assert!((down_gain - (-18.0)).abs() < 1e-4, "expected clamp at -18 dB, got {down_gain:.2} dB");

    let matched = process_parametric_eq_and_deesser(
        &quiet,
        &bypassed_eq(SR),
        &DeEsserConfig {
            enabled: false,
            ..DeEsserConfig::default()
        },
        Some(prof_quiet.noise_floor_dbfs + 6.0),
    )
    .expect("apply room tone match");
    assert!((matched.matched_gain_db - 6.0).abs() < 0.25);
}

#[test]
fn invalid_configs_and_buffers_fail_closed() {
    let valid_samples = sine(SR, 0.05, 440.0, 0.1);
    let valid_eq = ParametricEq5Config::default();
    let valid_de = DeEsserConfig::default();

    // Sample rate == 0
    let mut bad_sr = valid_eq;
    bad_sr.sample_rate_hz = 0;
    assert!(matches!(
        process_parametric_eq_and_deesser(&valid_samples, &bad_sr, &valid_de, None),
        Err(AudioError::InvalidSampleRate(0))
    ));

    // Nyquist violation (freq_hz >= 0.49 * sr)
    let mut bad_nyq = valid_eq;
    bad_nyq.bands[4].freq_hz = 0.49 * SR as f32;
    assert!(matches!(
        bad_nyq.validate(),
        Err(AudioError::InvalidArgument(_))
    ));

    // Non-positive Q
    let mut bad_q = valid_eq;
    bad_q.bands[1].q = 0.0;
    assert!(matches!(bad_q.validate(), Err(AudioError::InvalidArgument(_))));

    // Excess gain (> 24 dB)
    let mut bad_gain = valid_eq;
    bad_gain.bands[2].gain_db = -24.5;
    assert!(matches!(
        bad_gain.validate(),
        Err(AudioError::InvalidArgument(_))
    ));

    // Empty buffer
    assert!(matches!(
        process_parametric_eq_and_deesser(&[], &valid_eq, &valid_de, None),
        Err(AudioError::InvalidArgument(_))
    ));

    // NaN / Inf samples
    assert!(matches!(
        process_parametric_eq_and_deesser(&[0.0, f32::NAN], &valid_eq, &valid_de, None),
        Err(AudioError::InvalidArgument(_))
    ));
    assert!(matches!(
        process_parametric_eq_and_deesser(&[0.0, f32::INFINITY], &valid_eq, &valid_de, None),
        Err(AudioError::InvalidArgument(_))
    ));

    // Invalid de-esser bounds (attack > release, bad threshold, Nyquist)
    let bad_de_env = DeEsserConfig {
        attack_ms: 50.0,
        release_ms: 10.0,
        ..valid_de
    };
    assert!(bad_de_env.validate().is_err());

    let bad_de_thr = DeEsserConfig {
        threshold_db: 2.0,
        ..valid_de
    };
    assert!(bad_de_thr.validate().is_err());

    let bad_de_nyq = DeEsserConfig {
        center_hz: 24_000.0,
        ..valid_de
    };
    assert!(matches!(
        process_parametric_eq_and_deesser(&valid_samples, &valid_eq, &bad_de_nyq, None),
        Err(AudioError::InvalidArgument(_))
    ));
}
