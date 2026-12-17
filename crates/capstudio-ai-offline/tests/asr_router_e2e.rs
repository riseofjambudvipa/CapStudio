// SPDX-License-Identifier: Apache-2.0

use capstudio_ai_offline::{
    AsrEngineKind, AsrEngineRouter, AsrModelDescriptor, MOBILE_ASR_RAM_CAP_MIB, OfflineAiError,
    RawAsrToken, ScriptOutputMode, TokenScriptTag, normalize_code_switched_tokens, sha256_hex,
    validate_asr_license_and_model_id,
};

#[test]
fn routing_selects_optimal_engines_for_streaming_indic_european_and_fallback() {
    let mut router = AsrEngineRouter::with_default_models(512).expect("default 512 MiB router");
    assert_eq!(router.len(), 5);
    assert!(!router.is_empty());

    // 1. English streaming -> MoonshineV2Streaming (sub-300ms streaming).
    let en_stream = router
        .select_engine("en-US", 512, true, ScriptOutputMode::Latin)
        .expect("route en streaming");
    assert_eq!(en_stream.engine, AsrEngineKind::MoonshineV2Streaming);
    assert!(en_stream.estimated_ram_mib <= MOBILE_ASR_RAM_CAP_MIB);

    // 2. Mobile RAM cap (<= 128 MiB) -> MoonshineV2Streaming.
    let mobile_route = router
        .select_engine("en-GB", MOBILE_ASR_RAM_CAP_MIB, false, ScriptOutputMode::Latin)
        .expect("route mobile 128 MiB");
    assert_eq!(mobile_route.engine, AsrEngineKind::MoonshineV2Streaming);
    assert!(mobile_route.estimated_ram_mib <= MOBILE_ASR_RAM_CAP_MIB);

    // 3. Budget below smallest model fails closed with MemoryBudgetExceeded.
    let too_small = router
        .select_engine("en-US", 32, true, ScriptOutputMode::Latin)
        .expect_err("32 MiB budget must fail");
    assert!(matches!(
        too_small,
        OfflineAiError::MemoryBudgetExceeded { .. }
    ));

    // 4. Hindi & Hinglish (offline) -> IndicConformer600MMulti (never ParakeetTdtV3).
    for (lang, mode) in [
        ("hi-IN", ScriptOutputMode::Devanagari),
        ("hinglish", ScriptOutputMode::AutoCodeSwitch),
        ("hi-Latn", ScriptOutputMode::RomanHinglish),
    ] {
        let indic = router
            .select_engine(lang, 512, false, mode)
            .expect("route indic offline");
        assert_eq!(indic.engine, AsrEngineKind::IndicConformer600MMulti);
        assert_ne!(indic.engine, AsrEngineKind::ParakeetTdtV3);
    }

    // 5. Streaming Indic or regional Indian dialect -> SraVaani1.
    let indic_stream = router
        .select_engine("hi-IN", 512, true, ScriptOutputMode::AutoCodeSwitch)
        .expect("route indic streaming");
    assert_eq!(indic_stream.engine, AsrEngineKind::SraVaani1);

    let bhojpuri = router
        .select_engine("bho", 512, false, ScriptOutputMode::Devanagari)
        .expect("route regional dialect");
    assert_eq!(bhojpuri.engine, AsrEngineKind::SraVaani1);

    // 6. European offline -> ParakeetTdtV3.
    for euro_lang in ["de-DE", "fr-FR", "es-ES", "it-IT"] {
        let euro = router
            .select_engine(euro_lang, 512, false, ScriptOutputMode::Latin)
            .expect("route european");
        assert_eq!(euro.engine, AsrEngineKind::ParakeetTdtV3);
    }

    // 7. 99-language fallback -> WhisperLargeV3TurboInt4.
    for global_lang in ["ja-JP", "ko-KR", "ar-SA", "zh-CN"] {
        let fallback = router
            .select_engine(global_lang, 512, false, ScriptOutputMode::AutoCodeSwitch)
            .expect("route 99-language fallback");
        assert_eq!(fallback.engine, AsrEngineKind::WhisperLargeV3TurboInt4);
    }

    // 8. Sequential activation verifies SHA-256 and swaps active model cleanly.
    let active1 = router
        .activate_sequential(
            "moonshine-v2-streaming-int8",
            b"capstudio-m16-moonshine-v2-streaming-int8-v1",
        )
        .expect("activate moonshine");
    assert_eq!(active1.engine, AsrEngineKind::MoonshineV2Streaming);
    assert_eq!(router.active_model_id(), Some("moonshine-v2-streaming-int8"));

    let active2 = router
        .activate_sequential(
            "indic-conformer-600m-multi-int8",
            b"capstudio-m16-indic-conformer-600m-multi-int8-v1",
        )
        .expect("activate indic conformer");
    assert_eq!(active2.engine, AsrEngineKind::IndicConformer600MMulti);
    assert_eq!(
        router.active_model_id(),
        Some("indic-conformer-600m-multi-int8")
    );
}

#[test]
fn license_firewall_bans_prohibited_models_and_rejects_tampered_or_oversized_models() {
    // All 5 allowed commercial-safe SPDX licenses must pass.
    for lic in [
        "MIT",
        "Apache-2.0",
        "BSD-2-Clause",
        "BSD-3-Clause",
        "CC-BY-4.0",
    ] {
        validate_asr_license_and_model_id("custom-permissive-asr-v1", lic)
            .expect("permissive license must be allowed");
    }

    let mut router = AsrEngineRouter::new(256).expect("create 256 MiB router");

    // Hard-banned licenses and model identifiers must fail closed.
    let banned_cases = [
        ("moonshine-v1-hi", "Moonshine Community License"),
        ("moonshine-community-small", "MIT"),
        ("SenseVoice-Small-int8", "MIT"),
        ("funasr-paraformer", "FunASR MODEL_LICENSE"),
        ("meta-asr-pack", "CC-BY-NC-4.0"),
        ("copyleft-asr", "GPL-3.0"),
        ("copyleft-lgpl-asr", "LGPL-2.1"),
        ("copyleft-agpl-asr", "AGPL-3.0"),
        ("SeamlessM4T-v2-large", "MIT"),
        ("nllb-200-distilled", "MIT"),
        ("meta-mms-1b-all", "MIT"),
        ("nvidia-canary-1b-v1", "MIT"),
    ];

    for (model_id, license) in banned_cases {
        let err = router
            .register_model(AsrModelDescriptor {
                model_id: model_id.to_string(),
                engine: AsrEngineKind::WhisperLargeV3TurboInt4,
                license_spdx: license.to_string(),
                estimated_ram_mib: 120,
                supports_streaming: false,
                supports_devanagari: true,
                sha256_hex: sha256_hex(model_id.as_bytes()),
            })
            .expect_err("banned license/model must be rejected");
        assert!(
            matches!(err, OfflineAiError::DisallowedLicense { .. }),
            "expected DisallowedLicense for ({model_id}, {license}), got {err:?}"
        );
    }

    // Oversized model (> 256 MiB router cap) must be rejected.
    let oversized = router
        .register_model(AsrModelDescriptor {
            model_id: "whisper-large-v3-turbo-int4".to_string(),
            engine: AsrEngineKind::WhisperLargeV3TurboInt4,
            license_spdx: "MIT".to_string(),
            estimated_ram_mib: 450,
            supports_streaming: false,
            supports_devanagari: true,
            sha256_hex: sha256_hex(b"oversized-whisper"),
        })
        .expect_err("oversized model must be rejected");
    assert!(matches!(
        oversized,
        OfflineAiError::MemoryBudgetExceeded { .. }
    ));

    // Malformed SHA-256 hex digest must be rejected.
    let bad_hash_fmt = router
        .register_model(AsrModelDescriptor {
            model_id: "moonshine-v2-tiny".to_string(),
            engine: AsrEngineKind::MoonshineV2Streaming,
            license_spdx: "MIT".to_string(),
            estimated_ram_mib: 64,
            supports_streaming: true,
            supports_devanagari: false,
            sha256_hex: "not-a-valid-sha256".to_string(),
        })
        .expect_err("malformed sha256 must fail");
    assert!(matches!(bad_hash_fmt, OfflineAiError::InvalidArgument(_)));

    // Tampered weight bytes must fail SHA-256 verification.
    router
        .register_model(AsrModelDescriptor {
            model_id: "moonshine-v2-tiny".to_string(),
            engine: AsrEngineKind::MoonshineV2Streaming,
            license_spdx: "MIT".to_string(),
            estimated_ram_mib: 64,
            supports_streaming: true,
            supports_devanagari: false,
            sha256_hex: sha256_hex(b"authentic-moonshine-v2-weights"),
        })
        .expect("register valid model");

    let tampered = router
        .activate_sequential("moonshine-v2-tiny", b"corrupted-or-tampered-bytes")
        .expect_err("tampered weights must fail integrity check");
    assert!(matches!(
        tampered,
        OfflineAiError::IntegrityMismatch { .. }
    ));
}

#[test]
fn code_switched_hinglish_normalizer_tags_scripts_and_enforces_monotonic_timestamps() {
    let raw = vec![
        RawAsrToken {
            text: "  नमस्ते ".to_string(),
            start_ms: 0,
            end_ms: 420,
            confidence: 0.98,
        },
        RawAsrToken {
            text: "yaar".to_string(),
            start_ms: 420,
            end_ms: 700,
            confidence: 0.94,
        },
        RawAsrToken {
            text: "CapStudio".to_string(),
            start_ms: 750,
            end_ms: 1_200,
            confidence: 0.99,
        },
        RawAsrToken {
            text: "2026".to_string(),
            start_ms: 1_200,
            end_ms: 1_500,
            confidence: 0.96,
        },
        RawAsrToken {
            text: "AI-आधारित".to_string(),
            start_ms: 1_550,
            end_ms: 2_100,
            confidence: 0.91,
        },
    ];

    // AutoCodeSwitch preserves scripts and assigns exact tags with monotonic timestamps.
    let auto =
        normalize_code_switched_tokens(&raw, ScriptOutputMode::AutoCodeSwitch).expect("auto mode");
    assert_eq!(auto.len(), 5);
    assert_eq!(auto[0].text, "नमस्ते");
    assert_eq!(auto[0].script, TokenScriptTag::Devanagari);
    assert_eq!(auto[1].script, TokenScriptTag::RomanHinglish);
    assert_eq!(auto[2].script, TokenScriptTag::LatinEnglish);
    assert_eq!(auto[3].script, TokenScriptTag::NumericOrPunct);
    assert_eq!(auto[4].script, TokenScriptTag::Mixed);
    for pair in auto.windows(2) {
        assert!(pair[0].end_ms <= pair[1].start_ms);
    }

    // RomanHinglish transliterates Devanagari tokens deterministically while keeping timestamps.
    let roman = normalize_code_switched_tokens(&raw, ScriptOutputMode::RomanHinglish)
        .expect("roman hinglish mode");
    assert_eq!(roman[0].script, TokenScriptTag::RomanHinglish);
    assert!(roman[0].text.is_ascii());
    assert_eq!(roman[0].start_ms, 0);
    assert_eq!(roman[0].end_ms, 420);
    assert_eq!(roman[4].script, TokenScriptTag::RomanHinglish);

    // Negative 1: empty input slice.
    assert!(matches!(
        normalize_code_switched_tokens(&[], ScriptOutputMode::AutoCodeSwitch),
        Err(OfflineAiError::InvalidArgument(_))
    ));

    // Negative 2: empty/whitespace token text.
    let empty_text = vec![RawAsrToken {
        text: "   ".to_string(),
        start_ms: 0,
        end_ms: 200,
        confidence: 0.9,
    }];
    assert!(matches!(
        normalize_code_switched_tokens(&empty_text, ScriptOutputMode::AutoCodeSwitch),
        Err(OfflineAiError::InvalidArgument(_))
    ));

    // Negative 3: inverted timestamps (end_ms < start_ms) and zero-length (end_ms == start_ms).
    let inverted = vec![RawAsrToken {
        text: "नमस्ते".to_string(),
        start_ms: 500,
        end_ms: 400,
        confidence: 0.9,
    }];
    assert!(matches!(
        normalize_code_switched_tokens(&inverted, ScriptOutputMode::AutoCodeSwitch),
        Err(OfflineAiError::InvalidArgument(_))
    ));

    let zero_len = vec![RawAsrToken {
        text: "yaar".to_string(),
        start_ms: 500,
        end_ms: 500,
        confidence: 0.9,
    }];
    assert!(matches!(
        normalize_code_switched_tokens(&zero_len, ScriptOutputMode::AutoCodeSwitch),
        Err(OfflineAiError::InvalidArgument(_))
    ));

    // Negative 4: non-monotonic / overlapping timestamps across consecutive tokens.
    let non_monotonic = vec![
        RawAsrToken {
            text: "namaste".to_string(),
            start_ms: 0,
            end_ms: 500,
            confidence: 0.95,
        },
        RawAsrToken {
            text: "doston".to_string(),
            start_ms: 450,
            end_ms: 900,
            confidence: 0.92,
        },
    ];
    assert!(matches!(
        normalize_code_switched_tokens(&non_monotonic, ScriptOutputMode::AutoCodeSwitch),
        Err(OfflineAiError::InvalidArgument(_))
    ));

    // Negative 5: out-of-range confidence.
    let bad_conf = vec![RawAsrToken {
        text: "hello".to_string(),
        start_ms: 0,
        end_ms: 300,
        confidence: 1.5,
    }];
    assert!(matches!(
        normalize_code_switched_tokens(&bad_conf, ScriptOutputMode::AutoCodeSwitch),
        Err(OfflineAiError::InvalidArgument(_))
    ));
}
