// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Panic-safe C-ABI FFI surface for Milestone 15.6 exposing on-device Zero-GPL AI engines:
//! 1. `capstudio_whisper_plan_decode_json` (`whisper_onnx` + `WhisperModelTier`)
//! 2. `capstudio_dtw_align_json` (`dtw_align_tokens`)
//! 3. `capstudio_neural_vad_json` (`detect_neural_speech_segments` + silence cut-list)
//! 4. `capstudio_diarize_ahc_json` (`cluster_speaker_embeddings_ahc`)
//! 5. `capstudio_tts_viseme_json` (`PermissiveG2pEngine` + `text_to_viseme_track_60fps`)
//! 6. `capstudio_semantic_emoji_json` (`HinglishEmojiMatcher` + `SemanticEmojiMatcher`)

use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use capstudio_ai_offline::{
    AhcDiarizationConfig, EmojiEmbeddingEntry, G2pLanguage, HinglishEmojiMatcher,
    NeuralVadAggressiveness, NeuralVadConfig, PermissiveG2pEngine, SpeakerEmbeddingSegment,
    TTS_SEQUENTIAL_RAM_CAP_MIB, TtsOnnxRegistry, WhisperModelTier, WhisperTokenPiece,
    cluster_speaker_embeddings_ahc, compute_neural_silence_cut_list,
    decode_whisper_timestamp_tokens, detect_neural_speech_segments, dtw_align_tokens,
    is_onnx_runtime_compiled, median_filter_attention, text_to_viseme_track_60fps,
    validate_g2p_backend_id, verify_blocked_non_commercial_models_rejected,
    words_to_subtitle_cues,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::ffi_abi::{error_json, into_c_string};

const MAX_TOKENS: usize = 512;
const MAX_DTW_FRAMES: usize = 2_048;
const MAX_VAD_SAMPLES: usize = 160_000; // 10 s at 16 kHz
const MAX_AHC_SEGMENTS: usize = 128;
const MAX_AHC_DIM: usize = 512;
const MAX_TEXT_CHARS: usize = 4_096;
const MAX_EMOJI_ENTRIES: usize = 128;

fn parse_c_json<T: for<'de> Deserialize<'de>>(
    ptr: *const c_char,
    label: &str,
) -> Result<T, String> {
    if ptr.is_null() {
        return Err(format!("{label} pointer must not be null"));
    }
    // SAFETY: Caller passed a non-null NUL-terminated C string for this call.
    let raw = unsafe { CStr::from_ptr(ptr) }
        .to_str()
        .map_err(|_| format!("{label} must be valid UTF-8"))?;
    if raw.trim().is_empty() {
        return Err(format!("{label} must not be empty"));
    }
    serde_json::from_str::<T>(raw).map_err(|e| format!("invalid {label} JSON: {e}"))
}

fn run_json_ffi<Req, F>(ptr: *const c_char, label: &str, handler: F) -> *mut c_char
where
    Req: for<'de> Deserialize<'de>,
    F: FnOnce(Req) -> Result<serde_json::Value, String>,
{
    let result = catch_unwind(AssertUnwindSafe(|| {
        let req = parse_c_json::<Req>(ptr, label)?;
        handler(req)
    }));
    match result {
        Ok(Ok(val)) => into_c_string(&val.to_string()),
        Ok(Err(msg)) => error_json(&msg),
        Err(_) => error_json(&format!("panic inside {label}")),
    }
}

#[derive(Debug, Deserialize)]
struct WhisperTokenInput {
    text: String,
    #[serde(default = "default_confidence")]
    confidence: f32,
}

const fn default_confidence() -> f32 {
    0.95
}

#[derive(Debug, Deserialize)]
struct WhisperPlanDecodeRequest {
    #[serde(default)]
    tier: Option<String>,
    #[serde(default = "default_cpu_cores")]
    available_cpu_cores: usize,
    #[serde(default = "default_ram_mb")]
    ram_budget_mb: u32,
    #[serde(default = "default_max_words_per_cue")]
    max_words_per_cue: usize,
    #[serde(default)]
    tokens: Vec<WhisperTokenInput>,
}

const fn default_cpu_cores() -> usize {
    4
}
const fn default_ram_mb() -> u32 {
    512
}
const fn default_max_words_per_cue() -> usize {
    6
}

fn parse_whisper_tier(name: &str) -> Result<WhisperModelTier, String> {
    match name.trim().to_ascii_lowercase().as_str() {
        "tiny" | "whisper-tiny" | "whisper-hinglish-tiny-onnx" => Ok(WhisperModelTier::Tiny),
        "base" | "whisper-base" => Ok(WhisperModelTier::Base),
        "small" | "whisper-small" => Ok(WhisperModelTier::Small),
        "medium" | "whisper-medium" => Ok(WhisperModelTier::Medium),
        "large_v3_turbo" | "large-v3-turbo" | "turbo" => Ok(WhisperModelTier::LargeV3Turbo),
        other => Err(format!("unsupported whisper tier: {other}")),
    }
}

fn handle_whisper_plan_decode(req: WhisperPlanDecodeRequest) -> Result<serde_json::Value, String> {
    if req.tokens.len() > MAX_TOKENS {
        return Err(format!("tokens length {} exceeds ceiling {MAX_TOKENS}", req.tokens.len()));
    }
    let tier = match req.tier.as_deref() {
        Some(t) if !t.trim().is_empty() && t.trim() != "auto" => parse_whisper_tier(t)?,
        _ => WhisperModelTier::select_best_for_ram(req.ram_budget_mb)
            .map_err(|e| format!("whisper tier selection failed: {e}"))?,
    };
    let plan = tier
        .plan_execution(req.available_cpu_cores, req.ram_budget_mb)
        .map_err(|e| format!("whisper plan failed: {e}"))?;
    let spec = tier.spec();
    let pieces: Vec<WhisperTokenPiece> = req
        .tokens
        .into_iter()
        .map(|t| WhisperTokenPiece { token: t.text, probability: t.confidence })
        .collect();
    let words = if pieces.is_empty() {
        Vec::new()
    } else {
        decode_whisper_timestamp_tokens(&pieces, 0)
            .map_err(|e| format!("whisper token decode failed: {e}"))?
    };
    let cues = if words.is_empty() {
        Vec::new()
    } else {
        words_to_subtitle_cues(&words, req.max_words_per_cue.max(1), 800, None).map_err(|e| format!("cue build failed: {e}"))?
    };
    Ok(json!({
        "ok": true,
        "onnx_runtime_compiled": is_onnx_runtime_compiled(),
        "model_id": spec.model_id,
        "license_spdx": spec.license_spdx,
        "worker_threads": plan.worker_threads,
        "estimated_ram_mb": plan.estimated_ram_mb,
        "ram_budget_mb": plan.ram_budget_mb,
        "word_count": words.len(),
        "cue_count": cues.len(),
        "words": words.iter().map(|w| json!({
            "text": w.text,
            "start_ms": w.start_ms,
            "end_ms": w.end_ms,
            "confidence": w.confidence,
        })).collect::<Vec<_>>(),
        "cues": cues.iter().map(|c| json!({
            "index": c.index,
            "start_ms": c.start_ms,
            "end_ms": c.end_ms,
            "text": c.text,
        })).collect::<Vec<_>>(),
    }))
}

#[derive(Debug, Deserialize)]
struct DtwAlignRequest {
    attention: Vec<f32>,
    num_tokens: usize,
    num_frames: usize,
    #[serde(default = "default_frame_hop_ms")]
    frame_hop_ms: f64,
    #[serde(default = "default_median_kernel")]
    median_kernel: usize,
    words: Vec<String>,
}

const fn default_frame_hop_ms() -> f64 {
    20.0
}
const fn default_median_kernel() -> usize {
    3
}

fn handle_dtw_align(req: DtwAlignRequest) -> Result<serde_json::Value, String> {
    if req.num_tokens > MAX_TOKENS || req.num_frames > MAX_DTW_FRAMES {
        return Err(format!(
            "DTW dimensions ({}x{}) exceed ceiling ({MAX_TOKENS}x{MAX_DTW_FRAMES})",
            req.num_tokens, req.num_frames
        ));
    }
    let smoothed = if req.median_kernel > 1 && req.attention.len() == req.num_tokens * req.num_frames {
        median_filter_attention(&req.attention, req.num_tokens, req.num_frames, req.median_kernel)
    } else {
        req.attention
    };
    let aligned = dtw_align_tokens(
        &smoothed,
        req.num_tokens,
        req.num_frames,
        req.frame_hop_ms,
        &req.words,
    )
    .map_err(|e| format!("dtw alignment failed: {e}"))?;
    Ok(json!({
        "ok": true,
        "aligned_count": aligned.len(),
        "words": aligned,
    }))
}

#[derive(Debug, Deserialize)]
struct NeuralVadRequest {
    pcm_16k: Vec<f32>,
    #[serde(default)]
    aggressiveness: Option<String>,
    #[serde(default = "default_min_speech_ms")]
    min_speech_ms: u64,
    #[serde(default = "default_min_silence_ms")]
    min_silence_ms: u64,
}

const fn default_min_speech_ms() -> u64 {
    120
}
const fn default_min_silence_ms() -> u64 {
    200
}

fn handle_neural_vad(req: NeuralVadRequest) -> Result<serde_json::Value, String> {
    if req.pcm_16k.is_empty() || req.pcm_16k.len() > MAX_VAD_SAMPLES {
        return Err(format!(
            "pcm_16k length {} must be in 1..={MAX_VAD_SAMPLES}",
            req.pcm_16k.len()
        ));
    }
    let agg = match req.aggressiveness.as_deref().unwrap_or("normal") {
        "quality" => NeuralVadAggressiveness::Quality,
        "low_bitrate" => NeuralVadAggressiveness::LowBitrate,
        "aggressive" => NeuralVadAggressiveness::Aggressive,
        "very_aggressive" => NeuralVadAggressiveness::VeryAggressive,
        _ => NeuralVadAggressiveness::Aggressive,
    };
    let cfg = NeuralVadConfig {
        aggressiveness: agg,
        min_speech_ms: req.min_speech_ms,
        min_silence_ms: req.min_silence_ms,
        ..NeuralVadConfig::default()
    };
    let speech = detect_neural_speech_segments(&req.pcm_16k, 16_000, &cfg)
        .map_err(|e| format!("neural VAD failed: {e}"))?;
    let cuts = compute_neural_silence_cut_list(&req.pcm_16k, 16_000, &cfg)
        .map_err(|e| format!("neural silence cut-list failed: {e}"))?;
    Ok(json!({
        "ok": true,
        "speech_count": speech.len(),
        "silence_cut_count": cuts.len(),
        "speech_segments": speech.iter().map(|s| json!({"start_ms": s.start_ms, "end_ms": s.end_ms})).collect::<Vec<_>>(),
        "silence_cuts": cuts.iter().map(|s| json!({"start_ms": s.start_ms, "end_ms": s.end_ms})).collect::<Vec<_>>(),
    }))
}

#[derive(Debug, Deserialize)]
struct DiarizeAhcRequest {
    segments: Vec<SpeakerEmbeddingSegment>,
    expected_dim: usize,
    #[serde(default = "default_cosine_dist")]
    cosine_distance_threshold: f32,
    #[serde(default = "default_min_speakers")]
    min_speakers: usize,
    #[serde(default)]
    max_speakers: Option<usize>,
}

const fn default_cosine_dist() -> f32 {
    0.35
}
const fn default_min_speakers() -> usize {
    1
}

fn handle_diarize_ahc(req: DiarizeAhcRequest) -> Result<serde_json::Value, String> {
    if req.segments.len() > MAX_AHC_SEGMENTS || req.expected_dim > MAX_AHC_DIM {
        return Err(format!(
            "AHC input exceeds ceiling (segments <= {MAX_AHC_SEGMENTS}, dim <= {MAX_AHC_DIM})"
        ));
    }
    let cfg = AhcDiarizationConfig {
        expected_dim: req.expected_dim,
        cosine_distance_threshold: req.cosine_distance_threshold,
        min_speakers: req.min_speakers,
        max_speakers: req.max_speakers,
    };
    let labeled = cluster_speaker_embeddings_ahc(&req.segments, &cfg)
        .map_err(|e| format!("AHC diarization failed: {e}"))?;
    let speaker_count = labeled
        .iter()
        .map(|s| s.speaker_index + 1)
        .max()
        .unwrap_or(0);
    Ok(json!({
        "ok": true,
        "speaker_count": speaker_count,
        "segments": labeled,
    }))
}

#[derive(Debug, Deserialize)]
struct TtsVisemeRequest {
    text: String,
    #[serde(default = "default_lang")]
    language: String,
    #[serde(default = "default_duration_ms")]
    total_duration_ms: u64,
    #[serde(default)]
    backend_id: Option<String>,
}

fn default_lang() -> String {
    "hinglish".to_string()
}
const fn default_duration_ms() -> u64 {
    1_500
}

fn handle_tts_viseme(req: TtsVisemeRequest) -> Result<serde_json::Value, String> {
    if req.text.trim().is_empty() || req.text.chars().count() > MAX_TEXT_CHARS {
        return Err(format!("text must be 1..={MAX_TEXT_CHARS} chars"));
    }
    if let Some(ref backend) = req.backend_id {
        validate_g2p_backend_id(backend).map_err(|e| format!("G2P backend rejected: {e}"))?;
    }
    let lang = match req.language.trim().to_ascii_lowercase().as_str() {
        "en" | "english" => G2pLanguage::English,
        "hinglish" | "hi" | "hi-latn" => G2pLanguage::RomanHinglish,
        "auto" => G2pLanguage::Auto,
        other => return Err(format!("unsupported G2P language: {other}")),
    };
    let engine = PermissiveG2pEngine::new();
    let tokens = engine
        .phonemize_text(&req.text, lang)
        .map_err(|e| format!("G2P phonemization failed: {e}"))?;
    let frames = text_to_viseme_track_60fps(&engine, &req.text, lang, req.total_duration_ms)
        .map_err(|e| format!("viseme track generation failed: {e}"))?;
    let registry = TtsOnnxRegistry::new().map_err(|e| format!("TTS registry init failed: {e}"))?;
    Ok(json!({
        "ok": true,
        "lexicon_size": engine.lexicon_size(),
        "tts_ram_cap_mib": TTS_SEQUENTIAL_RAM_CAP_MIB,
        "active_tts_ram_mb": registry.active_ram_mb(),
        "phoneme_count": tokens.len(),
        "viseme_frame_count": frames.len(),
        "visemes": frames.iter().take(120).map(|f| json!({
            "frame_index": f.frame_index,
            "timestamp_ms": f.timestamp_ms,
            "viseme": format!("{:?}", f.viseme),
            "weight": f.weight,
        })).collect::<Vec<_>>(),
    }))
}

#[derive(Debug, Deserialize, Serialize)]
struct EmojiEmbeddingInput {
    shortcode: String,
    pack_id: String,
    vector: Vec<f32>,
}

#[derive(Debug, Deserialize)]
struct SemanticEmojiRequest {
    caption: String,
    #[serde(default = "default_embed_dim")]
    embedding_dim: usize,
    #[serde(default)]
    embeddings: Vec<EmojiEmbeddingInput>,
    #[serde(default)]
    query_embedding: Option<Vec<f32>>,
    #[serde(default = "default_min_cosine")]
    min_cosine_score: f32,
    #[serde(default = "default_limit")]
    limit: usize,
    #[serde(default)]
    cloud_fallback_opt_in: bool,
}

const fn default_embed_dim() -> usize {
    4
}
const fn default_min_cosine() -> f32 {
    0.55
}
const fn default_limit() -> usize {
    4
}

fn handle_semantic_emoji(req: SemanticEmojiRequest) -> Result<serde_json::Value, String> {
    if req.caption.chars().count() > MAX_TEXT_CHARS {
        return Err(format!("caption exceeds {MAX_TEXT_CHARS} chars"));
    }
    if req.embeddings.len() > MAX_EMOJI_ENTRIES {
        return Err(format!("embeddings length exceeds ceiling {MAX_EMOJI_ENTRIES}"));
    }
    verify_blocked_non_commercial_models_rejected()
        .map_err(|e| format!("license audit failed: {e}"))?;
    let mut matcher = HinglishEmojiMatcher::new(req.embedding_dim.max(1), req.cloud_fallback_opt_in)
        .map_err(|e| format!("emoji matcher init failed: {e}"))?;
    for entry in req.embeddings {
        matcher
            .register_semantic_embedding(EmojiEmbeddingEntry {
                shortcode: entry.shortcode,
                pack_id: entry.pack_id,
                vector: entry.vector,
            })
            .map_err(|e| format!("embedding register failed: {e}"))?;
    }
    let resolution = matcher
        .match_caption(
            &req.caption,
            req.query_embedding.as_deref(),
            req.min_cosine_score,
            req.limit.max(1),
        )
        .map_err(|e| format!("emoji match failed: {e}"))?;
    Ok(json!({
        "ok": true,
        "idiom_count": matcher.idiom_count(),
        "tier": format!("{:?}", resolution.tier),
        "hits": resolution.hits,
        "cloud_fallback": resolution.cloud_fallback,
    }))
}

/// Plans Whisper tier/threads and decodes Whisper timestamp tokens into subtitle cues.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_whisper_plan_decode_json(request_json: *const c_char) -> *mut c_char {
    run_json_ffi(request_json, "capstudio_whisper_plan_decode_json", handle_whisper_plan_decode)
}

/// Runs pure-Rust Whisper cross-attention DTW word alignment with median smoothing.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_dtw_align_json(request_json: *const c_char) -> *mut c_char {
    run_json_ffi(request_json, "capstudio_dtw_align_json", handle_dtw_align)
}

/// Runs `earshot` neural VAD speech segmentation and silence cut-list computation.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_neural_vad_json(request_json: *const c_char) -> *mut c_char {
    run_json_ffi(request_json, "capstudio_neural_vad_json", handle_neural_vad)
}

/// Runs L2-normalized cosine Agglomerative Hierarchical Clustering speaker diarization.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_diarize_ahc_json(request_json: *const c_char) -> *mut c_char {
    run_json_ffi(request_json, "capstudio_diarize_ahc_json", handle_diarize_ahc)
}

/// Runs permissive English/Hinglish G2P + 60fps Preston-Blair viseme lip-sync generation.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_tts_viseme_json(request_json: *const c_char) -> *mut c_char {
    run_json_ffi(request_json, "capstudio_tts_viseme_json", handle_tts_viseme)
}

/// Runs 3-tier Hinglish + semantic cosine emoji matching with Zero-GPL license audit.
#[unsafe(no_mangle)]
pub extern "C" fn capstudio_semantic_emoji_json(request_json: *const c_char) -> *mut c_char {
    run_json_ffi(request_json, "capstudio_semantic_emoji_json", handle_semantic_emoji)
}
