// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for Milestone 12.4: Pure-Rust permissive English + Roman Hinglish G2P,
//! `<150 MiB` sequential ONNX TTS model registration & Zero-GPL/LGPL firewall, and
//! 60fps Preston-Blair viseme timeline generation.

use capstudio_ai_offline::{
    BANNED_TTS_G2P_BACKENDS, ExecutionProvider, G2pLanguage, OfflineAiError, OfflineTaskKind,
    OnnxModelDescriptor, PermissiveG2pEngine, QuantizationKind, TTS_SEQUENTIAL_RAM_CAP_MIB,
    TtsOnnxModel, TtsOnnxRegistry, VISEME_FPS, VisemeId, generate_viseme_track_60fps,
    ipa_to_viseme, sha256_hex, text_to_viseme_track_60fps, validate_g2p_backend_id,
};

#[test]
fn english_lexicon_and_oov_lts_g2p_produce_valid_ipa() {
    let engine = PermissiveG2pEngine::new();
    assert!(engine.lexicon_size() >= 40);

    let tokens = engine
        .phonemize_text("Hello world! Quantization phone check.", G2pLanguage::English)
        .expect("phonemize english");
    assert_eq!(tokens.len(), 5);

    assert_eq!(tokens[0].word, "hello");
    assert!(tokens[0].from_lexicon);
    assert_eq!(tokens[0].ipa, vec!["h", "ə", "l", "oʊ"]);

    assert_eq!(tokens[1].word, "world");
    assert!(tokens[1].from_lexicon);

    // OOV word exercises deterministic LTS rules ("qu" -> k,w and "tion" -> ʃ,ə,n).
    assert_eq!(tokens[2].word, "quantization");
    assert!(!tokens[2].from_lexicon);
    assert!(tokens[2].ipa.starts_with(&["k".to_string(), "w".to_string()]));
    assert!(tokens[2].ipa.ends_with(&["ʃ".to_string(), "ə".to_string(), "n".to_string()]));

    // Lexicon word with "ph" -> "f".
    assert_eq!(tokens[3].word, "phone");
    assert!(tokens[3].from_lexicon);
    assert_eq!(tokens[3].ipa[0], "f");

    // OOV word with "ch" -> "tʃ" and "ck" -> "k".
    assert_eq!(tokens[4].word, "check");
    assert!(!tokens[4].from_lexicon);
    assert_eq!(tokens[4].ipa.first().map(String::as_str), Some("tʃ"));
    assert_eq!(tokens[4].ipa.last().map(String::as_str), Some("k"));
}

#[test]
fn roman_hinglish_lexicon_and_oov_aspirated_digraphs_produce_valid_ipa() {
    let engine = PermissiveG2pEngine::new();
    let tokens = engine
        .phonemize_text(
            "Namaste dosto aaj video badiya hai gharbhar dhoom",
            G2pLanguage::RomanHinglish,
        )
        .expect("phonemize hinglish");
    assert_eq!(tokens.len(), 8);

    assert!(tokens[0].from_lexicon);
    assert_eq!(tokens[0].word, "namaste");
    assert!(tokens[2].from_lexicon);
    assert_eq!(tokens[2].word, "aaj");

    // OOV Roman Hinglish words exercise aspirated digraphs ("gh", "bh", "dh") and "oo".
    let gharbhar = &tokens[6];
    assert_eq!(gharbhar.word, "gharbhar");
    assert!(!gharbhar.from_lexicon);
    assert!(gharbhar.ipa.contains(&"ɡʰ".to_string()));
    assert!(gharbhar.ipa.contains(&"bʰ".to_string()));

    let dhoom = &tokens[7];
    assert_eq!(dhoom.word, "dhoom");
    assert!(!dhoom.from_lexicon);
    assert_eq!(dhoom.ipa, vec!["d̪ʰ", "uː", "m"]);
}

#[test]
fn tts_onnx_registry_registers_kokoro_and_kitten_under_150_mib_sequential_cap() {
    let kokoro_bytes = b"synthetic-kokoro-82m-v1.0-onnx-q8-weights";
    let kitten_bytes = b"synthetic-kittentts-nano-0.8-int8-weights";

    let mut registry = TtsOnnxRegistry::new().expect("create registry");
    registry
        .register_default_models(sha256_hex(kokoro_bytes), sha256_hex(kitten_bytes))
        .expect("register default models");

    let kokoro_id = TtsOnnxModel::Kokoro82mV1OnnxQ8.model_id();
    let kitten_id = TtsOnnxModel::KittenTtsNano08Int8.model_id();

    assert_eq!(kokoro_id, "Kokoro-82M-v1.0-ONNX");
    assert_eq!(TtsOnnxModel::Kokoro82mV1OnnxQ8.quantization_label(), "q8");
    assert_eq!(TtsOnnxModel::Kokoro82mV1OnnxQ8.license_spdx(), "Apache-2.0");
    assert!((TtsOnnxModel::Kokoro82mV1OnnxQ8.footprint_mib() - 88.6).abs() < 1e-4);

    assert_eq!(kitten_id, "KittenTTS-Nano-0.8-int8");
    assert_eq!(TtsOnnxModel::KittenTtsNano08Int8.quantization_label(), "int8");
    assert_eq!(TtsOnnxModel::KittenTtsNano08Int8.license_spdx(), "Apache-2.0");
    assert!((TtsOnnxModel::KittenTtsNano08Int8.footprint_mib() - 25.0).abs() < 1e-4);

    assert!(registry.is_registered(kokoro_id));
    assert!(registry.is_registered(kitten_id));
    assert!(registry.footprint_mib(kokoro_id).unwrap() < TTS_SEQUENTIAL_RAM_CAP_MIB);
    assert!(registry.footprint_mib(kitten_id).unwrap() < TTS_SEQUENTIAL_RAM_CAP_MIB);

    // SHA-256 verification succeeds for valid bytes and rejects tampered payloads.
    registry
        .verify_weights(kokoro_id, kokoro_bytes)
        .expect("valid kokoro sha256");
    registry
        .verify_weights(kitten_id, kitten_bytes)
        .expect("valid kitten sha256");
    assert!(matches!(
        registry.verify_weights(kokoro_id, b"corrupted-weights"),
        Err(OfflineAiError::IntegrityMismatch { .. })
    ));

    // Sequential activation enforces single-session residency strictly < 150 MiB.
    let s1 = registry
        .activate_sequential(kokoro_id, &[ExecutionProvider::CoreMl, ExecutionProvider::Cpu])
        .expect("activate kokoro");
    assert_eq!(s1.model_id, kokoro_id);
    assert_eq!(s1.provider, ExecutionProvider::CoreMl);
    assert_eq!(registry.active_session_count(), 1);
    assert_eq!(registry.active_ram_mb(), 89);

    let s2 = registry
        .activate_sequential(kitten_id, &[ExecutionProvider::Cpu])
        .expect("activate kitten");
    assert_eq!(s2.model_id, kitten_id);
    assert_eq!(registry.active_session_count(), 1);
    assert_eq!(registry.active_ram_mb(), 25);
}

#[test]
fn banned_gpl_lgpl_espeak_piper_loqui_and_oversized_models_are_rejected() {
    for banned in BANNED_TTS_G2P_BACKENDS {
        assert!(matches!(
            validate_g2p_backend_id(banned),
            Err(OfflineAiError::DisallowedLicense { .. })
        ));
        assert!(matches!(
            PermissiveG2pEngine::with_backend(banned),
            Err(OfflineAiError::DisallowedLicense { .. })
        ));
    }
    assert!(PermissiveG2pEngine::with_backend("capstudio-pure-rust-g2p").is_ok());

    let mut registry = TtsOnnxRegistry::new().expect("create registry");

    // Reject banned backend name even with Apache-2.0 metadata.
    let espeak_err = registry.register_custom_tts_model(
        OnnxModelDescriptor {
            model_id: "espeak-ng-phonemizer".to_string(),
            task: OfflineTaskKind::Tts,
            quantization: QuantizationKind::Int8,
            license_spdx: "Apache-2.0".to_string(),
            estimated_ram_mb: 12,
            sha256_hex: sha256_hex(b"espeak"),
            preferred_providers: vec![ExecutionProvider::Cpu],
        },
        12.0,
    );
    assert!(matches!(espeak_err, Err(OfflineAiError::DisallowedLicense { .. })));

    // Reject GPL/LGPL/CC-BY-NC licensed TTS models.
    for bad_license in ["GPL-3.0", "LGPL-2.1", "CC-BY-NC-4.0"] {
        let lic_err = registry.register_custom_tts_model(
            OnnxModelDescriptor {
                model_id: "candidate-tts-onnx".to_string(),
                task: OfflineTaskKind::Tts,
                quantization: QuantizationKind::Int8,
                license_spdx: bad_license.to_string(),
                estimated_ram_mb: 64,
                sha256_hex: sha256_hex(b"candidate"),
                preferred_providers: vec![ExecutionProvider::Cpu],
            },
            64.0,
        );
        assert!(matches!(lic_err, Err(OfflineAiError::DisallowedLicense { .. })));
    }

    // Reject models >= 150 MiB cap.
    let ram_err = registry.register_custom_tts_model(
        OnnxModelDescriptor {
            model_id: "oversized-tts-fp16".to_string(),
            task: OfflineTaskKind::Tts,
            quantization: QuantizationKind::Fp16,
            license_spdx: "Apache-2.0".to_string(),
            estimated_ram_mb: 150,
            sha256_hex: sha256_hex(b"big"),
            preferred_providers: vec![ExecutionProvider::Cpu],
        },
        150.0,
    );
    assert!(matches!(ram_err, Err(OfflineAiError::MemoryBudgetExceeded { .. })));
}

#[test]
fn viseme_60fps_timeline_is_monotonic_bounded_and_covers_preston_blair_shapes() {
    assert_eq!(ipa_to_viseme("sil"), VisemeId::Rest);
    assert_eq!(ipa_to_viseme("m"), VisemeId::Mbp);
    assert_eq!(ipa_to_viseme("f"), VisemeId::Fv);
    assert_eq!(ipa_to_viseme("θ"), VisemeId::Th);
    assert_eq!(ipa_to_viseme("l"), VisemeId::L);
    assert_eq!(ipa_to_viseme("w"), VisemeId::Wq);
    assert_eq!(ipa_to_viseme("iː"), VisemeId::E);
    assert_eq!(ipa_to_viseme("ɑː"), VisemeId::A);
    assert_eq!(ipa_to_viseme("oʊ"), VisemeId::O);
    assert_eq!(ipa_to_viseme("uː"), VisemeId::U);

    let engine = PermissiveG2pEngine::new();
    let duration_ms = 1_000_u64;
    let frames = text_to_viseme_track_60fps(
        &engine,
        "welcome dosto phone water music",
        G2pLanguage::Auto,
        duration_ms,
    )
    .expect("generate 60fps visemes");

    assert_eq!(frames.len(), VISEME_FPS as usize);
    assert!((frames[0].timestamp_ms - 0.0).abs() < 1e-6);
    assert!(frames.last().unwrap().timestamp_ms <= duration_ms as f64);

    for (idx, frame) in frames.iter().enumerate() {
        assert_eq!(frame.frame_index, idx as u64);
        assert!(frame.timestamp_ms >= 0.0 && frame.timestamp_ms <= duration_ms as f64);
        assert!((0.0..=1.0).contains(&frame.weight));
        if frame.viseme == VisemeId::Rest {
            assert_eq!(frame.weight, 0.0);
        }
    }
    for pair in frames.windows(2) {
        assert!(pair[0].timestamp_ms < pair[1].timestamp_ms);
        let dt = pair[1].timestamp_ms - pair[0].timestamp_ms;
        assert!((dt - (1_000.0 / 60.0)).abs() < 1e-6);
    }

    // Negative guards: empty text, empty phonemes, zero duration.
    assert!(engine.phonemize_text("   ", G2pLanguage::Auto).is_err());
    assert!(generate_viseme_track_60fps(&[], 500).is_err());
    assert!(generate_viseme_track_60fps(&["ɑː".to_string()], 0).is_err());
}
