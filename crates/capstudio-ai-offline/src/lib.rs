// SPDX-License-Identifier: Apache-2.0

//! CapStudio offline AI crate:
//! - RAM-bounded quantized ONNX session manager contracts (VAD/ASR/TTS/Matting/Aesthetic)
//! - `strsim` sliding-window voice-synced teleprompter tracker
//! - `ADR-005` Tier-2 offline semantic emoji cosine matcher
//! - Full `.srt`, `.vtt`, and `.ass` subtitle parser & exporter
//! - 16 kHz mono WAV RIFF parser, RMS/ZCR VAD, speaker diarization, and Whisper tier planner

#![deny(clippy::all)]
#![deny(missing_docs)]

pub mod asr_router;
pub mod commercial_vision_registry;
pub mod one_euro_reframe;
pub mod denoise_matting;
pub mod dtw_align;
pub mod error;
pub mod hinglish_emoji;
pub mod neural_vad;
pub mod onnx_manager;
pub mod semantic_emoji;
pub mod stt_diarization;
pub mod subtitles;
pub mod teleprompter;
pub mod tts_g2p_lipsync;
pub mod vad_diarization;
pub mod vision_onnx;
mod whisper_mel;
pub mod whisper_onnx;

pub use asr_router::{
    ASR_ALLOWED_SPDX_LICENSES, AsrEngineKind, AsrEngineRouter, AsrModelDescriptor,
    AsrRouteDecision, BANNED_ASR_MODEL_PATTERNS, CodeSwitchedToken, MOBILE_ASR_RAM_CAP_MIB,
    RawAsrToken, ScriptOutputMode, TokenScriptTag, normalize_code_switched_tokens,
    validate_asr_license_and_model_id,
};
pub use denoise_matting::{
    BANNED_DENOISE_MATTING_MODELS, DENOISE_MOBILE_ONNX_CAP_MIB, DenoiseMattingDescriptor,
    DenoiseMattingRegistry, DenoiseOnnxModel, EnhanceMattingTask, MATTING_MOBILE_ONNX_CAP_MIB,
    PortraitMattingModel, smooth_matte_ema, validate_denoise_matting_model_id,
};
pub use dtw_align::{
    AlignedWord, DtwAlignError, dtw_align_tokens, median_filter_attention,
    refine_srt_with_audio_onsets,
};
pub use error::{OfflineAiError, OfflineAiResult};
pub use hinglish_emoji::{
    BLOCKED_NON_COMMERCIAL_MODELS, BlockedModelAuditEntry, CloudFallbackDescriptor,
    DEFAULT_EMOJI_PACK_ID, EmojiMatchTier, HINGLISH_MOBILE_RAM_CEILING_MB, HinglishEmojiHit,
    HinglishEmojiMatcher, HinglishEmojiResolution, HinglishPipelineModel, register_hinglish_models,
    validate_simultaneous_ram_budget, verify_blocked_non_commercial_models_rejected,
};
pub use neural_vad::{
    NEURAL_VAD_FRAME_MS, NEURAL_VAD_FRAME_SAMPLES, NEURAL_VAD_SAMPLE_RATE_HZ,
    NeuralVadAggressiveness, NeuralVadConfig, NeuralVadEngine, NeuralVadFrame,
    detect_neural_speech_segments, detect_neural_speech_segments_i16, merge_neural_vad_frames,
};
pub use onnx_manager::{
    ActiveOnnxSession, ExecutionProvider, OfflineTaskKind, OnnxModelDescriptor, OnnxSessionManager,
    QuantizationKind, sha256_hex,
};
pub use semantic_emoji::{EmojiEmbeddingEntry, SemanticEmojiMatch, SemanticEmojiMatcher};
pub use subtitles::{
    AssExportOptions, AssStyle, SubtitleCue, SubtitleFormat, WordHighlight, parse_ass, parse_srt,
    parse_subtitles, parse_vtt, serialize_ass, serialize_srt, serialize_subtitles, serialize_vtt,
};
pub use teleprompter::{TeleprompterConfig, TeleprompterUpdate, VoiceTeleprompterTracker};
pub use tts_g2p_lipsync::{
    BANNED_TTS_G2P_BACKENDS, G2pLanguage, PermissiveG2pEngine, PhonemeToken,
    TTS_SEQUENTIAL_RAM_CAP_MB, TTS_SEQUENTIAL_RAM_CAP_MIB, TtsOnnxModel, TtsOnnxRegistry,
    VISEME_FPS, VisemeFrame, VisemeId, generate_viseme_track_60fps, ipa_to_viseme,
    text_to_viseme_track_60fps, validate_g2p_backend_id,
};
pub use vad_diarization::{
    DiarizationConfig, DiarizedSegment, TimeSegment, VadConfig, WHISPER_SAMPLE_RATE_HZ,
    WavPcm16kMono, WhisperModelSpec, WhisperModelTier, WhisperThreadPlan,
    compute_neural_silence_cut_list, compute_silence_cut_list, detect_speech_segments,
    diarize_segments, encode_wav_16khz_mono,
    parse_wav_16khz_mono,
};
pub use whisper_onnx::{
    WHISPER_CHUNK_SAMPLES, WHISPER_CHUNK_SECONDS, WHISPER_FRAMES_PER_CHUNK, WHISPER_HOP_LENGTH,
    WHISPER_MAX_TIMESTAMP_MS, WHISPER_N_FFT, WHISPER_N_MELS, WhisperMelChunk, WhisperOnnxSession,
    WhisperSessionConfig, WhisperTokenPiece, WordTimestamp, compute_log_mel_spectrogram,
    decode_whisper_timestamp_tokens, frame_whisper_chunks, is_onnx_runtime_compiled,
    parse_whisper_timestamp_token, words_to_subtitle_cues,
};
pub use stt_diarization::{
    ALLOWED_SPDX_LICENSES, ActiveSequentialSession, AhcDiarizationConfig, AhcLabeledSegment,
    DeviceTier, MOBILE_RAM_CEILING_MB, Milestone7SttModel, ModelManifestEntry,
    SequentialSessionOrchestrator, SpeakerEmbeddingSegment, SpdxModelLicenseFirewall,
    WESPEAKER_EMBEDDING_DIM, cluster_speaker_embeddings_ahc,
};
pub use commercial_vision_registry::{BANNED_COMMERCIAL_VISION_PATTERNS, CommercialVisionModelDescriptor, CommercialVisionOnnxRegistry, CommercialVisionTask, validate_commercial_vision_model_id};
pub use one_euro_reframe::{OneEuroFilter, OneEuroReframeReport, plan_one_euro_reframe_916};
pub use vision_onnx::{
    AutoReframeConfig, AutoReframeTracker, CropRect, Milestone7VisionModel, SubjectBoundingBox,
    feather_portrait_alpha_matte, register_vision_models,
};

#[cfg(test)]
mod tests {
    use std::f32::consts::PI;

    use super::*;

    fn synth_sine(freq_hz: f32, amp: f32, duration_ms: u64, sample_rate_hz: u32) -> Vec<f32> {
        let n = ((duration_ms * u64::from(sample_rate_hz)) / 1_000) as usize;
        (0..n)
            .map(|i| amp * (2.0 * PI * freq_hz * i as f32 / sample_rate_hz as f32).sin())
            .collect()
    }

    #[test]
    fn onnx_session_manager_enforces_ram_lru_eviction_sha256_and_zero_gpl() {
        let mut manager = OnnxSessionManager::new(256).expect("create manager");

        let vad_bytes = b"synthetic-silero-vad-onnx-weights";
        let tts_bytes = b"synthetic-phonon-31m-apache-onnx-weights";

        manager
            .register_model(OnnxModelDescriptor {
                model_id: "silero_vad_int8".to_string(),
                task: OfflineTaskKind::Vad,
                quantization: QuantizationKind::Int8,
                license_spdx: "MIT".to_string(),
                estimated_ram_mb: 120,
                sha256_hex: sha256_hex(vad_bytes),
                preferred_providers: vec![ExecutionProvider::CoreMl, ExecutionProvider::Cpu],
            })
            .expect("register vad");

        manager
            .register_model(OnnxModelDescriptor {
                model_id: "phonon_tts_31m_int8".to_string(),
                task: OfflineTaskKind::Tts,
                quantization: QuantizationKind::Int8,
                license_spdx: "Apache-2.0".to_string(),
                estimated_ram_mb: 180,
                sha256_hex: sha256_hex(tts_bytes),
                preferred_providers: vec![ExecutionProvider::DirectMl, ExecutionProvider::Cpu],
            })
            .expect("register tts");

        manager
            .verify_model_weights("silero_vad_int8", vad_bytes)
            .expect("valid sha256");
        assert!(matches!(
            manager.verify_model_weights("silero_vad_int8", b"tampered"),
            Err(OfflineAiError::IntegrityMismatch { .. })
        ));

        let vad_session = manager
            .acquire_session("silero_vad_int8", &[ExecutionProvider::Cpu])
            .expect("acquire vad");
        assert_eq!(vad_session.provider, ExecutionProvider::Cpu);
        assert_eq!(manager.active_ram_mb(), 120);

        let tts_session = manager
            .acquire_session("phonon_tts_31m_int8", &[ExecutionProvider::DirectMl])
            .expect("acquire tts");
        assert_eq!(tts_session.provider, ExecutionProvider::DirectMl);
        assert_eq!(manager.active_ram_mb(), 180);
        assert_eq!(manager.active_session_count(), 1);

        let gpl_err = manager.register_model(OnnxModelDescriptor {
            model_id: "forbidden_gpl_model".to_string(),
            task: OfflineTaskKind::Matting,
            quantization: QuantizationKind::Fp16,
            license_spdx: "GPL-3.0".to_string(),
            estimated_ram_mb: 64,
            sha256_hex: sha256_hex(b"x"),
            preferred_providers: vec![ExecutionProvider::Cpu],
        });
        assert!(matches!(gpl_err, Err(OfflineAiError::DisallowedLicense { .. })));
    }

    #[test]
    fn strsim_voice_teleprompter_tracks_noisy_asr_and_ignores_unrelated_speech() {
        let script =
            "Welcome back to CapStudio! Today we build a blazing fast offline video editor in Rust.";
        let mut tracker =
            VoiceTeleprompterTracker::new(script, TeleprompterConfig::default())
                .expect("create tracker");

        let u1 = tracker.advance_with_asr("welcome bak to capstudio");
        assert!(u1.matched);
        assert_eq!(u1.cursor_word_index, 3);

        let u2 = tracker.advance_with_asr("today we bild a blazing fast");
        assert!(u2.matched);
        assert!(u2.cursor_word_index >= 8);
        assert!(u2.progress_ratio > 0.5);

        let prev_cursor = tracker.cursor();
        let u3 = tracker.advance_with_asr("xyzzy banana submarine");
        assert!(!u3.matched);
        assert_eq!(tracker.cursor(), prev_cursor);
    }

    #[test]
    fn semantic_emoji_matcher_ranks_closest_vector_and_rejects_dim_mismatch() {
        let mut matcher = SemanticEmojiMatcher::new(3).expect("create matcher");
        matcher
            .register(EmojiEmbeddingEntry {
                shortcode: "rocket".to_string(),
                pack_id: "google_noto_animated".to_string(),
                vector: vec![0.9, 0.1, 0.0],
            })
            .expect("register rocket");
        matcher
            .register(EmojiEmbeddingEntry {
                shortcode: "sleepy".to_string(),
                pack_id: "google_noto_animated".to_string(),
                vector: vec![0.0, 0.1, 0.95],
            })
            .expect("register sleepy");

        let hits = matcher.query(&[0.95, 0.05, 0.0], 0.7, 2).expect("query");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].shortcode, "rocket");

        assert!(matches!(
            matcher.query(&[1.0, 0.0], 0.5, 1),
            Err(OfflineAiError::InvalidArgument(_))
        ));
    }

    #[test]
    fn subtitle_srt_vtt_ass_roundtrips_preserve_multiline_and_hindi_devanagari() {
        let cues = vec![
            SubtitleCue {
                index: 1,
                start_ms: 1_250,
                end_ms: 3_500,
                text: "नमस्ते दुनिया!\nCapStudio में आपका स्वागत है।".to_string(),
                speaker: Some("Speaker 1".to_string()),
                words: vec![
                    WordHighlight {
                        text: "नमस्ते".to_string(),
                        start_ms: 1_250,
                        end_ms: 2_250,
                    },
                    WordHighlight {
                        text: "दुनिया!".to_string(),
                        start_ms: 2_250,
                        end_ms: 3_500,
                    },
                ],
            },
            SubtitleCue {
                index: 2,
                start_ms: 4_000,
                end_ms: 6_750,
                text: "Fast, offline, zero-cloud captions.".to_string(),
                speaker: Some("Speaker 2".to_string()),
                words: Vec::new(),
            },
        ];

        // SRT round-trip preserves exact ms and multi-line Devanagari.
        let srt = serialize_subtitles(SubtitleFormat::Srt, &cues, None).expect("serialize srt");
        let parsed_srt = parse_subtitles(SubtitleFormat::Srt, &srt).expect("parse srt");
        assert_eq!(parsed_srt.len(), 2);
        assert_eq!(parsed_srt[0].start_ms, 1_250);
        assert_eq!(parsed_srt[0].end_ms, 3_500);
        assert_eq!(parsed_srt[0].text, cues[0].text);

        // VTT round-trip preserves exact ms, speaker voice tags, and Devanagari.
        let vtt = serialize_subtitles(SubtitleFormat::Vtt, &cues, None).expect("serialize vtt");
        assert!(vtt.starts_with("WEBVTT"));
        let parsed_vtt = parse_subtitles(SubtitleFormat::Vtt, &vtt).expect("parse vtt");
        assert_eq!(parsed_vtt.len(), 2);
        assert_eq!(parsed_vtt[0].speaker.as_deref(), Some("Speaker 1"));
        assert_eq!(parsed_vtt[0].text, cues[0].text);
        assert_eq!(parsed_vtt[1].start_ms, 4_000);
        assert_eq!(parsed_vtt[1].end_ms, 6_750);

        // ASS round-trip preserves sections, speaker actor, commas in text, and active-word highlights.
        let ass = serialize_subtitles(
            SubtitleFormat::Ass,
            &cues,
            Some(&AssExportOptions::default()),
        )
        .expect("serialize ass");
        assert!(ass.contains("[Script Info]"));
        assert!(ass.contains("[V4+ Styles]"));
        assert!(ass.contains("[Events]"));
        assert!(ass.contains("\\kf"));
        let parsed_ass = parse_subtitles(SubtitleFormat::Ass, &ass).expect("parse ass");
        assert_eq!(parsed_ass.len(), 2);
        assert_eq!(parsed_ass[0].start_ms, 1_250);
        assert_eq!(parsed_ass[0].end_ms, 3_500);
        assert_eq!(parsed_ass[0].speaker.as_deref(), Some("Speaker 1"));
        assert_eq!(parsed_ass[0].words.len(), 2);
        assert_eq!(parsed_ass[0].words[0].text, "नमस्ते");
        assert_eq!(parsed_ass[1].text, "Fast, offline, zero-cloud captions.");
    }

    #[test]
    fn subtitle_parsers_reject_malformed_reversed_and_empty_inputs() {
        assert!(parse_srt("").is_err());
        assert!(parse_vtt("   \n  ").is_err());
        assert!(parse_ass("").is_err());

        // Reversed timestamps (end <= start) must be rejected.
        let reversed_srt = "1\n00:00:05,000 --> 00:00:04,000\nBackwards\n";
        assert!(parse_srt(reversed_srt).is_err());
        let equal_vtt = "WEBVTT\n\n00:00:02.000 --> 00:00:02.000\nZero\n";
        assert!(parse_vtt(equal_vtt).is_err());

        // Malformed timecodes and missing headers must be rejected.
        assert!(parse_srt("1\n00:75:00,000 --> 00:76:00,000\nBad mins\n").is_err());
        assert!(parse_vtt("00:00:01.000 --> 00:00:02.000\nNo header\n").is_err());
        assert!(parse_ass("[Script Info]\nTitle: Empty\n").is_err());
        assert!(
            parse_ass(
                "[Events]\nDialogue: 0,0:00:05.00,0:00:02.00,Default,,0,0,0,,Reversed\n"
            )
            .is_err()
        );
    }

    #[test]
    fn wav_riff_parser_handles_odd_chunk_alignment_and_rejects_corrupt_headers() {
        let samples = synth_sine(440.0, 0.5, 50, WHISPER_SAMPLE_RATE_HZ);
        let base_wav = encode_wav_16khz_mono(&samples).expect("encode wav");
        let decoded = parse_wav_16khz_mono(&base_wav).expect("decode wav");
        assert_eq!(decoded.sample_rate_hz, WHISPER_SAMPLE_RATE_HZ);
        assert_eq!(decoded.channels, 1);
        assert_eq!(decoded.samples.len(), samples.len());

        // Inject an odd-length 3-byte JUNK chunk (+ 1 pad byte) between fmt and data.
        let mut padded_wav = Vec::new();
        padded_wav.extend_from_slice(&base_wav[0..36]); // RIFF + WAVE + fmt chunk
        padded_wav.extend_from_slice(b"JUNK");
        padded_wav.extend_from_slice(&3u32.to_le_bytes());
        padded_wav.extend_from_slice(&[0xAA, 0xBB, 0xCC, 0x00]); // 3 payload + 1 pad
        padded_wav.extend_from_slice(&base_wav[36..]); // data chunk
        let new_riff_size = (padded_wav.len() - 8) as u32;
        padded_wav[4..8].copy_from_slice(&new_riff_size.to_le_bytes());
        let decoded_odd = parse_wav_16khz_mono(&padded_wav).expect("decode odd-aligned wav");
        assert_eq!(decoded_odd.samples.len(), samples.len());

        // Negative cases: non-RIFF, truncated, wrong sample rate, wrong channels.
        assert!(parse_wav_16khz_mono(b"NOT_A_WAV_FILE").is_err());
        assert!(parse_wav_16khz_mono(&base_wav[..20]).is_err());

        let mut bad_rate = base_wav.clone();
        bad_rate[24..28].copy_from_slice(&44_100u32.to_le_bytes());
        assert!(parse_wav_16khz_mono(&bad_rate).is_err());

        let mut stereo = base_wav;
        stereo[22..24].copy_from_slice(&2u16.to_le_bytes());
        assert!(parse_wav_16khz_mono(&stereo).is_err());
    }

    #[test]
    fn vad_detects_speech_and_computes_silence_cut_list() {
        let sr = WHISPER_SAMPLE_RATE_HZ;
        let mut pcm = Vec::new();
        pcm.extend(vec![0.0f32; (sr as usize) / 2]); // 500ms leading silence
        pcm.extend(synth_sine(300.0, 0.4, 600, sr)); // 600ms speech #1
        pcm.extend(vec![0.0f32; sr as usize]); // 1000ms middle silence
        pcm.extend(synth_sine(500.0, 0.35, 500, sr)); // 500ms speech #2
        pcm.extend(vec![0.0f32; (sr as usize) / 2]); // 500ms trailing silence

        let cfg = VadConfig {
            threshold_dbfs: -35.0,
            min_silence_ms: 300,
            min_speech_ms: 150,
            padding_ms: 40,
            ..VadConfig::default()
        };

        let speech = detect_speech_segments(&pcm, sr, &cfg).expect("detect speech");
        assert_eq!(speech.len(), 2);
        assert!(speech[0].start_ms <= 500 && speech[0].end_ms >= 1_050);
        assert!(speech[1].start_ms <= 2_100 && speech[1].end_ms >= 2_550);

        let cuts = compute_silence_cut_list(&pcm, sr, &cfg).expect("silence cuts");
        assert_eq!(cuts.len(), 3);
        assert!(cuts[1].end_ms - cuts[1].start_ms >= 800);

        assert!(detect_speech_segments(&[], sr, &cfg).is_err());
    }

    #[test]
    fn speaker_diarization_separates_two_voices_and_merges_adjacent_same_speaker() {
        let sr = WHISPER_SAMPLE_RATE_HZ;
        // Speaker 1: 220 Hz low pitch (two adjacent turns with 300ms gap -> should merge).
        // Speaker 2: 1800 Hz higher centroid voice.
        let mut pcm = Vec::new();
        pcm.extend(synth_sine(220.0, 0.45, 500, sr)); // 0..500ms (Speaker 1)
        pcm.extend(vec![0.0f32; (sr as usize * 3) / 10]); // 500..800ms gap
        pcm.extend(synth_sine(240.0, 0.45, 500, sr)); // 800..1300ms (Speaker 1)
        pcm.extend(vec![0.0f32; sr as usize / 2]); // 1300..1800ms gap
        pcm.extend(synth_sine(1_800.0, 0.40, 600, sr)); // 1800..2400ms (Speaker 2)

        let speech = vec![
            TimeSegment {
                start_ms: 0,
                end_ms: 500,
                rms_dbfs: -10.0,
                zcr: 0.03,
            },
            TimeSegment {
                start_ms: 800,
                end_ms: 1_300,
                rms_dbfs: -10.0,
                zcr: 0.03,
            },
            TimeSegment {
                start_ms: 1_800,
                end_ms: 2_400,
                rms_dbfs: -11.0,
                zcr: 0.22,
            },
        ];

        let diarized = diarize_segments(&pcm, sr, &speech, &DiarizationConfig::default())
            .expect("diarize");
        assert_eq!(diarized.len(), 2);
        assert_eq!(diarized[0].speaker, "Speaker 1");
        assert_eq!(diarized[0].start_ms, 0);
        assert_eq!(diarized[0].end_ms, 1_300);
        assert_eq!(diarized[1].speaker, "Speaker 2");
        assert_eq!(diarized[1].start_ms, 1_800);
        assert_eq!(diarized[1].end_ms, 2_400);
        assert!(diarized[1].spectral_centroid_hz > diarized[0].spectral_centroid_hz + 800.0);

        let bad_cfg = DiarizationConfig {
            max_speakers: 0,
            ..DiarizationConfig::default()
        };
        assert!(diarize_segments(&pcm, sr, &speech, &bad_cfg).is_err());
    }

    #[test]
    fn whisper_model_tier_planner_enforces_ram_budget_and_thread_limits() {
        assert_eq!(
            WhisperModelTier::select_best_for_ram(2_048).expect("select large"),
            WhisperModelTier::LargeV3Turbo
        );
        assert_eq!(
            WhisperModelTier::select_best_for_ram(600).expect("select small"),
            WhisperModelTier::Small
        );
        assert!(matches!(
            WhisperModelTier::select_best_for_ram(64),
            Err(OfflineAiError::MemoryBudgetExceeded { .. })
        ));

        let plan = WhisperModelTier::Small
            .plan_execution(8, 1_024)
            .expect("plan small");
        assert_eq!(plan.worker_threads, 6);
        assert_eq!(plan.estimated_ram_mb, 512);

        assert!(matches!(
            WhisperModelTier::LargeV3Turbo.plan_execution(8, 1_024),
            Err(OfflineAiError::MemoryBudgetExceeded { .. })
        ));
        assert!(WhisperModelTier::Tiny.plan_execution(0, 512).is_err());
    }
}
