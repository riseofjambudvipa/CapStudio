// SPDX-License-Identifier: Apache-2.0

use capstudio_audio::dynamic_eq_isolate::{
    DialogueIsolateConfig, DynamicEqBandConfig, DynamicEqIsolateRequest, MAX_DYNAMIC_EQ_BANDS,
    MAX_DYNAMIC_EQ_SAMPLES, SplitDeEsserConfig, process_dynamic_eq_isolate,
};
use capstudio_audio::mossformer_stem_mixer::{
    AudioModelDescriptor, NeuralAudioModelKind, PermissiveAudioModelRegistry,
};

#[test]
fn dynamic_eq_rejects_out_of_range_and_non_finite_spectral_floor_beta() {
    for bad_beta in [1.5_f32, f32::NAN, f32::INFINITY, -0.1_f32] {
        let req = DynamicEqIsolateRequest {
            samples: vec![0.1_f32; 2_048],
            sample_rate: 48_000,
            eq_bands: vec![],
            deesser: SplitDeEsserConfig::default(),
            isolate: DialogueIsolateConfig {
                enabled: true,
                spectral_floor_beta: bad_beta,
                ..DialogueIsolateConfig::default()
            },
        };
        assert!(
            process_dynamic_eq_isolate(&req).is_err(),
            "expected error for invalid spectral_floor_beta={bad_beta}"
        );
    }
}

#[test]
fn dynamic_eq_rejects_oversized_samples_and_bands_and_accepts_valid_input() {
    let over_bands = DynamicEqIsolateRequest {
        samples: vec![0.0_f32; 1_024],
        sample_rate: 48_000,
        eq_bands: vec![DynamicEqBandConfig::default(); MAX_DYNAMIC_EQ_BANDS + 1],
        deesser: SplitDeEsserConfig::default(),
        isolate: DialogueIsolateConfig::default(),
    };
    assert!(process_dynamic_eq_isolate(&over_bands).is_err());

    let over_samples = DynamicEqIsolateRequest {
        samples: vec![0.0_f32; MAX_DYNAMIC_EQ_SAMPLES + 1],
        sample_rate: 48_000,
        eq_bands: vec![],
        deesser: SplitDeEsserConfig::default(),
        isolate: DialogueIsolateConfig::default(),
    };
    assert!(process_dynamic_eq_isolate(&over_samples).is_err());

    let valid = DynamicEqIsolateRequest {
        samples: vec![0.05_f32; 2_048],
        sample_rate: 48_000,
        eq_bands: vec![DynamicEqBandConfig::default()],
        deesser: SplitDeEsserConfig::default(),
        isolate: DialogueIsolateConfig {
            enabled: true,
            spectral_floor_beta: 0.05,
            ..DialogueIsolateConfig::default()
        },
    };
    let report = process_dynamic_eq_isolate(&valid).expect("valid dynamic eq request must pass");
    assert_eq!(report.output.len(), 2_048);
}

#[test]
fn mossformer_registry_rejects_non_ascii_homoglyph_model_or_license() {
    let reg = PermissiveAudioModelRegistry::default_permissive();
    let valid_sha = "a".repeat(64);
    let homoglyph_model = AudioModelDescriptor {
        kind: NeuralAudioModelKind::MossFormer2Se48k,
        model_id: "d\u{0435}mucs-v4".to_string(),
        spdx_license: "Apache-2.0".to_string(),
        sha256_hex: valid_sha.clone(),
        estimated_ram_mib: 96,
        sample_rate_hz: 48_000,
    };
    assert!(reg.validate_descriptor(&homoglyph_model).is_err());

    let homoglyph_lic = AudioModelDescriptor {
        kind: NeuralAudioModelKind::MossFormer2Se48k,
        model_id: "mossformer2-custom".to_string(),
        spdx_license: "\u{0410}pache-2.0".to_string(),
        sha256_hex: valid_sha.clone(),
        estimated_ram_mib: 96,
        sample_rate_hz: 48_000,
    };
    assert!(reg.validate_descriptor(&homoglyph_lic).is_err());

    let ok_desc = AudioModelDescriptor {
        kind: NeuralAudioModelKind::MossFormer2Se48k,
        model_id: "mossformer2-clean".to_string(),
        spdx_license: "Apache-2.0".to_string(),
        sha256_hex: valid_sha,
        estimated_ram_mib: 96,
        sample_rate_hz: 48_000,
    };
    assert!(reg.validate_descriptor(&ok_desc).is_ok());
}
