// SPDX-License-Identifier: Apache-2.0
//! Pure-Rust INT8/FP16 L2-normalized cosine similarity and Hybrid Reciprocal Rank Fusion
//! (RRF, `k = 60`) for local multimodal media search across visual keyframes and FTS5
//! transcripts.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::error::{StorageError, StorageResult};

/// Default Reciprocal Rank Fusion smoothing constant (`k = 60`, Cormack et al. 2009).
pub const DEFAULT_RRF_K: f64 = 60.0;

/// Quantized L2-normalized INT8 vector alongside its dequantization scale.
#[derive(Debug, Clone, PartialEq)]
pub struct QuantizedInt8Vector {
    /// Symmetric signed INT8 payload (`[-127, 127]`, stored as two's-complement bytes).
    pub bytes: Vec<u8>,
    /// Positive scale factor such that `f32_val ~= (i8_val as f32) * scale`.
    pub scale: f32,
}

/// Visual candidate ranked by cosine similarity.
#[derive(Debug, Clone, PartialEq)]
pub struct VisualRankEntry {
    /// Media asset identifier.
    pub media_id: String,
    /// Zero-based scene-cut index within the media asset.
    pub scene_cut_index: u32,
    /// Keyframe timestamp in milliseconds.
    pub timestamp_ms: u64,
    /// Scene segment duration in milliseconds.
    pub duration_ms: u64,
    /// Cosine similarity in `[-1.0, 1.0]`.
    pub cosine_similarity: f64,
}

/// Transcript candidate ranked by SQLite FTS5 BM25 score.
#[derive(Debug, Clone, PartialEq)]
pub struct TranscriptRankEntry {
    /// Media asset identifier.
    pub media_id: String,
    /// Transcript segment start timestamp in milliseconds.
    pub start_ms: u64,
    /// Transcript segment end timestamp in milliseconds.
    pub end_ms: u64,
    /// Raw SQLite FTS5 `bm25()` score (more negative is a stronger match).
    pub bm25_score: f64,
    /// Matched transcript snippet text.
    pub snippet: String,
}

/// Fused hybrid search hit returned by [`fuse_hybrid_rrf`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HybridRrfHit {
    /// 1-based rank in the fused result list.
    pub rank: usize,
    /// Media asset identifier.
    pub media_id: String,
    /// Scene-cut index (`0` for transcript-only hits).
    pub scene_cut_index: u32,
    /// Keyframe or transcript start timestamp in milliseconds.
    pub timestamp_ms: u64,
    /// Clip or transcript segment duration in milliseconds.
    pub duration_ms: u64,
    /// Combined Reciprocal Rank Fusion score.
    pub rrf_score: f64,
    /// 1-based visual rank, if present in visual candidates.
    pub visual_rank: Option<usize>,
    /// Cosine similarity, if present in visual candidates.
    pub visual_cosine: Option<f64>,
    /// 1-based transcript rank, if present in FTS5 candidates.
    pub transcript_rank: Option<usize>,
    /// SQLite FTS5 BM25 score, if present in FTS5 candidates.
    pub transcript_bm25: Option<f64>,
    /// Matched transcript snippet, if present.
    pub transcript_snippet: Option<String>,
}

/// Parameters controlling Hybrid Reciprocal Rank Fusion.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HybridRrfConfig {
    /// Maximum number of fused results to return (`1..=50`).
    pub top_k: usize,
    /// RRF smoothing constant (`> 0.0`, default `60.0`).
    pub rrf_k: f64,
    /// Weight applied to visual rank contribution (`[0.0, 1.0]`).
    pub visual_weight: f64,
    /// Weight applied to transcript rank contribution (`[0.0, 1.0]`).
    pub transcript_weight: f64,
    /// Minimum fused RRF score threshold (`[0.0, 1.0]`).
    pub min_rrf_score: f64,
}

impl Default for HybridRrfConfig {
    fn default() -> Self {
        Self {
            top_k: 10,
            rrf_k: DEFAULT_RRF_K,
            visual_weight: 0.5,
            transcript_weight: 0.5,
            min_rrf_score: 0.0,
        }
    }
}

/// L2-normalize an `f32` embedding and quantize it symmetrically to INT8 (`[-127, 127]`).
pub fn quantize_l2_int8(values: &[f32]) -> StorageResult<QuantizedInt8Vector> {
    if values.is_empty() {
        return Err(StorageError::InvalidInput(
            "embedding vector must be non-empty".to_string(),
        ));
    }
    let mut norm_sq = 0.0_f64;
    for &v in values {
        if !v.is_finite() {
            return Err(StorageError::InvalidInput(
                "embedding contains non-finite value".to_string(),
            ));
        }
        norm_sq += f64::from(v) * f64::from(v);
    }
    if norm_sq <= 1e-12 {
        return Err(StorageError::InvalidInput(
            "embedding L2 norm must be positive".to_string(),
        ));
    }
    let inv_norm = (1.0 / norm_sq.sqrt()) as f32;
    let mut max_abs = 0.0_f32;
    let mut norm = Vec::with_capacity(values.len());
    for &v in values {
        let nv = v * inv_norm;
        max_abs = max_abs.max(nv.abs());
        norm.push(nv);
    }
    let scale = (max_abs / 127.0).max(1e-7);
    let mut bytes = Vec::with_capacity(norm.len());
    for nv in norm {
        let q = (nv / scale).round().clamp(-127.0, 127.0) as i8;
        bytes.push(q as u8);
    }
    Ok(QuantizedInt8Vector { bytes, scale })
}

/// Fast pure-Rust INT8 dot product for two L2-normalized quantized vectors.
#[inline]
pub fn dot_int8_normalized(a: &[u8], scale_a: f32, b: &[u8], scale_b: f32) -> f64 {
    if a.len() != b.len() || a.is_empty() || !scale_a.is_finite() || !scale_b.is_finite() {
        return 0.0;
    }
    let mut acc0: i64 = 0;
    let mut acc1: i64 = 0;
    let mut acc2: i64 = 0;
    let mut acc3: i64 = 0;
    let (chunks_a, rem_a) = a.as_chunks::<4>();
    let (chunks_b, rem_b) = b.as_chunks::<4>();
    for (ca, cb) in chunks_a.iter().zip(chunks_b.iter()) {
        acc0 += i64::from(ca[0] as i8) * i64::from(cb[0] as i8);
        acc1 += i64::from(ca[1] as i8) * i64::from(cb[1] as i8);
        acc2 += i64::from(ca[2] as i8) * i64::from(cb[2] as i8);
        acc3 += i64::from(ca[3] as i8) * i64::from(cb[3] as i8);
    }
    let mut acc = acc0 + acc1 + acc2 + acc3;
    for (&x, &y) in rem_a.iter().zip(rem_b.iter()) {
        acc += i64::from(x as i8) * i64::from(y as i8);
    }
    let raw = acc as f64 * f64::from(scale_a) * f64::from(scale_b);
    if !raw.is_finite() {
        return 0.0;
    }
    raw.clamp(-1.0, 1.0)
}

/// Encode an L2-normalized `f32` vector into little-endian IEEE 754 binary16 bytes.
pub fn encode_l2_fp16(values: &[f32]) -> StorageResult<Vec<u8>> {
    if values.is_empty() {
        return Err(StorageError::InvalidInput(
            "embedding vector must be non-empty".to_string(),
        ));
    }
    let mut norm_sq = 0.0_f64;
    for &v in values {
        if !v.is_finite() {
            return Err(StorageError::InvalidInput(
                "embedding contains non-finite value".to_string(),
            ));
        }
        norm_sq += f64::from(v) * f64::from(v);
    }
    if norm_sq <= 1e-12 {
        return Err(StorageError::InvalidInput(
            "embedding L2 norm must be positive".to_string(),
        ));
    }
    let inv_norm = (1.0 / norm_sq.sqrt()) as f32;
    let mut out = Vec::with_capacity(values.len() * 2);
    for &v in values {
        let bits = f32_to_f16_bits(v * inv_norm);
        out.extend_from_slice(&bits.to_le_bytes());
    }
    Ok(out)
}

/// Compute cosine similarity between an L2-normalized `f32` query and an FP16 byte blob.
pub fn dot_fp16_normalized(query_l2: &[f32], fp16_bytes: &[u8]) -> f64 {
    if fp16_bytes.len() != query_l2.len().saturating_mul(2) {
        return 0.0;
    }
    let mut acc = 0.0_f64;
    let (pairs, _) = fp16_bytes.as_chunks::<2>();
    for (&q, &chunk) in query_l2.iter().zip(pairs.iter()) {
        let bits = u16::from_le_bytes(chunk);
        acc += f64::from(q) * f64::from(f16_bits_to_f32(bits));
    }
    if !acc.is_finite() {
        return 0.0;
    }
    acc.clamp(-1.0, 1.0)
}

/// Fuse visual cosine rankings and FTS5 transcript rankings via Reciprocal Rank Fusion.
pub fn fuse_hybrid_rrf(
    visual_hits: &[VisualRankEntry],
    transcript_hits: &[TranscriptRankEntry],
    config: &HybridRrfConfig,
) -> StorageResult<Vec<HybridRrfHit>> {
    if config.top_k == 0 || config.top_k > 50 {
        return Err(StorageError::InvalidInput(
            "top_k must be in 1..=50".to_string(),
        ));
    }
    if !config.rrf_k.is_finite() || config.rrf_k <= 0.0 {
        return Err(StorageError::InvalidInput(
            "rrf_k must be finite and > 0".to_string(),
        ));
    }
    if !config.visual_weight.is_finite()
        || !config.transcript_weight.is_finite()
        || config.visual_weight < 0.0
        || config.transcript_weight < 0.0
        || !config.min_rrf_score.is_finite()
        || !(0.0..=1.0).contains(&config.min_rrf_score)
    {
        return Err(StorageError::InvalidInput(
            "RRF weights and min_rrf_score must be finite and non-negative".to_string(),
        ));
    }

    let mut vis_sorted: Vec<&VisualRankEntry> = visual_hits
        .iter()
        .filter(|v| v.cosine_similarity.is_finite())
        .collect();
    vis_sorted.sort_by(|a, b| {
        b.cosine_similarity
            .total_cmp(&a.cosine_similarity)
            .then_with(|| a.media_id.cmp(&b.media_id))
            .then_with(|| a.timestamp_ms.cmp(&b.timestamp_ms))
    });

    let mut fts_sorted: Vec<&TranscriptRankEntry> = transcript_hits
        .iter()
        .filter(|t| t.bm25_score.is_finite())
        .collect();
    fts_sorted.sort_by(|a, b| {
        a.bm25_score
            .total_cmp(&b.bm25_score)
            .then_with(|| a.media_id.cmp(&b.media_id))
            .then_with(|| a.start_ms.cmp(&b.start_ms))
    });

    // Key by (media_id, bucket_ts_ms) so nearby transcript segments merge cleanly onto keyframes.
    let mut merged: HashMap<(String, u64), HybridRrfHit> = HashMap::new();
    for (idx, v) in vis_sorted.iter().enumerate() {
        let rank = idx + 1;
        let contrib = config.visual_weight / (config.rrf_k + rank as f64);
        let key = (v.media_id.clone(), v.timestamp_ms);
        merged.insert(
            key,
            HybridRrfHit {
                rank: 0,
                media_id: v.media_id.clone(),
                scene_cut_index: v.scene_cut_index,
                timestamp_ms: v.timestamp_ms,
                duration_ms: v.duration_ms,
                rrf_score: contrib,
                visual_rank: Some(rank),
                visual_cosine: Some(v.cosine_similarity),
                transcript_rank: None,
                transcript_bm25: None,
                transcript_snippet: None,
            },
        );
    }

    for (idx, t) in fts_sorted.iter().enumerate() {
        let rank = idx + 1;
        let contrib = config.transcript_weight / (config.rrf_k + rank as f64);
        // Attach to an existing keyframe on the same media_id whose range covers start_ms, if any.
        let matching_key = merged
            .iter()
            .find(|((mid, ts), hit)| {
                mid == &t.media_id
                    && t.start_ms >= *ts
                    && t.start_ms <= ts.saturating_add(hit.duration_ms.max(2_000))
            })
            .map(|(k, _)| k.clone());

        if let Some(key) = matching_key {
            if let Some(entry) = merged.get_mut(&key) {
                entry.rrf_score += contrib;
                if entry.transcript_rank.is_none() {
                    entry.transcript_rank = Some(rank);
                    entry.transcript_bm25 = Some(t.bm25_score);
                    entry.transcript_snippet = Some(t.snippet.clone());
                }
            }
        } else {
            let key = (t.media_id.clone(), t.start_ms);
            merged
                .entry(key)
                .and_modify(|e| {
                    e.rrf_score += contrib;
                    if e.transcript_rank.is_none() {
                        e.transcript_rank = Some(rank);
                        e.transcript_bm25 = Some(t.bm25_score);
                        e.transcript_snippet = Some(t.snippet.clone());
                    }
                })
                .or_insert_with(|| HybridRrfHit {
                    rank: 0,
                    media_id: t.media_id.clone(),
                    scene_cut_index: 0,
                    timestamp_ms: t.start_ms,
                    duration_ms: t.end_ms.saturating_sub(t.start_ms),
                    rrf_score: contrib,
                    visual_rank: None,
                    visual_cosine: None,
                    transcript_rank: Some(rank),
                    transcript_bm25: Some(t.bm25_score),
                    transcript_snippet: Some(t.snippet.clone()),
                });
        }
    }

    let mut out: Vec<HybridRrfHit> = merged
        .into_values()
        .filter(|h| h.rrf_score >= config.min_rrf_score)
        .collect();
    out.sort_by(|a, b| {
        b.rrf_score
            .total_cmp(&a.rrf_score)
            .then_with(|| a.media_id.cmp(&b.media_id))
            .then_with(|| a.timestamp_ms.cmp(&b.timestamp_ms))
    });
    out.truncate(config.top_k);
    for (idx, hit) in out.iter_mut().enumerate() {
        hit.rank = idx + 1;
    }
    Ok(out)
}

#[inline]
fn f32_to_f16_bits(val: f32) -> u16 {
    let bits = val.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xff) as i32;
    let frac = bits & 0x007f_ffff;
    if exp == 255 {
        return sign | 0x7c00 | if frac != 0 { 0x0200 } else { 0 };
    }
    let new_exp = exp - 127 + 15;
    if new_exp >= 31 {
        return sign | 0x7c00;
    }
    if new_exp <= 0 {
        if new_exp < -10 {
            return sign;
        }
        let mant = (frac | 0x0080_0000) >> (14 - new_exp);
        return sign | (mant as u16);
    }
    sign | ((new_exp as u16) << 10) | ((frac >> 13) as u16)
}

#[inline]
fn f16_bits_to_f32(bits: u16) -> f32 {
    let sign = u32::from(bits & 0x8000) << 16;
    let exp = u32::from((bits >> 10) & 0x1f);
    let frac = u32::from(bits & 0x03ff);
    let f32_bits = if exp == 0 {
        if frac == 0 {
            sign
        } else {
            let mut m = frac;
            let mut e: i32 = -14;
            while (m & 0x0400) == 0 {
                m <<= 1;
                e -= 1;
            }
            m &= 0x03ff;
            sign | (((e + 127) as u32) << 23) | (m << 13)
        }
    } else if exp == 31 {
        sign | 0x7f80_0000 | (frac << 13)
    } else {
        sign | ((exp + 112) << 23) | (frac << 13)
    };
    f32::from_bits(f32_bits)
}
