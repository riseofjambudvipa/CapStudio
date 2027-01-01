// SPDX-License-Identifier: Apache-2.0
//! SQLite Schema v3 local media intelligence index (`keyframe_embeddings` + FTS5
//! `media_transcripts`) and content-addressed SHA-256 R8 alpha mask cache (`mask_alpha_cache`).

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::error::{StorageError, StorageResult};
use crate::hybrid_rrf::{
    HybridRrfConfig, HybridRrfHit, TranscriptRankEntry, VisualRankEntry, dot_fp16_normalized,
    dot_int8_normalized, fuse_hybrid_rrf, quantize_l2_int8,
};
use crate::store::ProjectStore;

/// Maximum inline R8 alpha strip size stored directly in SQLite (`256 KiB`).
pub const MAX_INLINE_ALPHA_BYTES: usize = 262_144;

/// Maximum UTF-8 byte length for a semantic search query string.
pub const MAX_SEARCH_QUERY_BYTES: usize = 512;

/// Stored quantization format for keyframe embeddings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VectorQuantFormat {
    /// Symmetric signed INT8 (`1` byte per dimension).
    Int8,
    /// Little-endian IEEE 754 binary16 (`2` bytes per dimension).
    Fp16,
}

impl VectorQuantFormat {
    fn as_str(self) -> &'static str {
        match self {
            Self::Int8 => "int8",
            Self::Fp16 => "fp16",
        }
    }
}

/// Keyframe embedding payload inserted into `keyframe_embeddings`.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyframeEmbeddingRecord {
    /// Owning project identifier.
    pub project_id: String,
    /// Media clip identifier.
    pub media_id: String,
    /// Zero-based scene-cut index.
    pub scene_cut_index: u32,
    /// Keyframe timestamp in milliseconds.
    pub timestamp_ms: u64,
    /// Scene segment duration in milliseconds.
    pub duration_ms: u64,
    /// Commercial-safe model identifier (e.g. `siglip2-base-patch16-int8`).
    pub model_id: String,
    /// Quantization encoding (`Int8` or `Fp16`).
    pub vector_format: VectorQuantFormat,
    /// Embedding dimensionality (`> 0`).
    pub vector_dim: u32,
    /// Positive dequantization scale (`1.0` for FP16).
    pub vector_scale: f32,
    /// Quantized embedding bytes (`dim` bytes for INT8, `dim * 2` bytes for FP16).
    pub vector_blob: Vec<u8>,
    /// Optional aesthetic quality score.
    pub aesthetic_score: Option<f32>,
    /// Update timestamp in epoch milliseconds.
    pub updated_at_epoch_ms: i64,
}

/// Transcript segment inserted into `media_transcripts` (auto-indexed by FTS5 triggers).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranscriptSegmentRecord {
    /// Owning project identifier.
    pub project_id: String,
    /// Media clip identifier.
    pub media_id: String,
    /// Segment start time in milliseconds.
    pub start_ms: u64,
    /// Segment end time in milliseconds (`>= start_ms`).
    pub end_ms: u64,
    /// Optional diarized speaker label.
    pub speaker_label: Option<String>,
    /// BCP-47 language tag (e.g. `"en"`, `"hi"`, `"und"`).
    pub language_tag: String,
    /// Transcript text content.
    pub text_content: String,
    /// Update timestamp in epoch milliseconds.
    pub updated_at_epoch_ms: i64,
}

/// Content-addressed R8 alpha strip persisted in `mask_alpha_cache`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlphaStripCacheRecord {
    /// Lowercase 64-char SHA-256 hex key.
    pub strip_sha256: String,
    /// Media clip identifier.
    pub media_id: String,
    /// Frame index within the clip.
    pub frame_index: u32,
    /// Frame width in pixels.
    pub width: u32,
    /// Frame height in pixels.
    pub height: u32,
    /// Optional relative spill path for strips larger than [`MAX_INLINE_ALPHA_BYTES`].
    pub blob_path: Option<String>,
    /// Inline R8 alpha payload (`width * height` bytes when inline).
    pub alpha_blob: Option<Vec<u8>>,
    /// Creation timestamp in epoch milliseconds.
    pub created_at_ms: i64,
}

/// Sanitize arbitrary user search text into a safe FTS5 `MATCH` expression.
pub fn sanitize_fts5_query(raw: &str) -> StorageResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_SEARCH_QUERY_BYTES {
        return Err(StorageError::InvalidInput(
            "search query must be 1..=512 bytes".to_string(),
        ));
    }
    if trimmed.bytes().any(|b| b < 0x20 || b == 0x7f) {
        return Err(StorageError::InvalidInput(
            "search query contains control characters".to_string(),
        ));
    }
    let tokens: Vec<String> = trimmed
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|tok| !tok.is_empty())
        .take(32)
        .map(|tok| format!("\"{tok}\""))
        .collect();
    if tokens.is_empty() {
        return Err(StorageError::InvalidInput(
            "search query contains no searchable terms".to_string(),
        ));
    }
    Ok(tokens.join(" OR "))
}

impl ProjectStore {
    /// Insert or update a quantized keyframe embedding in SQLite Schema v3.
    pub fn upsert_keyframe_embedding(
        &mut self,
        record: &KeyframeEmbeddingRecord,
    ) -> StorageResult<()> {
        validate_id("project_id", &record.project_id)?;
        validate_id("media_id", &record.media_id)?;
        validate_id("model_id", &record.model_id)?;
        if record.vector_dim == 0
            || !record.vector_scale.is_finite()
            || record.vector_scale <= 0.0
        {
            return Err(StorageError::InvalidInput(
                "vector_dim and vector_scale must be positive and finite".to_string(),
            ));
        }
        let expected_len = match record.vector_format {
            VectorQuantFormat::Int8 => record.vector_dim as usize,
            VectorQuantFormat::Fp16 => (record.vector_dim as usize).saturating_mul(2),
        };
        if record.vector_blob.len() != expected_len {
            return Err(StorageError::InvalidInput(format!(
                "vector_blob length {} does not match expected {expected_len}",
                record.vector_blob.len()
            )));
        }
        let tx = self.conn.transaction()?;
        tx.execute(
            r#"
            INSERT INTO keyframe_embeddings (
                project_id, media_id, scene_cut_index, timestamp_ms, duration_ms,
                model_id, vector_format, vector_dim, vector_scale, vector_blob,
                aesthetic_score, updated_at_epoch_ms
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
            ON CONFLICT(project_id, media_id, scene_cut_index, model_id) DO UPDATE SET
                timestamp_ms = excluded.timestamp_ms,
                duration_ms = excluded.duration_ms,
                vector_format = excluded.vector_format,
                vector_dim = excluded.vector_dim,
                vector_scale = excluded.vector_scale,
                vector_blob = excluded.vector_blob,
                aesthetic_score = excluded.aesthetic_score,
                updated_at_epoch_ms = excluded.updated_at_epoch_ms
            "#,
            params![
                record.project_id,
                record.media_id,
                record.scene_cut_index,
                i64::try_from(record.timestamp_ms).map_err(|_| StorageError::InvalidInput("timestamp_ms exceeds i64::MAX".into()))?,
                i64::try_from(record.duration_ms).map_err(|_| StorageError::InvalidInput("duration_ms exceeds i64::MAX".into()))?,
                record.model_id,
                record.vector_format.as_str(),
                record.vector_dim,
                f64::from(record.vector_scale),
                record.vector_blob,
                record.aesthetic_score.map(f64::from),
                record.updated_at_epoch_ms,
            ],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Insert a transcript segment into `media_transcripts` (automatically synced to FTS5).
    pub fn upsert_transcript_segment(
        &mut self,
        record: &TranscriptSegmentRecord,
    ) -> StorageResult<i64> {
        validate_id("project_id", &record.project_id)?;
        validate_id("media_id", &record.media_id)?;
        if record.end_ms < record.start_ms || record.text_content.trim().is_empty() {
            return Err(StorageError::InvalidInput(
                "transcript requires end_ms >= start_ms and non-empty text".to_string(),
            ));
        }
        let tx = self.conn.transaction()?;
        tx.execute(
            r#"
            INSERT INTO media_transcripts (
                project_id, media_id, start_ms, end_ms, speaker_label,
                language_tag, text_content, updated_at_epoch_ms
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
            "#,
            params![
                record.project_id,
                record.media_id,
                i64::try_from(record.start_ms).map_err(|_| StorageError::InvalidInput("start_ms exceeds i64::MAX".into()))?,
                i64::try_from(record.end_ms).map_err(|_| StorageError::InvalidInput("end_ms exceeds i64::MAX".into()))?,
                record.speaker_label,
                record.language_tag,
                record.text_content,
                record.updated_at_epoch_ms,
            ],
        )?;
        let id = tx.last_insert_rowid();
        tx.commit()?;
        Ok(id)
    }

    /// Execute Hybrid Reciprocal Rank Fusion across visual embeddings and FTS5 transcripts.
    pub fn search_media_hybrid_rrf(
        &self,
        project_id: &str,
        model_id: &str,
        query_text: Option<&str>,
        query_embedding_f32: Option<&[f32]>,
        config: &HybridRrfConfig,
    ) -> StorageResult<(Vec<HybridRrfHit>, usize)> {
        validate_id("project_id", project_id)?;
        validate_id("model_id", model_id)?;
        if config.top_k == 0 || config.top_k > 50 {
            return Err(StorageError::InvalidInput("top_k must be in 1..=50".to_string()));
        }
        if query_text.is_none() && query_embedding_f32.is_none() {
            return Err(StorageError::InvalidInput(
                "at least one of query_text or query_embedding_f32 is required".to_string(),
            ));
        }

        let mut visual_hits = Vec::new();
        let mut scanned = 0usize;
        if let Some(q_vec) = query_embedding_f32 {
            let q_int8 = quantize_l2_int8(q_vec)?;
            let norm_sq: f64 = q_vec.iter().map(|&v| f64::from(v) * f64::from(v)).sum();
            let inv_norm = (1.0 / norm_sq.sqrt()) as f32;
            let q_l2: Vec<f32> = q_vec.iter().map(|&v| v * inv_norm).collect();
            let mut stmt = self.conn.prepare(
                r#"
                SELECT media_id, scene_cut_index, timestamp_ms, duration_ms,
                       vector_format, vector_scale, vector_blob
                FROM keyframe_embeddings
                WHERE project_id = ?1 AND model_id = ?2 AND vector_dim = ?3
                "#,
            )?;
            let q_dim = u32::try_from(q_vec.len()).map_err(|_| StorageError::InvalidInput("query vector dim overflow".to_owned()))?;
            let rows = stmt.query_map(params![project_id, model_id, q_dim], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, u32>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, f64>(5)?,
                    row.get::<_, Vec<u8>>(6)?,
                ))
            })?;
            for row in rows {
                let (media_id, scene_cut_index, ts, dur, fmt, scale, blob) = row?;
                scanned += 1;
                let sim = match fmt.as_str() {
                    "int8" => dot_int8_normalized(&q_int8.bytes, q_int8.scale, &blob, scale as f32),
                    "fp16" => dot_fp16_normalized(&q_l2, &blob),
                    _ => continue,
                };
                visual_hits.push(VisualRankEntry {
                    media_id,
                    scene_cut_index,
                    timestamp_ms: ts.max(0) as u64,
                    duration_ms: dur.max(0) as u64,
                    cosine_similarity: sim,
                });
            }
        }

        let mut transcript_hits = Vec::new();
        if let Some(raw_q) = query_text {
            let fts_match = sanitize_fts5_query(raw_q)?;
            let limit = i64::try_from((config.top_k.saturating_mul(4)).max(200))
                .map_err(|_| StorageError::InvalidInput("top_k limit overflow".to_string()))?;
            let mut stmt = self.conn.prepare(
                r#"
                SELECT t.media_id, t.start_ms, t.end_ms, t.text_content,
                       bm25(media_transcripts_fts) AS bm25_score
                FROM media_transcripts_fts f
                JOIN media_transcripts t ON t.segment_id = f.rowid
                WHERE media_transcripts_fts MATCH ?1 AND t.project_id = ?2
                ORDER BY bm25_score ASC
                LIMIT ?3
                "#,
            )?;
            let rows = stmt.query_map(params![fts_match, project_id, limit], |row| {
                Ok(TranscriptRankEntry {
                    media_id: row.get(0)?,
                    start_ms: row.get::<_, i64>(1)?.max(0) as u64,
                    end_ms: row.get::<_, i64>(2)?.max(0) as u64,
                    snippet: row.get(3)?,
                    bm25_score: row.get(4)?,
                })
            })?;
            for row in rows {
                transcript_hits.push(row?);
            }
        }

        let fused = fuse_hybrid_rrf(&visual_hits, &transcript_hits, config)?;
        Ok((fused, scanned))
    }

    /// Persist an immutable SHA-256 keyed R8 alpha strip in `mask_alpha_cache`.
    pub fn upsert_mask_alpha_strip(&mut self, record: &AlphaStripCacheRecord) -> StorageResult<()> {
        validate_sha256_hex(&record.strip_sha256)?;
        validate_id("media_id", &record.media_id)?;
        if record.width == 0 || record.height == 0 {
            return Err(StorageError::InvalidInput(
                "alpha strip dimensions must be positive".to_string(),
            ));
        }
        let expected_bytes = (record.width as usize)
            .checked_mul(record.height as usize)
            .ok_or_else(|| StorageError::InvalidInput("alpha strip size overflow".to_string()))?;
        let byte_len_i64 = i64::try_from(expected_bytes)
            .map_err(|_| StorageError::InvalidInput("alpha strip exceeds i64".to_string()))?;
        if let Some(ref p) = record.blob_path {
            let pt = p.trim();
            let pl = pt.to_ascii_lowercase();
            if pt.is_empty() || pt.bytes().any(|b| b < 0x20 || b == 0x7f) || pt.contains("..") || pl.contains("%2e") || pl.contains("%2f") || pl.contains("%5c") || pt.starts_with('/') || pt.starts_with('\\') || (pt.len() >= 2 && pt.as_bytes()[1] == b':') {
                return Err(StorageError::InvalidInput("unsafe blob_path rejected".to_string()));
            }
        }
        if let Some(ref blob) = record.alpha_blob {
            if blob.len() != expected_bytes || blob.len() > MAX_INLINE_ALPHA_BYTES {
                return Err(StorageError::InvalidInput("invalid or oversized inline alpha_blob".to_string()));
            }
        } else if record.blob_path.is_none() {
            return Err(StorageError::InvalidInput("either alpha_blob or blob_path must be provided".to_string()));
        }
        let tx = self.conn.transaction()?;
        tx.execute(
            r#"
            INSERT INTO mask_alpha_cache (
                strip_sha256, media_id, frame_index, width, height,
                encoding, byte_len, blob_path, alpha_blob, created_at_ms
            ) VALUES (?1, ?2, ?3, ?4, ?5, 'r8_raw', ?6, ?7, ?8, ?9)
            ON CONFLICT(strip_sha256) DO NOTHING
            "#,
            params![
                record.strip_sha256.to_ascii_lowercase(),
                record.media_id,
                record.frame_index,
                record.width,
                record.height,
                byte_len_i64,
                record.blob_path,
                record.alpha_blob,
                record.created_at_ms,
            ],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Retrieve a content-addressed R8 alpha strip by its 64-char SHA-256 hex digest.
    pub fn get_mask_alpha_strip(
        &self,
        strip_sha256: &str,
    ) -> StorageResult<Option<AlphaStripCacheRecord>> {
        validate_sha256_hex(strip_sha256)?;
        let key = strip_sha256.to_ascii_lowercase();
        let row = self
            .conn
            .query_row(
                r#"
                SELECT strip_sha256, media_id, frame_index, width, height,
                       blob_path, alpha_blob, created_at_ms
                FROM mask_alpha_cache
                WHERE strip_sha256 = ?1
                "#,
                params![key],
                |r| {
                    Ok(AlphaStripCacheRecord {
                        strip_sha256: r.get(0)?,
                        media_id: r.get(1)?,
                        frame_index: r.get(2)?,
                        width: r.get(3)?,
                        height: r.get(4)?,
                        blob_path: r.get(5)?,
                        alpha_blob: r.get(6)?,
                        created_at_ms: r.get(7)?,
                    })
                },
            )
            .optional()?;
        Ok(row)
    }
}

fn validate_id(field: &str, val: &str) -> StorageResult<()> {
    if val.trim().is_empty()
        || val.len() > 128
        || val.bytes().any(|b| b < 0x20 || b == 0x7f)
    {
        return Err(StorageError::InvalidInput(format!(
            "{field} must be 1..=128 printable bytes"
        )));
    }
    Ok(())
}

fn validate_sha256_hex(hex: &str) -> StorageResult<()> {
    if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(StorageError::InvalidInput(
            "strip_sha256 must be a 64-character ASCII hex digest".to_string(),
        ));
    }
    Ok(())
}
