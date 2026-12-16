// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end integration tests for M10.4 pure-Rust Whisper DTW word aligner + acoustic-onset
//! `.srt` refinement and M10.5 Roman Hinglish STT / `ADR-005` multilingual semantic emoji pipeline.

use capstudio_ai_offline::{
    AlignedWord, BLOCKED_NON_COMMERCIAL_MODELS, DtwAlignError, EmojiEmbeddingEntry,
    EmojiMatchTier, ExecutionProvider, HinglishEmojiMatcher, HinglishPipelineModel,
    MOBILE_RAM_CEILING_MB, ModelManifestEntry, OfflineAiError, QuantizationKind,
    SequentialSessionOrchestrator, SpdxModelLicenseFirewall, dtw_align_tokens,
    median_filter_attention, refine_srt_with_audio_onsets, register_hinglish_models, sha256_hex,
    validate_simultaneous_ram_budget, verify_blocked_non_commercial_models_rejected,
};

#[test]
fn m10_4_dtw_align_tokens_matches_ground_truth_within_50ms_and_is_strictly_monotonic() {
    let words: Vec<String> = ["Aaj", "video", "ekdum", "mast", "hai"]
        .into_iter()
        .map(String::from)
        .collect();
    let num_tokens = words.len();
    let num_frames = 100; // 20 ms hop -> 2,000 ms total audio
    let frame_hop_ms = 20.0_f64;

    // Ground-truth non-overlapping frame spans (each 20 frames = 400 ms).
    let gt_spans: [(usize, usize); 5] = [(0, 20), (20, 40), (40, 60), (60, 80), (80, 100)];

    // Build synthetic Whisper cross-attention matrix with Gaussian-like bands + impulsive spikes.
    let mut raw_attn = vec![0.02_f32; num_tokens * num_frames];
    for (t, &(f_start, f_end)) in gt_spans.iter().enumerate() {
        let center = (f_start + f_end) as f32 * 0.5;
        for f in f_start..f_end {
            let dist = (f as f32 + 0.5 - center).abs();
            raw_attn[t * num_frames + f] = (0.95 - 0.03 * dist).max(0.45);
        }
    }
    // Inject isolated single-frame outlier spikes outside the true band to verify median smoothing.
    raw_attn[75] = 0.99;
    raw_attn[2 * num_frames + 5] = 0.99;
    raw_attn[4 * num_frames + 15] = 0.99;

    let smoothed = median_filter_attention(&raw_attn, num_tokens, num_frames, 5);
    assert_eq!(smoothed.len(), raw_attn.len());
    // Isolated spikes must be suppressed by the 1D median filter.
    assert!(smoothed[75] < 0.1);
    assert!(smoothed[2 * num_frames + 5] < 0.1);
    assert!(smoothed[4 * num_frames + 15] < 0.1);

    let aligned = dtw_align_tokens(&smoothed, num_tokens, num_frames, frame_hop_ms, &words)
        .expect("dtw alignment should succeed");
    assert_eq!(aligned.len(), num_tokens);

    for (idx, (word, &(gt_start_f, gt_end_f))) in aligned.iter().zip(gt_spans.iter()).enumerate() {
        assert_eq!(word.word, words[idx]);
        assert!(word.start_ms <= word.end_ms);
        if idx > 0 {
            assert!(
                word.start_ms >= aligned[idx - 1].end_ms,
                "non-monotonic boundary between word {} and {}",
                idx - 1,
                idx
            );
        }
        let gt_start_ms = gt_start_f as f64 * frame_hop_ms;
        let gt_end_ms = gt_end_f as f64 * frame_hop_ms;
        let start_err = (word.start_ms - gt_start_ms).abs();
        let end_err = (word.end_ms - gt_end_ms).abs();
        assert!(
            start_err < 50.0,
            "word `{}` start error {start_err} ms >= 50 ms",
            word.word
        );
        assert!(
            end_err < 50.0,
            "word `{}` end error {end_err} ms >= 50 ms",
            word.word
        );
        assert!(word.confidence > 0.4);
    }

    // Error handling: dimension mismatch and non-finite weights fail closed.
    assert!(matches!(
        dtw_align_tokens(&[0.5; 4], 2, 3, 20.0, &["a".into(), "b".into()]),
        Err(DtwAlignError::DimensionMismatch {
            expected: 6,
            actual: 4
        })
    ));
    assert!(matches!(
        dtw_align_tokens(
            &[0.1, f32::NAN, 0.2, 0.3],
            2,
            2,
            20.0,
            &["a".into(), "b".into()]
        ),
        Err(DtwAlignError::NonFiniteWeight { row: 0, col: 1 })
    ));
}

#[test]
fn m10_4_refine_srt_with_audio_onsets_snaps_drifted_timestamps_within_50ms() {
    // 10 ms per RMS frame -> 200 frames = 2,000 ms.
    let hop_ms = 10.0_f64;
    let mut rms = vec![0.01_f32; 200];

    // True acoustic word energy bursts starting at 200 ms (frame 20), 760 ms (frame 76),
    // and 1,340 ms (frame 134).
    let true_onsets_ms = [200.0_f64, 760.0_f64, 1340.0_f64];
    for &onset_ms in &true_onsets_ms {
        let start_f = (onset_ms / hop_ms) as usize;
        for f in start_f..(start_f + 30).min(rms.len()) {
            rms[f] = 0.78;
        }
    }

    // Coarse imported .srt word timestamps drifted by -70 ms, +80 ms, and -60 ms.
    let drifted = vec![
        AlignedWord {
            word: "Namaste".into(),
            start_ms: 130.0,
            end_ms: 450.0,
            confidence: 0.7,
        },
        AlignedWord {
            word: "dosto".into(),
            start_ms: 840.0,
            end_ms: 1120.0,
            confidence: 0.7,
        },
        AlignedWord {
            word: "shuru".into(),
            start_ms: 1280.0,
            end_ms: 1620.0,
            confidence: 0.7,
        },
    ];

    let refined = refine_srt_with_audio_onsets(&drifted, &rms, hop_ms, 120.0);
    assert_eq!(refined.len(), 3);

    for (idx, (word, &expected_ms)) in refined.iter().zip(true_onsets_ms.iter()).enumerate() {
        let err = (word.start_ms - expected_ms).abs();
        assert!(
            err < 50.0,
            "refined word `{}` start {} ms vs true onset {} ms (err {} ms)",
            word.word,
            word.start_ms,
            expected_ms,
            err
        );
        assert!(word.start_ms <= word.end_ms);
        if idx > 0 {
            assert!(word.start_ms >= refined[idx - 1].end_ms);
        }
    }
}

#[test]
fn m10_5_sequential_ram_invariant_evicts_stt_before_minilm_and_blocks_simultaneous_load() {
    let stt_weights = b"synthetic-whisper-hinglish-tiny-onnx-int8-weights";
    let emoji_weights = b"synthetic-paraphrase-multilingual-minilm-l12-v2-int8-weights";

    let mut orchestrator = SequentialSessionOrchestrator::new_mobile();
    assert_eq!(orchestrator.ram_ceiling_mb(), MOBILE_RAM_CEILING_MB);
    assert_eq!(MOBILE_RAM_CEILING_MB, 128);

    register_hinglish_models(
        &mut orchestrator,
        sha256_hex(stt_weights),
        sha256_hex(emoji_weights),
    )
    .expect("register M10.5 commercial-safe models");

    // 1. Load 102 MiB Hinglish STT first.
    let s1 = orchestrator
        .load_session(
            HinglishPipelineModel::WhisperHinglishTinyOnnx.model_id(),
            stt_weights,
            &[ExecutionProvider::Nnapi, ExecutionProvider::Cpu],
        )
        .expect("load whisper-hinglish-tiny-onnx");
    assert_eq!(s1.reserved_ram_mb, 102);
    assert_eq!(s1.evicted_model_id, None);
    assert_eq!(orchestrator.active_session_count(), 1);
    assert!(orchestrator.active_ram_mb() < MOBILE_RAM_CEILING_MB);

    // 2. Load 118 MiB MiniLM-L12-v2 next -> must evict Hinglish STT first so RAM stays < 128 MiB.
    let s2 = orchestrator
        .load_session(
            HinglishPipelineModel::ParaphraseMultilingualMiniLmL12V2Int8.model_id(),
            emoji_weights,
            &[ExecutionProvider::CoreMl, ExecutionProvider::Cpu],
        )
        .expect("load paraphrase-multilingual-MiniLM-L12-v2-int8");
    assert_eq!(s2.reserved_ram_mb, 118);
    assert_eq!(
        s2.evicted_model_id.as_deref(),
        Some("whisper-hinglish-tiny-onnx")
    );
    assert_eq!(orchestrator.active_session_count(), 1);
    assert_eq!(orchestrator.active_ram_mb(), 118);
    assert!(orchestrator.active_ram_mb() < MOBILE_RAM_CEILING_MB);
    assert_eq!(
        orchestrator.eviction_history(),
        &["whisper-hinglish-tiny-onnx".to_string()]
    );

    // 3. Loading both simultaneously (102 + 118 = 220 MiB > 128 MiB) MUST fail closed!
    let simultaneous_err = validate_simultaneous_ram_budget(
        &[
            HinglishPipelineModel::WhisperHinglishTinyOnnx,
            HinglishPipelineModel::ParaphraseMultilingualMiniLmL12V2Int8,
        ],
        MOBILE_RAM_CEILING_MB,
    );
    assert!(matches!(
        simultaneous_err,
        Err(OfflineAiError::MemoryBudgetExceeded {
            required_mb: 220,
            limit_mb: 128,
            ..
        })
    ));
}

#[test]
fn m10_5_spdx_firewall_allows_mit_apache_and_blocks_cc_by_nc_sensevoice_and_gpl() {
    // Allowed commercial-safe models pass.
    assert!(SpdxModelLicenseFirewall::validate("whisper-hinglish-tiny-onnx", "MIT").is_ok());
    assert!(
        SpdxModelLicenseFirewall::validate(
            "paraphrase-multilingual-MiniLM-L12-v2-int8",
            "Apache-2.0"
        )
        .is_ok()
    );

    // Explicitly audited blocked models fail closed.
    verify_blocked_non_commercial_models_rejected()
        .expect("all audited non-commercial models must be blocked");
    assert_eq!(BLOCKED_NON_COMMERCIAL_MODELS.len(), 2);

    let mut orchestrator = SequentialSessionOrchestrator::new_mobile();
    let digest = sha256_hex(b"dummy");

    for (model_id, license) in [
        ("meta-mms-300m", "CC-BY-NC-4.0"),
        ("sensevoice-small", "FunASR MODEL_LICENSE"),
        ("forbidden-gpl-aligner", "GPL-3.0"),
    ] {
        let err = orchestrator.register_manifest(ModelManifestEntry {
            model_id: model_id.to_string(),
            display_name: model_id.to_string(),
            quantization: QuantizationKind::Int8,
            license_spdx: license.to_string(),
            footprint_mb: 64,
            artifact_size_kb: 65_536,
            desktop_only: false,
            sha256_hex: digest.clone(),
            preferred_providers: vec![ExecutionProvider::Cpu],
        });
        assert!(
            matches!(err, Err(OfflineAiError::DisallowedLicense { .. })),
            "expected DisallowedLicense for {model_id} ({license})"
        );
    }
}

#[test]
fn m10_5_hinglish_idiom_custom_uhd_pack_tier2_semantic_and_tier3_opt_in_fallback() {
    let mut matcher = HinglishEmojiMatcher::new(4, false).expect("create HinglishEmojiMatcher");

    // Tier 1: Built-in curated Indian Hinglish creator idioms.
    let cases = [
        ("Yeh setup ekdum mast lag raha hai!", "fire"),
        ("Poora paisa vasool editing tool hai", "money_bag"),
        ("Aaj bada dhamaka hone wala hai", "boom"),
        ("Channel ko subscribe karo abhi!", "bell"),
        ("Bhai kya quality hai", "folded_hands"),
        ("Chaliye shuru karte hain aaj ka vlog", "clapper"),
    ];
    for (caption, expected_shortcode) in cases {
        let res = matcher
            .match_caption(caption, None, 0.7, 3)
            .expect("match idiom");
        assert_eq!(res.tier, EmojiMatchTier::Tier1IdiomCldr);
        assert_eq!(res.hits[0].shortcode, expected_shortcode);
        assert!(res.cloud_fallback.is_none());
    }

    // Tier 1: Custom UHD emoji pack alias support (overrides & extends).
    matcher
        .register_custom_uhd_alias(
            "chai pe charcha",
            "uhd_masala_chai",
            "capstudio_desi_uhd_v1",
            Some("☕"),
        )
        .expect("register custom UHD alias");
    let custom_res = matcher
        .match_caption("Shaam ko chai pe charcha karte hain!", None, 0.7, 2)
        .expect("match custom UHD alias");
    assert_eq!(custom_res.tier, EmojiMatchTier::Tier1IdiomCldr);
    assert_eq!(custom_res.hits[0].shortcode, "uhd_masala_chai");
    assert_eq!(custom_res.hits[0].pack_id, "capstudio_desi_uhd_v1");

    // Tier 2: Cosine-similarity semantic vector fallback when Tier 1 does not match.
    matcher
        .register_semantic_embedding(EmojiEmbeddingEntry {
            shortcode: "celebration_uhd".to_string(),
            pack_id: "capstudio_uhd_pack_01".to_string(),
            vector: vec![0.95, 0.10, 0.05, 0.0],
        })
        .expect("register semantic vector");
    let tier2_res = matcher
        .match_caption(
            "Aaj humne 100k milestone complete kar liya",
            Some(&[0.92, 0.12, 0.02, 0.0]),
            0.8,
            2,
        )
        .expect("tier 2 fallback");
    assert_eq!(tier2_res.tier, EmojiMatchTier::Tier2SemanticVector);
    assert_eq!(tier2_res.hits[0].shortcode, "celebration_uhd");
    assert_eq!(tier2_res.hits[0].pack_id, "capstudio_uhd_pack_01");

    // Tier 3: Disabled by default -> NoMatch; enabled explicitly -> opt-in cloud descriptor.
    let miss_offline = matcher
        .match_caption("Completely unseen abstract phrase", Some(&[0.0, 0.0, 0.0, 1.0]), 0.85, 2)
        .expect("offline miss");
    assert_eq!(miss_offline.tier, EmojiMatchTier::NoMatch);
    assert!(miss_offline.cloud_fallback.is_none());

    matcher.set_cloud_fallback_opt_in(true);
    let tier3_res = matcher
        .match_caption("Completely unseen abstract phrase", Some(&[0.0, 0.0, 0.0, 1.0]), 0.85, 2)
        .expect("tier 3 opt-in");
    assert_eq!(tier3_res.tier, EmojiMatchTier::Tier3CloudFallbackOptIn);
    let desc = tier3_res.cloud_fallback.expect("cloud descriptor present");
    assert!(desc.requires_explicit_user_consent);
    assert_eq!(desc.query_text, "completely unseen abstract phrase");
}
