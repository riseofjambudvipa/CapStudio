// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Offline TTS/viseme and semantic emoji matching handlers backing
//! `capstudio_tts_viseme_json` and `capstudio_semantic_emoji_json`.

use capstudio_ai_offline::{
    EmojiEmbeddingEntry, G2pLanguage, HinglishEmojiMatcher, PermissiveG2pEngine,
    TTS_SEQUENTIAL_RAM_CAP_MIB, TtsOnnxRegistry, text_to_viseme_track_60fps,
    validate_g2p_backend_id, verify_blocked_non_commercial_models_rejected,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

const MAX_TEXT_CHARS: usize = 4_096;
const MAX_EMOJI_ENTRIES: usize = 128;

#[derive(Debug, Deserialize)]
pub(crate) struct TtsVisemeRequest {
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

pub(crate) fn handle_tts_viseme(req: TtsVisemeRequest) -> Result<serde_json::Value, String> {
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
pub(crate) struct EmojiEmbeddingInput {
    shortcode: String,
    pack_id: String,
    vector: Vec<f32>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct SemanticEmojiRequest {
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

pub(crate) fn handle_semantic_emoji(req: SemanticEmojiRequest) -> Result<serde_json::Value, String> {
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
