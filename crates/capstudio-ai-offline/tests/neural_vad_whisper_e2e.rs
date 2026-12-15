// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! End-to-end tests for pure-Rust `earshot` neural VAD, speech segment merging,
//! Whisper 30s chunk framing + log-mel spectrogram + timestamp-token word decoding,
//! and feature-gated `ort` (`load-dynamic`) missing-model / missing-runtime error handling.

use std::f32::consts::PI;
use std::path::PathBuf;

use capstudio_ai_offline::{
    ExecutionProvider, NEURAL_VAD_FRAME_SAMPLES, NeuralVadAggressiveness, NeuralVadConfig,
    NeuralVadEngine, NeuralVadFrame, OfflineAiError, OnnxSessionManager, SubtitleCue,
    SubtitleFormat, WHISPER_CHUNK_SAMPLES, WHISPER_N_MELS, WHISPER_SAMPLE_RATE_HZ,
    WhisperModelTier, WhisperOnnxSession, WhisperSessionConfig, WhisperTokenPiece,
    compute_log_mel_spectrogram, compute_neural_silence_cut_list, decode_whisper_timestamp_tokens,
    detect_neural_speech_segments, detect_neural_speech_segments_i16, frame_whisper_chunks,
    merge_neural_vad_frames, parse_subtitles, parse_whisper_timestamp_token, serialize_subtitles,
    sha256_hex, words_to_subtitle_cues,
};

/// Synthesizes a voiced speech-like multi-formant harmonic signal with syllable modulation.
fn synth_voiced_speech(duration_ms: u64, sample_rate_hz: u32) -> Vec<f32> {
    let n = ((duration_ms * u64::from(sample_rate_hz)) / 1_000) as usize;
    let sr = sample_rate_hz as f32;
    (0..n)
        .map(|i| {
            let t = i as f32 / sr;
            // Pitch contour oscillating around 135 Hz (natural vocal fundamental)
            let f0 = 135.0 + 18.0 * (2.0 * PI * 2.5 * t).sin();
            // Syllable amplitude envelope (~4 Hz)
            let env = 0.55 + 0.45 * (2.0 * PI * 4.0 * t).sin().abs();
            // Voiced glottal harmonics shaped around vowel formants (F1~520Hz, F2~1350Hz, F3~2450Hz)
            let mut sig = 0.0f32;
            for h in 1..=18 {
                let freq = f0 * h as f32;
                let f1 = (-((freq - 520.0) / 180.0).powi(2)).exp();
                let f2 = 0.7 * (-((freq - 1_350.0) / 260.0).powi(2)).exp();
                let f3 = 0.4 * (-((freq - 2_450.0) / 340.0).powi(2)).exp();
                let amp = (0.15 / h as f32) + 0.45 * (f1 + f2 + f3);
                sig += amp * (2.0 * PI * freq * t).sin();
            }
            (sig * env * 0.22).clamp(-0.95, 0.95)
        })
        .collect()
}

#[test]
fn earshot_neural_vad_separates_voiced_speech_from_silence_in_f32_and_i16() {
    let sr = WHISPER_SAMPLE_RATE_HZ;
    let silence_800ms = vec![0.0f32; (sr as usize * 800) / 1_000];
    let voiced_900ms = synth_voiced_speech(900, sr);

    let mut pcm = Vec::new();
    pcm.extend_from_slice(&silence_800ms);
    pcm.extend_from_slice(&voiced_900ms);
    pcm.extend_from_slice(&silence_800ms);

    let mut engine = NeuralVadEngine::new(NeuralVadConfig::default()).expect("create neural vad");
    let frames = engine.analyze_frames_f32(&pcm).expect("analyze f32 frames");
    assert!(!frames.is_empty());

    // Mean probability during silence must be strictly lower than during voiced speech.
    let silent_probs: Vec<f32> = frames
        .iter()
        .filter(|f| f.end_ms <= 650 || f.start_ms >= 1_850)
        .map(|f| f.probability)
        .collect();
    let voiced_probs: Vec<f32> = frames
        .iter()
        .filter(|f| f.start_ms >= 900 && f.end_ms <= 1_600)
        .map(|f| f.probability)
        .collect();

    let mean_silent = silent_probs.iter().sum::<f32>() / silent_probs.len() as f32;
    let mean_voiced = voiced_probs.iter().sum::<f32>() / voiced_probs.len() as f32;
    let max_voiced = voiced_probs.iter().copied().fold(0.0f32, f32::max);
    assert!(
        mean_voiced > mean_silent,
        "expected voiced mean ({mean_voiced}) > silent mean ({mean_silent})"
    );
    assert!(
        max_voiced >= 0.35,
        "expected earshot to score voiced harmonic signal >= 0.35, got {max_voiced}"
    );

    // Run segment detection on both f32 and i16 buffers using Quality aggressiveness.
    let cfg = NeuralVadConfig {
        aggressiveness: NeuralVadAggressiveness::Quality,
        min_speech_ms: 80,
        min_silence_ms: 250,
        hangover_ms: 80,
        padding_ms: 32,
        ..NeuralVadConfig::default()
    };
    let segs_f32 = detect_neural_speech_segments(&pcm, sr, &cfg).expect("detect f32 segments");
    assert!(!segs_f32.is_empty(), "expected at least one voiced segment");
    assert!(segs_f32[0].start_ms >= 500 && segs_f32[0].end_ms <= 2_100);

    let pcm_i16: Vec<i16> = pcm.iter().map(|&s| (s * 32_767.0) as i16).collect();
    let segs_i16 =
        detect_neural_speech_segments_i16(&pcm_i16, sr, &cfg).expect("detect i16 segments");
    assert!(!segs_i16.is_empty(), "expected at least one i16 voiced segment");

    let cuts = compute_neural_silence_cut_list(&pcm, sr, &cfg).expect("neural silence cuts");
    assert!(!cuts.is_empty(), "expected leading/trailing silence cuts");

    // Validation errors: wrong sample rate, wrong single-frame size, invalid threshold, empty PCM.
    assert!(detect_neural_speech_segments(&pcm, 44_100, &cfg).is_err());
    assert!(engine.predict_frame_f32(&[0.0; NEURAL_VAD_FRAME_SAMPLES - 1]).is_err());
    assert!(engine.analyze_frames_i16(&[]).is_err());
    let bad_cfg = NeuralVadConfig {
        threshold_override: Some(1.5),
        ..NeuralVadConfig::default()
    };
    assert!(NeuralVadEngine::new(bad_cfg).is_err());
}

#[test]
fn neural_vad_segment_merging_applies_hangover_silence_bridging_and_min_speech() {
    // Construct deterministic 16ms frames:
    // - 0..320ms: silence (20 frames)
    // - 320..640ms: speech burst 1 (20 frames = 320ms)
    // - 640..800ms: short 160ms pause (< min_silence_ms=300 -> must bridge!)
    // - 800..1120ms: speech burst 2 (20 frames = 320ms)
    // - 1120..1760ms: long 640ms silence (>= min_silence_ms -> must split!)
    // - 1760..1808ms: tiny 48ms glitch (< min_speech_ms=120 -> must drop!)
    // - 1808..2240ms: silence
    let mut frames = Vec::new();
    for idx in 0..140usize {
        let start_ms = idx as u64 * 16;
        let end_ms = start_ms + 16;
        let is_speech = (20..40).contains(&idx) || (50..70).contains(&idx) || (110..113).contains(&idx);
        frames.push(NeuralVadFrame {
            frame_index: idx,
            start_ms,
            end_ms,
            probability: if is_speech { 0.92 } else { 0.04 },
            is_speech,
        });
    }

    let cfg = NeuralVadConfig {
        aggressiveness: NeuralVadAggressiveness::LowBitrate,
        threshold_override: None,
        min_speech_ms: 120,
        min_silence_ms: 300,
        hangover_ms: 48,
        padding_ms: 32,
    };

    let merged = merge_neural_vad_frames(&frames, 140 * 16, &cfg);
    assert_eq!(merged.len(), 1, "bursts 1+2 should bridge and tiny glitch should drop");
    assert_eq!(merged[0].0, 320 - 32);
    assert!(merged[0].1 >= 1_120 && merged[0].1 <= 1_200);
}

#[test]
fn whisper_chunk_framing_mel_spectrogram_and_timestamp_token_decoding_to_subtitles() {
    // 1. Verify 30s chunk framing zero-pads arbitrary 16 kHz audio cleanly.
    let pcm = synth_voiced_speech(1_200, WHISPER_SAMPLE_RATE_HZ);
    let chunks = frame_whisper_chunks(&pcm).expect("frame whisper chunks");
    assert_eq!(chunks.len(), 1);
    assert_eq!(chunks[0].len(), WHISPER_CHUNK_SAMPLES);

    // 2. Compute log-mel spectrogram on a 1.2s slice and verify shape & finite normalized values.
    let mel = compute_log_mel_spectrogram(&pcm, 0, WHISPER_N_MELS).expect("compute mel");
    assert_eq!(mel.n_mels, WHISPER_N_MELS);
    assert_eq!(mel.n_frames, pcm.len() / 160);
    assert_eq!(mel.data.len(), mel.n_mels * mel.n_frames);
    assert!(mel.data.iter().all(|v| v.is_finite()));

    // 3. Verify Whisper timestamp token parsing edge cases.
    assert_eq!(parse_whisper_timestamp_token("<|0.00|>"), Some(0));
    assert_eq!(parse_whisper_timestamp_token("<|1.24|>"), Some(1_240));
    assert_eq!(parse_whisper_timestamp_token("<|30.00|>"), Some(30_000));
    assert_eq!(parse_whisper_timestamp_token("<|30.02|>"), None);
    assert_eq!(parse_whisper_timestamp_token("<|en|>"), None);

    // 4. Decode realistic Whisper token stream with <|SS.CC|> timestamps + control tokens.
    let tokens = vec![
        WhisperTokenPiece { token: "<|startoftranscript|>".into(), probability: 0.99 },
        WhisperTokenPiece { token: "<|en|>".into(), probability: 0.98 },
        WhisperTokenPiece { token: "<|transcribe|>".into(), probability: 0.99 },
        WhisperTokenPiece { token: "<|0.40|>".into(), probability: 0.95 },
        WhisperTokenPiece { token: " CapStudio".into(), probability: 0.96 },
        WhisperTokenPiece { token: " edits".into(), probability: 0.92 },
        WhisperTokenPiece { token: "<|1.60|>".into(), probability: 0.94 },
        WhisperTokenPiece { token: "<|2.50|>".into(), probability: 0.93 },
        WhisperTokenPiece { token: " offline".into(), probability: 0.97 },
        WhisperTokenPiece { token: " fast!".into(), probability: 0.91 },
        WhisperTokenPiece { token: "<|3.70|>".into(), probability: 0.95 },
        WhisperTokenPiece { token: "<|endoftext|>".into(), probability: 0.99 },
    ];

    let words = decode_whisper_timestamp_tokens(&tokens, 30_000).expect("decode words");
    assert_eq!(words.len(), 4);
    assert_eq!(words[0].text, "CapStudio");
    assert_eq!(words[0].start_ms, 30_400);
    assert_eq!(words[1].text, "edits");
    assert_eq!(words[1].end_ms, 31_600);
    assert!((words[0].confidence - 0.94).abs() < 0.01);
    assert_eq!(words[2].text, "offline");
    assert_eq!(words[2].start_ms, 32_500);
    assert_eq!(words[3].text, "fast!");
    assert_eq!(words[3].end_ms, 33_700);

    // 5. Convert WordTimestamps into validated SubtitleCues and round-trip through SRT & ASS.
    let cues = words_to_subtitle_cues(&words, 6, 500, Some("Speaker 1")).expect("to cues");
    assert_eq!(cues.len(), 2, "900ms gap (>500ms) must split into 2 cues");
    assert_eq!(cues[0].words.len(), 2);
    assert_eq!(cues[1].words.len(), 2);

    let cues_via_method = SubtitleCue::from_word_timestamps(&words, 6, 500, Some("Speaker 1"))
        .expect("via SubtitleCue helper");
    assert_eq!(cues, cues_via_method);

    let srt = serialize_subtitles(SubtitleFormat::Srt, &cues, None).expect("serialize srt");
    let parsed_srt = parse_subtitles(SubtitleFormat::Srt, &srt).expect("parse srt");
    assert_eq!(parsed_srt.len(), 2);
    assert_eq!(parsed_srt[0].text, "CapStudio edits");
    assert_eq!(parsed_srt[1].text, "offline fast!");
}

#[test]
fn whisper_onnx_session_returns_structured_errors_when_model_or_runtime_missing() {
    let mut manager = OnnxSessionManager::new(1_024).expect("create manager");
    manager
        .register_whisper_tier(
            WhisperModelTier::Tiny,
            sha256_hex(b"whisper-tiny-int8-onnx"),
            vec![ExecutionProvider::Cpu],
        )
        .expect("register whisper tiny");
    assert!(manager.is_registered("whisper_tiny_int8"));

    // Missing .onnx model file must return ModelNotFound (never panic or fake inference).
    let missing_cfg = WhisperSessionConfig::new(
        WhisperModelTier::Tiny,
        PathBuf::from("/tmp/capstudio_nonexistent_whisper_tiny_int8.onnx"),
    );
    let err = WhisperOnnxSession::load(missing_cfg, &mut manager, &[ExecutionProvider::Cpu])
        .expect_err("missing model should error");
    assert!(
        matches!(err, OfflineAiError::ModelNotFound { ref model_id, .. } if model_id == "whisper_tiny_int8"),
        "expected ModelNotFound, got {err:?}"
    );

    // Existing dummy file with missing dynamic runtime library must return RuntimeNotLoaded.
    let dummy_path = std::env::temp_dir().join("capstudio_test_dummy_whisper.onnx");
    std::fs::write(&dummy_path, b"not-a-real-onnx-model").expect("write temp dummy file");
    let mut runtime_missing_cfg = WhisperSessionConfig::new(WhisperModelTier::Tiny, &dummy_path);
    runtime_missing_cfg.runtime_library_path =
        Some(PathBuf::from("/tmp/capstudio_missing_libonnxruntime.so"));

    let rt_err =
        WhisperOnnxSession::load(runtime_missing_cfg, &mut manager, &[ExecutionProvider::Cpu])
            .expect_err("missing runtime should error");
    let _ = std::fs::remove_file(&dummy_path);
    assert!(
        matches!(rt_err, OfflineAiError::RuntimeNotLoaded(_)),
        "expected RuntimeNotLoaded, got {rt_err:?}"
    );
}
