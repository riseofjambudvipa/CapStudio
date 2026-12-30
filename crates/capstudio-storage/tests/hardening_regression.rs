// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_storage::{
    HybridRrfConfig, KeyframeEmbeddingRecord, ProjectStore, TranscriptSegmentRecord,
    VectorQuantFormat, quantize_l2_int8,
};

#[test]
fn media_index_rejects_u64_timestamp_overflow_and_invalid_top_k_early() {
    let mut db = ProjectStore::open_in_memory().expect("in-memory db");
    let q = quantize_l2_int8(&[1.0_f32, 0.0, 0.0, 0.0]).expect("quantize");

    let bad_kf = KeyframeEmbeddingRecord {
        project_id: "proj_1".to_owned(),
        media_id: "clip_1".to_owned(),
        scene_cut_index: 0,
        timestamp_ms: u64::MAX,
        duration_ms: 1_000,
        model_id: "siglip2".to_owned(),
        vector_format: VectorQuantFormat::Int8,
        vector_dim: 4,
        vector_scale: q.scale,
        vector_blob: q.bytes.clone(),
        aesthetic_score: Some(0.8),
        updated_at_epoch_ms: 1,
    };
    assert!(db.upsert_keyframe_embedding(&bad_kf).is_err());

    let bad_tr = TranscriptSegmentRecord {
        project_id: "proj_1".to_owned(),
        media_id: "clip_1".to_owned(),
        start_ms: u64::MAX,
        end_ms: u64::MAX,
        speaker_label: None,
        language_tag: "en".to_owned(),
        text_content: "hello".to_owned(),
        updated_at_epoch_ms: 1,
    };
    assert!(db.upsert_transcript_segment(&bad_tr).is_err());

    let bad_cfg = HybridRrfConfig {
        top_k: 0,
        ..HybridRrfConfig::default()
    };
    let res = db.search_media_hybrid_rrf("proj_1", "siglip2", Some("hello"), None, &bad_cfg);
    assert!(res.is_err(), "top_k = 0 must be rejected before scanning");

    let ok_cfg = HybridRrfConfig {
        top_k: 5,
        ..HybridRrfConfig::default()
    };
    let ok = db.search_media_hybrid_rrf("proj_1", "siglip2", Some("hello"), None, &ok_cfg);
    assert!(ok.is_ok(), "valid top_k query should succeed");
}
