// SPDX-License-Identifier: Apache-2.0

use capstudio_ai_offline::asr_router::validate_asr_license_and_model_id;
use capstudio_ai_offline::stt_diarization::{
    AhcDiarizationConfig, SpeakerEmbeddingSegment, cluster_speaker_embeddings_ahc,
};

#[test]
fn asr_firewall_allows_commercial_safe_and_blocks_concatenated_mms_ids() {
    assert!(validate_asr_license_and_model_id("openai/whisper-large-v3-turbo", "MIT").is_ok());
    assert!(validate_asr_license_and_model_id("mistralai/voxtral-mini-4b-realtime", "Apache-2.0").is_ok());

    assert!(validate_asr_license_and_model_id("facebook/mms300m", "MIT").is_err());
    assert!(validate_asr_license_and_model_id("meta-mms1b-all", "Apache-2.0").is_err());
    assert!(validate_asr_license_and_model_id("custom/fbmms", "MIT").is_err());
}

#[test]
fn ahc_diarization_rejects_segments_above_safety_cap() {
    let cfg = AhcDiarizationConfig {
        expected_dim: 2,
        cosine_distance_threshold: 0.4,
        min_speakers: 1,
        max_speakers: Some(4),
    };
    let ok = vec![SpeakerEmbeddingSegment {
        start_ms: 0,
        end_ms: 500,
        embedding: vec![1.0, 0.0],
    }];
    assert!(cluster_speaker_embeddings_ahc(&ok, &cfg).is_ok());

    let too_many: Vec<SpeakerEmbeddingSegment> = (0..2_050)
        .map(|i| SpeakerEmbeddingSegment {
            start_ms: i as u64 * 100,
            end_ms: (i as u64 + 1) * 100,
            embedding: vec![1.0, 0.0],
        })
        .collect();
    assert!(cluster_speaker_embeddings_ahc(&too_many, &cfg).is_err());
}
