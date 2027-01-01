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
pub mod multimodal_embedding_registry;
pub mod neural_vad;
pub mod nextgen_onnx_orchestrator;
pub mod nextgen_post2027_onnx;
pub mod nextgen_vision_onnx;
pub mod onnx_manager;
pub mod realtime_diarized_transcript;
pub mod realtime_speech_captions;
pub mod realtime_speech_voxtral;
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
pub use multimodal_embedding_registry::{
    BANNED_NONCOMMERCIAL_MODELS, MultimodalDeviceTier, MultimodalModelSpec,
    commercial_safe_multimodal_models, to_onnx_descriptor, validate_commercial_multimodal_model,
};
pub use nextgen_vision_onnx::{
    MAX_VISION_FRAME_PIXELS, MAX_VISION_ONNX_FILE_BYTES, NextGenExecutionBackend,
    NextGenVisionAdapterConfig, NextGenVisionModelKind, SIGLIP2_EMBEDDING_DIM, Sam21OnnxAdapter,
    Siglip2OnnxAdapter, VideoDepthOnnxAdapter, is_nextgen_onnx_runtime_available,
    register_nextgen_vision_models,
};
pub use neural_vad::{
    NEURAL_VAD_FRAME_MS, NEURAL_VAD_FRAME_SAMPLES, NEURAL_VAD_SAMPLE_RATE_HZ,
    NeuralVadAggressiveness, NeuralVadConfig, NeuralVadEngine, NeuralVadFrame,
    detect_neural_speech_segments, detect_neural_speech_segments_i16, merge_neural_vad_frames,
};
pub use realtime_speech_captions::{
    MAX_CAPTION_STREAM_CHUNKS, MOBILE_SPEECH_RAM_CAP_MIB, RealtimeCaptionCue,
    RealtimeCaptionFormat, RealtimeSpeechCaptionConfig, RealtimeSpeechCaptionReport,
    evaluate_realtime_speech_captions,
};
pub use realtime_speech_voxtral::{
    BANNED_REALTIME_SPEECH_TOKENS, MAX_REALTIME_SPEECH_LATENCY_MS, MAX_SPEECH_CHUNK_MS,
    MAX_SPEECH_CHUNK_SAMPLES, MAX_SPEECH_ONNX_FILE_BYTES, MIN_SPEECH_CHUNK_MS,
    REALTIME_SPEECH_ALLOWED_SPDX, RealtimeSpeechConfig, RealtimeSpeechModelKind,
    RealtimeSpeechSession, StreamingTranscriptDelta, normalize_speech_token,
    register_realtime_speech_model, validate_realtime_speech_model,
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
#[path = "lib_tests.rs"]
mod tests;
