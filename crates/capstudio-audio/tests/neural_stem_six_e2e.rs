// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end positive and negative tests for 6-stem neural separation
//! (`HTDemucs-6s` MIT) and dialogue-priority instrumental ducking.

use capstudio_audio::neural_stem_six::{
    NeuralSixStemSeparator, SixStemConfig, SixStemKind, SixStemMixGains,
};

fn make_multi_band_signal(n: usize, sr: f32) -> Vec<f32> {
    (0..n)
        .map(|i| {
            let t = i as f32 / sr;
            let bass = 0.25 * (2.0 * std::f32::consts::PI * 90.0 * t).sin();
            let vocal = 0.35 * (2.0 * std::f32::consts::PI * 900.0 * t).sin();
            let guitar = 0.20 * (2.0 * std::f32::consts::PI * 2400.0 * t).sin();
            let drum = if i % 600 < 12 { 0.30 } else { 0.0 };
            (bass + vocal + guitar + drum).clamp(-0.95, 0.95)
        })
        .collect()
}

#[test]
fn six_stem_separation_conserves_samples_and_unity_bypass_is_zero_lsb() {
    let pcm = make_multi_band_signal(4096, 48_000.0);
    let cfg = SixStemConfig::default();

    let stems = NeuralSixStemSeparator::separate(&pcm, &cfg).expect("6-stem separate");
    assert_eq!(stems.vocals.len(), pcm.len());
    assert_eq!(stems.drums.len(), pcm.len());
    assert_eq!(stems.bass.len(), pcm.len());
    assert_eq!(stems.guitar.len(), pcm.len());
    assert_eq!(stems.piano.len(), pcm.len());
    assert_eq!(stems.other.len(), pcm.len());
    assert!(
        stems.conservation_max_err < 1e-5,
        "expected sample conservation < 1e-5, got {}",
        stems.conservation_max_err
    );

    let report = NeuralSixStemSeparator::separate_and_remix(&pcm, &cfg).expect("unity remix");
    assert!(report.is_zero_lsb_bypass);
    assert!(!report.vocal_duck_active);
    assert_eq!(report.remixed_pcm, pcm, "unity bypass must be bit-exact 0-LSB");
}

#[test]
fn explicit_bypass_flag_forces_zero_lsb_even_with_non_unity_gains() {
    let pcm = make_multi_band_signal(2048, 48_000.0);
    let cfg = SixStemConfig {
        gains: SixStemMixGains {
            vocals: 1.5,
            drums: 0.2,
            guitar: 0.0,
            vocal_duck_db: 12.0,
            ..SixStemMixGains::default()
        },
        bypass: true,
        ..SixStemConfig::default()
    };

    let report = NeuralSixStemSeparator::separate_and_remix(&pcm, &cfg).expect("explicit bypass");
    assert!(report.is_zero_lsb_bypass);
    assert_eq!(report.remixed_pcm, pcm);
}

#[test]
fn solo_guitar_and_vocal_ducking_attenuate_instrumentals() {
    let pcm = make_multi_band_signal(4096, 48_000.0);

    let solo_cfg = SixStemConfig {
        gains: SixStemMixGains {
            solo_stem: Some(SixStemKind::Guitar),
            ..SixStemMixGains::default()
        },
        ..SixStemConfig::default()
    };
    let solo_report = NeuralSixStemSeparator::separate_and_remix(&pcm, &solo_cfg).expect("solo");
    assert!(!solo_report.is_zero_lsb_bypass);
    assert_ne!(solo_report.remixed_pcm, pcm);

    let duck_cfg = SixStemConfig {
        gains: SixStemMixGains {
            vocal_duck_db: 12.0,
            ..SixStemMixGains::default()
        },
        ..SixStemConfig::default()
    };
    let duck_report = NeuralSixStemSeparator::separate_and_remix(&pcm, &duck_cfg).expect("duck");
    assert!(!duck_report.is_zero_lsb_bypass);
    assert!(duck_report.vocal_duck_active);
    assert!(duck_report.max_duck_reduction_db > 1.0);

    let orig_energy: f64 = pcm.iter().map(|&s| f64::from(s) * f64::from(s)).sum();
    let duck_energy: f64 = duck_report
        .remixed_pcm
        .iter()
        .map(|&s| f64::from(s) * f64::from(s))
        .sum();
    assert!(
        duck_energy < orig_energy,
        "vocal-priority ducking should reduce overall instrumental energy"
    );
}

#[test]
fn license_firewall_blocks_gpl_nc_mmaudio_audiocraft_and_homoglyphs() {
    let pcm = make_multi_band_signal(256, 48_000.0);
    let blocked = [
        ("mmaudio-v2-large", "MIT"),
        ("audiocraft-musicgen", "MIT"),
        ("htdemucs-6s-int8", "GPL-3.0"),
        ("htdemucs-6s-int8", "CC-BY-NC-4.0"),
        ("htdemucs-6s-int8", "AGPL-3.0"),
        ("htdemucs-6s-int8\u{200B}", "MIT"),
        ("htdemucs-6s-int8", "M\u{0406}T"),
    ];
    for (model_id, lic) in blocked {
        let cfg = SixStemConfig {
            model_id: model_id.to_owned(),
            spdx_license: lic.to_owned(),
            ..SixStemConfig::default()
        };
        assert!(
            NeuralSixStemSeparator::separate_and_remix(&pcm, &cfg).is_err(),
            "expected firewall rejection for {model_id} / {lic}"
        );
    }
}

#[test]
fn rejects_ram_budget_exceeded_non_finite_pcm_empty_and_out_of_range_gains() {
    let valid_pcm = make_multi_band_signal(256, 48_000.0);

    let over_ram = SixStemConfig {
        estimated_ram_mib: 129,
        ..SixStemConfig::default()
    };
    assert!(NeuralSixStemSeparator::separate_and_remix(&valid_pcm, &over_ram).is_err());

    let bad_duck = SixStemConfig {
        gains: SixStemMixGains {
            vocal_duck_db: 30.0,
            ..SixStemMixGains::default()
        },
        ..SixStemConfig::default()
    };
    assert!(NeuralSixStemSeparator::separate_and_remix(&valid_pcm, &bad_duck).is_err());

    let bad_gain = SixStemConfig {
        gains: SixStemMixGains {
            piano: f32::NAN,
            ..SixStemMixGains::default()
        },
        ..SixStemConfig::default()
    };
    assert!(NeuralSixStemSeparator::separate_and_remix(&valid_pcm, &bad_gain).is_err());

    let cfg = SixStemConfig::default();
    assert!(NeuralSixStemSeparator::separate_and_remix(&[], &cfg).is_err());
    assert!(NeuralSixStemSeparator::separate_and_remix(&[0.1, f32::INFINITY, 0.2], &cfg).is_err());
}
