// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Positive and negative security regression tests for `capstudio-audio`
//! JSON parser resource limits and multicam audio sync OOM/overflow guards.

use capstudio_audio::multicam_sync::{
    MulticamSyncConfig, MulticamSyncRequest, MulticamSyncStatus, sync_multicam_audio,
    sync_multicam_audio_json,
};

#[test]
fn positive_multicam_sync_json_handles_valid_payload() {
    let payload = r#"{"reference":[0.0,0.1,0.2],"target":[0.0,0.1,0.2],"sample_rate":48000}"#;
    let out = sync_multicam_audio_json(payload).expect("valid small payload should parse");
    assert!(out.contains("\"accepted\":false"));
}

#[test]
fn negative_multicam_sync_json_rejects_oversized_payload() {
    let huge = format!("{{\"reference\":[{}],\"target\":[0]}}", "0,".repeat(2_200_000));
    let err = sync_multicam_audio_json(&huge)
        .expect_err("oversized JSON payload (>4 MiB) must be rejected before allocation");
    assert!(err.to_string().contains("exceeds"));
}

#[test]
fn negative_multicam_sync_json_rejects_excessive_array_elements() {
    // 262,145 tiny elements ("0," * 262145 = ~524 KB < 4 MiB, but exceeds MAX_COLLECTION_LEN).
    let mut elems = String::with_capacity(262_150 * 2);
    for i in 0..262_146 {
        if i > 0 {
            elems.push(',');
        }
        elems.push('0');
    }
    let payload = format!("{{\"reference\":[{elems}],\"target\":[0]}}");
    let err = sync_multicam_audio_json(&payload)
        .expect_err("array exceeding MAX_COLLECTION_LEN must be rejected");
    assert!(err.to_string().contains("exceeds maximum"));
}

#[test]
fn negative_multicam_sync_rejects_excessive_sample_count() {
    let req = MulticamSyncRequest {
        reference: vec![0.0_f32; 48_000 * 60 + 1],
        target: vec![0.0_f32; 512],
        config: MulticamSyncConfig::default(),
    };
    let err = sync_multicam_audio(&req)
        .expect_err("sample count above 60s @ 48 kHz cap must be rejected");
    assert!(err.to_string().contains("exceeds"));
}

#[test]
fn positive_multicam_sync_returns_insufficient_audio_for_short_clips() {
    let req = MulticamSyncRequest {
        reference: vec![0.1_f32; 32],
        target: vec![0.1_f32; 32],
        config: MulticamSyncConfig::default(),
    };
    let rep = sync_multicam_audio(&req).expect("short clip should return status without error");
    assert_eq!(rep.status, MulticamSyncStatus::InsufficientAudio);
}
