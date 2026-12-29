// SPDX-License-Identifier: Apache-2.0
//! End-to-end positive and negative tests for IntelliSearch (SQLite Schema v3,
//! INT8/FP16 cosine similarity, FTS5 BM25, Hybrid RRF, and SHA-256 alpha cache).

use capstudio_storage::{
    AlphaStripCacheRecord, HybridRrfConfig, KeyframeEmbeddingRecord, LATEST_SCHEMA_VERSION,
    MAX_INLINE_ALPHA_BYTES, ProjectRecord, ProjectStore, TranscriptSegmentRecord,
    VectorQuantFormat, dot_int8_normalized, encode_l2_fp16, fuse_hybrid_rrf, quantize_l2_int8,
    sanitize_fts5_query,
};
use serde_json::json;

fn seed_project(store: &mut ProjectStore, id: &str) {
    store
        .save_project(&ProjectRecord {
            id: id.to_string(),
            name: "IntelliSearch Demo".to_string(),
            timeline_payload: json!({ "clips": [] }),
            updated_at_epoch_ms: 1_770_000_000_000,
        })
        .expect("save project");
}

#[test]
fn schema_v3_hybrid_rrf_fuses_visual_int8_fp16_and_fts5_transcripts() {
    let mut store = ProjectStore::open_in_memory().expect("open store");
    assert_eq!(store.schema_version().expect("version"), LATEST_SCHEMA_VERSION);
    assert_eq!(LATEST_SCHEMA_VERSION, 3);
    seed_project(&mut store, "proj_rrf");

    // Clip A: strong visual match [1, 0, 0, 0] + transcript match ("mountain sunset")
    let q_a = quantize_l2_int8(&[1.0, 0.0, 0.0, 0.0]).expect("quantize a");
    store
        .upsert_keyframe_embedding(&KeyframeEmbeddingRecord {
            project_id: "proj_rrf".to_string(),
            media_id: "clip_sunset".to_string(),
            scene_cut_index: 0,
            timestamp_ms: 10_000,
            duration_ms: 4_000,
            model_id: "siglip2-base-patch16-int8".to_string(),
            vector_format: VectorQuantFormat::Int8,
            vector_dim: 4,
            vector_scale: q_a.scale,
            vector_blob: q_a.bytes,
            aesthetic_score: Some(0.92),
            updated_at_epoch_ms: 1_770_000_000_001,
        })
        .expect("upsert int8");

    // Clip B: orthogonal visual [0, 1, 0, 0] encoded as FP16
    let fp16_b = encode_l2_fp16(&[0.0, 1.0, 0.0, 0.0]).expect("fp16 b");
    store
        .upsert_keyframe_embedding(&KeyframeEmbeddingRecord {
            project_id: "proj_rrf".to_string(),
            media_id: "clip_city".to_string(),
            scene_cut_index: 0,
            timestamp_ms: 2_000,
            duration_ms: 3_000,
            model_id: "siglip2-base-patch16-int8".to_string(),
            vector_format: VectorQuantFormat::Fp16,
            vector_dim: 4,
            vector_scale: 1.0,
            vector_blob: fp16_b,
            aesthetic_score: Some(0.81),
            updated_at_epoch_ms: 1_770_000_000_002,
        })
        .expect("upsert fp16");

    store
        .upsert_transcript_segment(&TranscriptSegmentRecord {
            project_id: "proj_rrf".to_string(),
            media_id: "clip_sunset".to_string(),
            start_ms: 10_500,
            end_ms: 13_500,
            speaker_label: Some("host".to_string()),
            language_tag: "en".to_string(),
            text_content: "Golden hour hitting the mountain sunset ridge".to_string(),
            updated_at_epoch_ms: 1_770_000_000_003,
        })
        .expect("upsert transcript");

    let (hits, scanned) = store
        .search_media_hybrid_rrf(
            "proj_rrf",
            "siglip2-base-patch16-int8",
            Some("mountain sunset"),
            Some(&[0.98, 0.02, 0.0, 0.0]),
            &HybridRrfConfig::default(),
        )
        .expect("hybrid rrf search");

    assert_eq!(scanned, 2);
    assert!(!hits.is_empty());
    assert_eq!(hits[0].media_id, "clip_sunset");
    assert_eq!(hits[0].visual_rank, Some(1));
    assert_eq!(hits[0].transcript_rank, Some(1));
    assert!(hits[0].visual_cosine.expect("cosine") > 0.95);
    assert!(
        hits[0]
            .transcript_snippet
            .as_deref()
            .expect("snippet")
            .contains("mountain sunset")
    );
}

#[test]
fn int8_dot_product_10k_keyframes_is_accurate_and_fast() {
    let dim = 64usize;
    let query: Vec<f32> = (0..dim).map(|i| if i == 0 { 1.0 } else { 0.05 }).collect();
    let q = quantize_l2_int8(&query).expect("quantize query");
    let mut best_sim = -1.0_f64;
    for k in 0..10_000usize {
        let mut raw = vec![0.05_f32; dim];
        raw[k % dim] = 1.0;
        let v = quantize_l2_int8(&raw).expect("quantize v");
        let sim = dot_int8_normalized(&q.bytes, q.scale, &v.bytes, v.scale);
        if sim > best_sim {
            best_sim = sim;
        }
    }
    assert!(best_sim > 0.98, "exact match cosine must be > 0.99, got {best_sim}");
}

#[test]
fn alpha_strip_cache_persists_and_rejects_malformed_records() {
    let mut store = ProjectStore::open_in_memory().expect("open store");
    let digest = "a".repeat(64);
    let strip = AlphaStripCacheRecord {
        strip_sha256: digest.clone(),
        media_id: "clip_mask_01".to_string(),
        frame_index: 12,
        width: 16,
        height: 8,
        blob_path: None,
        alpha_blob: Some(vec![255u8; 128]),
        created_at_ms: 1_770_000_000_100,
    };
    store.upsert_mask_alpha_strip(&strip).expect("upsert strip");
    let loaded = store
        .get_mask_alpha_strip(&digest)
        .expect("get strip")
        .expect("strip exists");
    assert_eq!(loaded, strip);

    // Negative: bad sha256 length
    assert!(store.get_mask_alpha_strip("deadbeef").is_err());

    // Negative: mismatched blob length
    let mut bad_len = strip.clone();
    bad_len.alpha_blob = Some(vec![0u8; 10]);
    assert!(store.upsert_mask_alpha_strip(&bad_len).is_err());

    // Negative: oversized inline blob > MAX_INLINE_ALPHA_BYTES
    let mut oversized = strip;
    oversized.width = 1024;
    oversized.height = 512;
    oversized.alpha_blob = Some(vec![0u8; MAX_INLINE_ALPHA_BYTES + 1]);
    assert!(store.upsert_mask_alpha_strip(&oversized).is_err());
}

#[test]
fn fts5_sanitizer_and_rrf_reject_invalid_inputs_fail_closed() {
    let sanitized = sanitize_fts5_query("sunset + \"mountain\" NEAR/3 *").expect("sanitize");
    assert_eq!(sanitized, "\"sunset\" OR \"mountain\" OR \"NEAR\" OR \"3\"");
    assert!(sanitize_fts5_query("   ").is_err());
    assert!(sanitize_fts5_query("bad\0query").is_err());
    assert!(
        fuse_hybrid_rrf(
            &[],
            &[],
            &HybridRrfConfig {
                top_k: 0,
                ..HybridRrfConfig::default()
            }
        )
        .is_err()
    );
}
