// SPDX-License-Identifier: Apache-2.0

//! Positive and negative E2E tests for `capstudio_audio::neural_stem_separator`.

use capstudio_audio::{
    NEURAL_STEM_RAM_CEILING_MIB, NeuralStemConfig, NeuralStemModelKind, NeuralStemSeparator,
    StemMixGains, validate_neural_stem_model,
};

#[test]
fn htdemucs_4stem_conserves_signal_and_supports_zero_lsb_unity_bypass() {
    let sr = 48_000_u32;
    let n = 4_096_usize;
    let mut mix = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / sr as f32;
        let bass = 0.30 * (2.0 * std::f32::consts::PI * 80.0 * t).sin();
        let voice = 0.25 * (2.0 * std::f32::consts::PI * 800.0 * t).sin();
        let click = if i % 512 < 6 { 0.40 } else { 0.0 };
        mix.push((bass + voice + click).clamp(-1.0, 1.0));
    }

    let cfg = NeuralStemConfig::default();
    assert_eq!(cfg.model.spdx_license(), "MIT");
    assert!(cfg.model.estimated_ram_mib() <= NEURAL_STEM_RAM_CEILING_MIB);

    let sep = NeuralStemSeparator;
    let stems = sep.separate(&mix, &cfg).expect("4-stem separation succeeds");
    assert_eq!(stems.vocals.len(), n);
    assert_eq!(stems.drums.len(), n);
    assert_eq!(stems.bass.len(), n);
    assert_eq!(stems.other.len(), n);
    assert!(
        stems.max_conservation_error < 1e-5,
        "expected exact stem sum conservation, got {}",
        stems.max_conservation_error
    );

    // 0-LSB unity bypass check.
    let (remixed_unity, bypassed) = sep
        .remix_stems(&stems, StemMixGains::unity(), Some(&mix))
        .expect("unity remix");
    assert!(bypassed);
    assert_eq!(remixed_unity, mix);

    // Solo vocals mutes non-vocal stems.
    let solo_v = StemMixGains {
        solo_vocals: true,
        ..StemMixGains::unity()
    };
    let (remixed_solo, solo_bypass) = sep
        .remix_stems(&stems, solo_v, Some(&mix))
        .expect("solo remix");
    assert!(!solo_bypass);
    assert_eq!(remixed_solo.len(), n);
}

#[test]
fn neural_stem_firewall_blocks_gpl_nc_and_separator_evasion() {
    assert!(validate_neural_stem_model("htdemucs-ft-int8", "MIT").is_ok());
    assert!(validate_neural_stem_model("htdemucs-6s-int8", "MIT").is_ok());

    for (model, lic) in [
        ("mmaudio-v2", "CC-BY-NC-4.0"),
        ("mm_audio_large", "Apache-2.0"),
        ("Audio.Craft-XL", "MIT"),
        ("music_gen_medium", "MIT"),
        ("demucs-gpl-fork", "GPL-3.0"),
        ("custom-stem", "CC-BY-NC-4.0"),
        ("", "MIT"),
    ] {
        assert!(
            validate_neural_stem_model(model, lic).is_err(),
            "expected firewall rejection for ({model}, {lic})"
        );
    }

    let sep = NeuralStemSeparator;
    let cfg = NeuralStemConfig {
        model: NeuralStemModelKind::HtDemucsFtInt8,
        sample_rate_hz: 48_000,
        ..NeuralStemConfig::default()
    };
    assert!(sep.separate(&[], &cfg).is_err());
    assert!(sep.separate(&[0.0, f32::NAN, 0.1], &cfg).is_err());
    assert!(
        StemMixGains {
            vocals: f32::INFINITY,
            ..StemMixGains::unity()
        }
        .validate()
        .is_err()
    );
}
