// SPDX-License-Identifier: Apache-2.0

//! End-to-end acceptance tests for M26.3 Broadcast Audio Restoration Suite.

use std::f64::consts::TAU;

use capstudio_audio::{
    AudioError, AudioRestorationConfig, DeclickConfig, DeclipConfig, DehumConfig, DeplosiveConfig,
    MAX_CLICK_RUN, restore_audio_f32,
};

fn goertzel_power(signal: &[f32], sr: f64, freq_hz: f64) -> f64 {
    let n = signal.len();
    let w = TAU * freq_hz / sr;
    let coeff = 2.0 * w.cos();
    let mut s1 = 0.0_f64;
    let mut s2 = 0.0_f64;
    for &x in signal {
        let s0 = f64::from(x) + coeff * s1 - s2;
        s2 = s1;
        s1 = s0;
    }
    let power = s1 * s1 + s2 * s2 - coeff * s1 * s2;
    (power / ((n as f64) * (n as f64))).max(1e-18)
}

fn db(ratio_power: f64) -> f64 {
    10.0 * ratio_power.max(1e-18).log10()
}

fn thd_db(signal: &[f32], sr: f64, fundamental_hz: f64, max_harmonic: usize) -> f64 {
    let f1 = goertzel_power(signal, sr, fundamental_hz);
    let mut harm_sum = 0.0_f64;
    for k in 2..=max_harmonic {
        let fk = fundamental_hz * k as f64;
        if fk >= 0.45 * sr {
            break;
        }
        harm_sum += goertzel_power(signal, sr, fk);
    }
    db(harm_sum / f1)
}

fn snr_db(clean: &[f32], test: &[f32]) -> f64 {
    let mut sig = 0.0_f64;
    let mut err = 0.0_f64;
    for (&c, &t) in clean.iter().zip(test.iter()) {
        sig += f64::from(c) * f64::from(c);
        let d = f64::from(c - t);
        err += d * d;
    }
    db(sig / err.max(1e-18))
}

#[test]
fn dehum_attenuates_50hz_harmonics_and_preserves_1khz() {
    let sr = 48_000_u32;
    let n = sr as usize; // 1 second
    let input: Vec<f32> = (0..n)
        .map(|i| {
            let t = i as f64 / sr as f64;
            let hum = 0.25 * (TAU * 50.0 * t).sin()
                + 0.15 * (TAU * 100.0 * t).sin()
                + 0.10 * (TAU * 150.0 * t).sin();
            let tone = 0.30 * (TAU * 1_000.0 * t).sin();
            (hum + tone) as f32
        })
        .collect();

    let cfg = AudioRestorationConfig {
        dehum: DehumConfig { enabled: true, fundamental_hz: 50.0, harmonics: 6, q: 12.0 },
        deplosive: DeplosiveConfig { enabled: false, ..Default::default() },
        declick: DeclickConfig { enabled: false, ..Default::default() },
        declip: DeclipConfig { enabled: false, ..Default::default() },
    };

    let res = restore_audio_f32(&input, 1, sr, &cfg).expect("dehum should succeed");
    assert_eq!(res.report.notches_applied, 6);

    // Measure settled second half to avoid initial filter transient.
    let tail_in = &input[n / 2..];
    let tail_out = &res.samples[n / 2..];

    for freq in [50.0, 100.0, 150.0] {
        let cut_db = db(goertzel_power(tail_in, sr as f64, freq)
            / goertzel_power(tail_out, sr as f64, freq));
        assert!(cut_db >= 40.0, "expected >= 40 dB cut at {freq} Hz, got {cut_db:.2} dB");
    }

    let ripple_db = db(goertzel_power(tail_out, sr as f64, 1_000.0)
        / goertzel_power(tail_in, sr as f64, 1_000.0))
    .abs();
    assert!(
        ripple_db <= 0.25,
        "expected <= 0.25 dB ripple at 1 kHz, got {ripple_db:.4} dB"
    );
}

#[test]
fn declick_recovers_20_synthetic_impulses() {
    let sr = 48_000_u32;
    let n = 12_000usize;
    let clean: Vec<f32> = (0..n)
        .map(|i| (0.3 * (TAU * 440.0 * i as f64 / sr as f64).sin()) as f32)
        .collect();
    let mut dirty = clean.clone();

    let click_positions: Vec<usize> = (0..20).map(|k| 500 + k * 550).collect();
    for &pos in &click_positions {
        dirty[pos] += if pos % 2 == 0 { 0.85 } else { -0.85 };
    }

    let cfg = AudioRestorationConfig {
        dehum: DehumConfig { enabled: false, ..Default::default() },
        deplosive: DeplosiveConfig { enabled: false, ..Default::default() },
        declick: DeclickConfig { enabled: true, ar_order: 16, threshold_sigma: 5.0, max_click_run: MAX_CLICK_RUN },
        declip: DeclipConfig { enabled: false, ..Default::default() },
    };

    let snr_before = snr_db(&clean, &dirty);
    let res = restore_audio_f32(&dirty, 1, sr, &cfg).expect("declick should succeed");
    let snr_after = snr_db(&clean, &res.samples);
    let gain_db = snr_after - snr_before;

    let mut recalled = 0usize;
    for &pos in &click_positions {
        let before_err = (dirty[pos] - clean[pos]).abs();
        let after_err = (res.samples[pos] - clean[pos]).abs();
        if after_err < 0.2 * before_err {
            recalled += 1;
        }
    }
    let recall = recalled as f64 / click_positions.len() as f64;

    assert!(gain_db >= 18.0, "expected >= 18 dB SNR gain, got {gain_db:.2} dB");
    assert!(recall >= 0.95, "expected >= 95% recall, got {:.1}%", recall * 100.0);
}

#[test]
fn declipper_reduces_thd_of_hard_clipped_400hz_sine() {
    let sr = 48_000_u32;
    let n = 12_000usize;
    let clipped: Vec<f32> = (0..n)
        .map(|i| {
            let s = 1.25 * (TAU * 400.0 * i as f64 / sr as f64).sin();
            s.clamp(-0.75, 0.75) as f32
        })
        .collect();

    let cfg = AudioRestorationConfig {
        dehum: DehumConfig { enabled: false, ..Default::default() },
        deplosive: DeplosiveConfig { enabled: false, ..Default::default() },
        declick: DeclickConfig { enabled: false, ..Default::default() },
        declip: DeclipConfig { enabled: true, clip_threshold: 0.749, min_plateau_samples: 2, ar_order: 16, max_overshoot_db: 6.0 },
    };

    let thd_before = thd_db(&clipped[2_000..], sr as f64, 400.0, 15);
    let res = restore_audio_f32(&clipped, 1, sr, &cfg).expect("declip should succeed");
    let thd_after = thd_db(&res.samples[2_000..], sr as f64, 400.0, 15);
    let reduction_db = thd_before - thd_after;

    assert!(res.report.clipped_regions_detected > 0);
    assert!(
        reduction_db >= 10.0,
        "expected >= 10 dB THD reduction, got {reduction_db:.2} dB (before {thd_before:.2}, after {thd_after:.2})"
    );
}

#[test]
fn deplosive_cuts_65hz_plosive_without_shifting_1khz() {
    let sr = 48_000_u32;
    let n = 24_000usize; // 0.5 s
    let input: Vec<f32> = (0..n)
        .map(|i| {
            let t = i as f64 / sr as f64;
            let plosive = 0.65 * (TAU * 65.0 * t).sin();
            let mid = 0.10 * (TAU * 1_000.0 * t).sin();
            (plosive + mid) as f32
        })
        .collect();

    let cfg = AudioRestorationConfig {
        dehum: DehumConfig { enabled: false, ..Default::default() },
        deplosive: DeplosiveConfig::default(),
        declick: DeclickConfig { enabled: false, ..Default::default() },
        declip: DeclipConfig { enabled: false, ..Default::default() },
    };

    let res = restore_audio_f32(&input, 1, sr, &cfg).expect("deplosive should succeed");
    assert!(res.report.deplosive_active_frames > 1_000);

    let tail_in = &input[n / 2..];
    let tail_out = &res.samples[n / 2..];
    let cut_65 = db(goertzel_power(tail_in, sr as f64, 65.0)
        / goertzel_power(tail_out, sr as f64, 65.0));
    let shift_1k = db(goertzel_power(tail_out, sr as f64, 1_000.0)
        / goertzel_power(tail_in, sr as f64, 1_000.0))
    .abs();

    assert!(cut_65 >= 12.0, "expected >= 12 dB cut at 65 Hz, got {cut_65:.2} dB");
    assert!(shift_1k <= 0.5, "expected <= 0.5 dB shift at 1 kHz, got {shift_1k:.3} dB");
}

#[test]
fn fail_closed_validation_bounds_and_long_burst_cap() {
    let cfg = AudioRestorationConfig::default();

    // Non-finite input samples rejected.
    assert!(matches!(
        restore_audio_f32(&[0.0, f32::NAN], 1, 48_000, &cfg),
        Err(AudioError::InvalidArgument(_))
    ));
    assert!(matches!(
        restore_audio_f32(&[0.0, f32::INFINITY], 1, 48_000, &cfg),
        Err(AudioError::InvalidArgument(_))
    ));
    // Bad sample rate and channels rejected.
    assert!(matches!(
        restore_audio_f32(&[0.0; 16], 1, 4_000, &cfg),
        Err(AudioError::InvalidSampleRate(4_000))
    ));
    assert!(matches!(
        restore_audio_f32(&[0.0; 16], 0, 48_000, &cfg),
        Err(AudioError::InvalidChannelCount(0))
    ));
    // Bad AR order / Q / harmonics rejected.
    let mut bad_cfg = cfg.clone();
    bad_cfg.declick.ar_order = 2;
    assert!(restore_audio_f32(&[0.0; 64], 1, 48_000, &bad_cfg).is_err());
    let mut bad_q = cfg.clone();
    bad_q.dehum.q = 500.0;
    assert!(restore_audio_f32(&[0.0; 64], 1, 48_000, &bad_q).is_err());
    let mut bad_harm = cfg.clone();
    bad_harm.dehum.harmonics = 99;
    assert!(restore_audio_f32(&[0.0; 64], 1, 48_000, &bad_harm).is_err());

    // Long clipped burst (> MAX_CLICK_RUN) is skipped without panic or DoS.
    let mut burst = vec![0.1_f32; 4_000];
    for s in &mut burst[1_000..1_250] {
        *s = 1.0;
    }
    let burst_cfg = AudioRestorationConfig {
        dehum: DehumConfig { enabled: false, ..Default::default() },
        deplosive: DeplosiveConfig { enabled: false, ..Default::default() },
        declick: DeclickConfig { enabled: false, ..Default::default() },
        declip: DeclipConfig::default(),
    };
    let res = restore_audio_f32(&burst, 1, 48_000, &burst_cfg).expect("long burst skips cleanly");
    assert!(res.report.long_bursts_skipped >= 1);
    assert!(res.samples.iter().all(|s| s.is_finite() && s.abs() <= 2.0));
}
