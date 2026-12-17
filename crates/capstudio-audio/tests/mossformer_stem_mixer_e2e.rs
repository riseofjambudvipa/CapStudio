// SPDX-License-Identifier: Apache-2.0

//! End-to-end positive and negative tests for `capstudio_audio::mossformer_stem_mixer`:
//! permissive neural audio model registry firewall and pure-Rust LUFS-locked 3-stem mixer.

use std::f32::consts::TAU;

use capstudio_audio::{
    AudioError, AudioModelDescriptor, LufsLockedStemMixer, NeuralAudioModelKind,
    PermissiveAudioModelRegistry, StemMixConfig,
};

const VALID_SHA256: &str = "a1b2c3d4e5f60718293a4b5c6d7e8f90123456789abcdef0123456789abcdef0";

fn sine_mono(sample_rate_hz: u32, seconds: f32, freq_hz: f32, amp: f32) -> Vec<f32> {
    let len = (sample_rate_hz as f32 * seconds) as usize;
    (0..len)
        .map(|n| (TAU * freq_hz * n as f32 / sample_rate_hz as f32).sin() * amp)
        .collect()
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

#[test]
fn default_registry_accepts_all_five_permissive_models_under_sequential_ram_cap() {
    let registry = PermissiveAudioModelRegistry::default();
    assert_eq!(registry.models().len(), 5);
    assert!(registry.peak_sequential_ram_mib() <= registry.sequential_ram_cap_mib());
    assert!(registry.peak_sequential_ram_mib() <= 128);

    let expected = [
        (NeuralAudioModelKind::MossFormer2Se48k, "MossFormer2_SE_48K", "Apache-2.0", 48_000),
        (NeuralAudioModelKind::MossFormer2Ss16k, "MossFormer2_SS_16K", "Apache-2.0", 16_000),
        (NeuralAudioModelKind::MossFormer2Sr48k, "MossFormer2_SR_48K", "Apache-2.0", 48_000),
        (NeuralAudioModelKind::DeepFilterNet3, "DeepFilterNet3", "MIT OR Apache-2.0", 48_000),
        (NeuralAudioModelKind::GtcrnStreaming, "GTCRN", "MIT", 16_000),
    ];

    for (kind, id, spdx, sr) in expected {
        let by_kind = registry
            .get_by_kind(kind)
            .expect("default model should exist by kind");
        let by_id = registry
            .get_by_id(id)
            .expect("default model should exist by canonical id");
        assert_eq!(by_kind, by_id);
        assert_eq!(by_kind.spdx_license, spdx);
        assert_eq!(by_kind.sample_rate_hz, sr);
        assert!(by_kind.estimated_ram_mib <= registry.sequential_ram_cap_mib());
        registry
            .validate_descriptor(by_kind)
            .expect("default descriptor must pass firewall");
    }

    // Sequential RAM cap overflow must be rejected.
    let mut tight_registry = PermissiveAudioModelRegistry::new(64).expect("64 MiB cap");
    let oversized = AudioModelDescriptor {
        kind: NeuralAudioModelKind::MossFormer2Se48k,
        model_id: "MossFormer2_SE_48K".into(),
        spdx_license: "Apache-2.0".into(),
        sha256_hex: VALID_SHA256.into(),
        estimated_ram_mib: 112,
        sample_rate_hz: 48_000,
    };
    assert!(matches!(
        tight_registry.register(oversized),
        Err(AudioError::InvalidArgument(_))
    ));
}

#[test]
fn license_firewall_rejects_banned_models_licenses_and_malformed_sha256() {
    let mut registry = PermissiveAudioModelRegistry::default();

    let banned_models = [
        "Demucs-htdemucs-v4",
        "BS-RoFormer-ViperX-1297",
        "UVR5-Vocal-Split",
        "MDX-Net-Inst-HQ3",
    ];
    for model_id in banned_models {
        let desc = AudioModelDescriptor {
            kind: NeuralAudioModelKind::MossFormer2Ss16k,
            model_id: model_id.into(),
            spdx_license: "Apache-2.0".into(),
            sha256_hex: VALID_SHA256.into(),
            estimated_ram_mib: 80,
            sample_rate_hz: 48_000,
        };
        assert!(
            matches!(registry.register(desc), Err(AudioError::InvalidArgument(_))),
            "expected firewall to reject banned model {model_id}"
        );
    }

    let banned_licenses = [
        "CC-BY-NC-4.0",
        "GPL-3.0",
        "LGPL-2.1-only",
        "AGPL-3.0-or-later",
        "Proprietary-Research-Only",
    ];
    for license in banned_licenses {
        let desc = AudioModelDescriptor {
            kind: NeuralAudioModelKind::MossFormer2Se48k,
            model_id: "CustomCleanNet".into(),
            spdx_license: license.into(),
            sha256_hex: VALID_SHA256.into(),
            estimated_ram_mib: 64,
            sample_rate_hz: 48_000,
        };
        assert!(
            matches!(registry.register(desc), Err(AudioError::InvalidArgument(_))),
            "expected firewall to reject banned/non-permissive license {license}"
        );
    }

    let bad_digests = [
        "",
        "abcd1234",
        "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz",
        "0000000000000000000000000000000000000000000000000000000000000000",
    ];
    for digest in bad_digests {
        let desc = AudioModelDescriptor {
            kind: NeuralAudioModelKind::GtcrnStreaming,
            model_id: "GTCRN-Test".into(),
            spdx_license: "MIT".into(),
            sha256_hex: digest.into(),
            estimated_ram_mib: 24,
            sample_rate_hz: 16_000,
        };
        assert!(
            matches!(registry.register(desc), Err(AudioError::InvalidArgument(_))),
            "expected firewall to reject malformed sha256 '{digest}'"
        );
    }
}

#[test]
fn lufs_locked_stem_mixer_blends_stems_aligns_loudness_and_enforces_ceiling() {
    let sr = 48_000_u32;
    let dry = sine_mono(sr, 1.0, 440.0, 0.08);
    let wet = sine_mono(sr, 1.0, 1_000.0, 0.08);
    let music = sine_mono(sr, 1.0, 220.0, 0.08);

    // 100% wet mix should carry the 1000 Hz wet speech tone and suppress the 440 Hz dry tone.
    let wet_cfg = StemMixConfig {
        sample_rate_hz: sr,
        dry_wet_mix: 1.0,
        voice_gain_db: 0.0,
        music_gain_db: -18.0,
        target_lufs: -14.0,
        ceiling_dbfs: -1.0,
    };
    let wet_mixer = LufsLockedStemMixer::new(wet_cfg).expect("valid wet config");
    let (wet_out, wet_report) = wet_mixer
        .mix_stems(&dry, &wet, &music)
        .expect("mix 100% wet stems");

    assert_eq!(wet_out.len(), dry.len());
    assert_eq!(wet_report.samples_processed, dry.len());
    assert!(wet_out.iter().all(|s| s.is_finite()));
    assert!(wet_report.peak_linear <= wet_mixer.ceiling_linear() + 1e-6);
    assert!(
        (wet_report.output_lufs - (-14.0)).abs() < 0.75,
        "expected loudness near -14.0 LUFS, got {:.2}",
        wet_report.output_lufs
    );

    let mag_dry_in_wet = dft_magnitude_at_hz(&wet_out, sr, 440.0);
    let mag_wet_in_wet = dft_magnitude_at_hz(&wet_out, sr, 1_000.0);
    let mag_music_in_wet = dft_magnitude_at_hz(&wet_out, sr, 220.0);
    assert!(mag_wet_in_wet > 0.05);
    assert!(mag_dry_in_wet < 1e-4, "dry tone should be absent at dry_wet_mix=1.0");
    assert!(
        mag_music_in_wet > 0.005 && mag_music_in_wet < mag_wet_in_wet * 0.25,
        "music stem at -18 dB should sit cleanly below voice"
    );

    // 50/50 dry/wet blend at -16 LUFS target should preserve both 440 Hz and 1000 Hz equally.
    let blend_cfg = StemMixConfig {
        sample_rate_hz: sr,
        dry_wet_mix: 0.5,
        voice_gain_db: 0.0,
        music_gain_db: -48.0,
        target_lufs: -16.0,
        ceiling_dbfs: -1.5,
    };
    let blend_mixer = LufsLockedStemMixer::new(blend_cfg).expect("valid blend config");
    let (blend_out, blend_report) = blend_mixer
        .mix_stems(&dry, &wet, &music)
        .expect("mix 50/50 stems");
    assert!((blend_report.output_lufs - (-16.0)).abs() < 0.75);
    let mag_440 = dft_magnitude_at_hz(&blend_out, sr, 440.0);
    let mag_1000 = dft_magnitude_at_hz(&blend_out, sr, 1_000.0);
    assert!((mag_440 - mag_1000).abs() < 0.01);

    // High-crest-factor signal (quiet speech + sharp transient burst) boosted to -10 LUFS
    // must hit and strictly obey the -3.0 dBFS brickwall ceiling with zero overshoot.
    let mut transient_dry = sine_mono(sr, 1.0, 440.0, 0.04);
    let mut transient_wet = sine_mono(sr, 1.0, 440.0, 0.04);
    let transient_music = vec![0.0_f32; sr as usize];
    for idx in 10_000..10_120 {
        transient_dry[idx] = 0.95;
        transient_wet[idx] = 0.95;
    }
    let hot_cfg = StemMixConfig {
        sample_rate_hz: sr,
        dry_wet_mix: 0.5,
        voice_gain_db: 0.0,
        music_gain_db: -24.0,
        target_lufs: -10.0,
        ceiling_dbfs: -3.0,
    };
    let hot_mixer = LufsLockedStemMixer::new(hot_cfg).expect("valid hot config");
    let (hot_out, hot_report) = hot_mixer
        .mix_stems(&transient_dry, &transient_wet, &transient_music)
        .expect("mix transient stems");
    let ceiling = hot_mixer.ceiling_linear();
    assert!(hot_out.iter().all(|s| s.is_finite() && s.abs() <= ceiling + 1e-6));
    assert!(hot_report.peak_linear <= ceiling + 1e-6);
    assert!(hot_report.peak_dbfs <= -2.99);
    assert!(hot_report.clipped_samples >= 120);

    // Pure silence must pass through safely with zero NaN/Inf and zero makeup gain.
    let zeros = vec![0.0_f32; 2_048];
    let (silent_out, silent_report) = hot_mixer
        .mix_stems(&zeros, &zeros, &zeros)
        .expect("mix silence");
    assert!(silent_out.iter().all(|&s| s == 0.0));
    assert_eq!(silent_report.applied_makeup_gain_db, 0.0);
    assert_eq!(silent_report.clipped_samples, 0);
}

#[test]
fn lufs_locked_stem_mixer_rejects_invalid_buffers_and_out_of_range_configs() {
    let mixer = LufsLockedStemMixer::default();

    // Empty buffers.
    assert!(matches!(
        mixer.mix_stems(&[], &[], &[]),
        Err(AudioError::InvalidBufferLayout(_))
    ));

    // Mismatched lengths.
    assert!(matches!(
        mixer.mix_stems(&[0.1; 16], &[0.1; 15], &[0.1; 16]),
        Err(AudioError::InvalidBufferLayout(_))
    ));
    assert!(matches!(
        mixer.mix_stems(&[0.1; 16], &[0.1; 16], &[0.1; 8]),
        Err(AudioError::InvalidBufferLayout(_))
    ));

    // NaN / Inf inputs.
    assert!(matches!(
        mixer.mix_stems(&[0.0, f32::NAN], &[0.0, 0.0], &[0.0, 0.0]),
        Err(AudioError::InvalidArgument(_))
    ));
    assert!(matches!(
        mixer.mix_stems(&[0.0, 0.0], &[0.0, f32::INFINITY], &[0.0, 0.0]),
        Err(AudioError::InvalidArgument(_))
    ));
    assert!(matches!(
        mixer.mix_stems(&[0.0, 0.0], &[0.0, 0.0], &[0.0, f32::NEG_INFINITY]),
        Err(AudioError::InvalidArgument(_))
    ));

    // Out-of-range config parameters.
    let invalid_configs = [
        StemMixConfig { dry_wet_mix: -0.01, ..StemMixConfig::default() },
        StemMixConfig { dry_wet_mix: 1.01, ..StemMixConfig::default() },
        StemMixConfig { voice_gain_db: -25.0, ..StemMixConfig::default() },
        StemMixConfig { voice_gain_db: 12.5, ..StemMixConfig::default() },
        StemMixConfig { music_gain_db: -49.0, ..StemMixConfig::default() },
        StemMixConfig { music_gain_db: 6.5, ..StemMixConfig::default() },
        StemMixConfig { target_lufs: -25.0, ..StemMixConfig::default() },
        StemMixConfig { target_lufs: -9.5, ..StemMixConfig::default() },
        StemMixConfig { ceiling_dbfs: -3.5, ..StemMixConfig::default() },
        StemMixConfig { ceiling_dbfs: 0.0, ..StemMixConfig::default() },
    ];
    for cfg in invalid_configs {
        assert!(matches!(
            LufsLockedStemMixer::new(cfg),
            Err(AudioError::InvalidArgument(_))
        ));
    }

    assert!(matches!(
        LufsLockedStemMixer::new(StemMixConfig {
            sample_rate_hz: 0,
            ..StemMixConfig::default()
        }),
        Err(AudioError::InvalidSampleRate(0))
    ));
}
