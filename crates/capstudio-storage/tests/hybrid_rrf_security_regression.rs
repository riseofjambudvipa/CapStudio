// SPDX-License-Identifier: Apache-2.0
//! Security regression tests for Hybrid RRF NaN ranking, INT8 accumulator overflow, and SQLite media index bounds.

use capstudio_storage::{
    AlphaStripCacheRecord, HybridRrfConfig, ProjectRecord, ProjectStore, TranscriptRankEntry,
    VisualRankEntry, dot_int8_normalized, fuse_hybrid_rrf,
};
use serde_json::json;

#[test]
fn hybrid_rrf_filters_nan_and_prevents_int8_overflow() {
    let visual = vec![
        VisualRankEntry {
            media_id: "corrupt_nan".to_string(),
            scene_cut_index: 0,
            timestamp_ms: 1000,
            duration_ms: 1000,
            cosine_similarity: f64::NAN,
        },
        VisualRankEntry {
            media_id: "valid_match".to_string(),
            scene_cut_index: 1,
            timestamp_ms: 2000,
            duration_ms: 1000,
            cosine_similarity: 0.92,
        },
    ];
    let transcripts = vec![TranscriptRankEntry {
        media_id: "corrupt_bm25".to_string(),
        start_ms: 500,
        end_ms: 1500,
        snippet: "bad".to_string(),
        bm25_score: f64::NEG_INFINITY,
    }];
    let fused = fuse_hybrid_rrf(&visual, &transcripts, &HybridRrfConfig::default()).expect("fuse");
    assert_eq!(fused.len(), 1);
    assert_eq!(fused[0].media_id, "valid_match");

    // Non-finite scale must return 0.0 instead of NaN.
    assert_eq!(dot_int8_normalized(&[127, 127, 127, 127], f32::INFINITY, &[127, 127, 127, 127], 1.0), 0.0);
    // Large vector beyond i32::MAX / 16384 (~524_284 elements) must not panic or wrap.
    let big = vec![128_u8; 600_000];
    let sim = dot_int8_normalized(&big, 1e-6, &big, 1e-6);
    assert!(sim.is_finite() && sim > 0.0);
}

#[test]
fn media_index_rejects_top_k_wraparound_and_unsafe_blob_paths() {
    let mut store = ProjectStore::open_in_memory().expect("open in memory");
    store
        .save_project(&ProjectRecord {
            id: "proj_sec".to_string(),
            name: "Security Test".to_string(),
            timeline_payload: json!({}),
            updated_at_epoch_ms: 1_760_000_000_000,
        })
        .expect("save project");

    // Negative test: usize::MAX top_k must be rejected before SQL LIMIT -1.
    let bad_cfg = HybridRrfConfig {
        top_k: usize::MAX,
        ..HybridRrfConfig::default()
    };
    assert!(store.search_media_hybrid_rrf("proj_sec", "siglip2", Some("sunset"), None, &bad_cfg).is_err());

    // Negative tests: traversal, absolute, Windows drive, and NUL blob_paths rejected.
    let sha = "a".repeat(64);
    for bad_path in ["../escape.r8", "/etc/passwd", r"\windows\system32", "C:\\evil.r8", "ok\0bad.r8"] {
        let rec = AlphaStripCacheRecord {
            strip_sha256: sha.clone(),
            media_id: "clip_1".to_string(),
            frame_index: 0,
            width: 16,
            height: 16,
            blob_path: Some(bad_path.to_string()),
            alpha_blob: None,
            created_at_ms: 1_760_000_000_000,
        };
        assert!(store.upsert_mask_alpha_strip(&rec).is_err(), "must reject {bad_path:?}");
    }

    // Positive test: safe relative blob_path succeeds.
    let ok_rec = AlphaStripCacheRecord {
        strip_sha256: sha,
        media_id: "clip_1".to_string(),
        frame_index: 0,
        width: 16,
        height: 16,
        blob_path: Some("cache/alpha/strip_0001.r8".to_string()),
        alpha_blob: None,
        created_at_ms: 1_760_000_000_000,
    };
    assert!(store.upsert_mask_alpha_strip(&ok_rec).is_ok());
}
