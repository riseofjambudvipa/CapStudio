// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_ai_offline::error::OfflineAiError;
use capstudio_ai_offline::realtime_diarized_transcript::{
    REALTIME_DIARIZED_MAX_RAM_MIB, RealtimeDiarizedIndexRequest, evaluate_realtime_diarized_index,
    validate_realtime_diarized_firewall,
};

#[test]
fn positive_sub_200ms_diarized_index_emits_fts_segments_and_webvtt() {
    let req = RealtimeDiarizedIndexRequest {
        chunk_ms: 80,
        chunk_count: 8,
        max_speakers: 3,
        language_tag: "hi".to_owned(),
        speech_activity_ratio: 0.75,
        ..RealtimeDiarizedIndexRequest::default()
    };
    let report = evaluate_realtime_diarized_index(&req).expect("valid diarized stream");
    assert!(report.ram_within_mobile_cap);
    assert!(report.meets_sub_200ms_sla);
    assert!(report.peak_latency_ms < 200);
    assert_eq!(report.detected_speakers, 3);
    assert_eq!(report.segments.len(), 6);
    assert!(!report.is_zero_lsb_bypass);
    assert!(report.indexed_token_count > 0);
    assert!(report.webvtt_preview.contains("[S1]"));
    assert!(report.webvtt_preview.contains("[S3]"));
}

#[test]
fn exact_zero_lsb_bypass_on_flag_or_silence() {
    let by_flag = RealtimeDiarizedIndexRequest {
        bypass: true,
        ..RealtimeDiarizedIndexRequest::default()
    };
    let r1 = evaluate_realtime_diarized_index(&by_flag).expect("bypass flag");
    assert!(r1.is_zero_lsb_bypass);
    assert!(r1.segments.is_empty());
    assert_eq!(r1.indexed_token_count, 0);

    let by_silence = RealtimeDiarizedIndexRequest {
        speech_activity_ratio: 0.0,
        ..RealtimeDiarizedIndexRequest::default()
    };
    let r2 = evaluate_realtime_diarized_index(&by_silence).expect("silence bypass");
    assert!(r2.is_zero_lsb_bypass);
    assert!(r2.segments.is_empty());
}

#[test]
fn negative_firewall_blocks_noncommercial_homoglyphs_ram_and_latency_sla() {
    assert!(matches!(
        validate_realtime_diarized_firewall("voxtral-nc-4b", "Apache-2.0", 96),
        Err(OfflineAiError::DisallowedLicense { .. })
    ));
    assert!(matches!(
        validate_realtime_diarized_firewall("mmaudio-v2-large", "MIT", 96),
        Err(OfflineAiError::DisallowedLicense { .. })
    ));
    assert!(matches!(
        validate_realtime_diarized_firewall("voxtral-mini-4b-realtime-int8", "CC-BY-NC-4.0", 96),
        Err(OfflineAiError::DisallowedLicense { .. })
    ));
    // Cyrillic 'о' homoglyph
    assert!(matches!(
        validate_realtime_diarized_firewall("v\u{043e}xtral-mini-4b-realtime-int8", "Apache-2.0", 96),
        Err(OfflineAiError::DisallowedLicense { .. })
    ));
    // RAM ceiling exceeded
    assert!(matches!(
        validate_realtime_diarized_firewall(
            "voxtral-mini-4b-realtime-int8",
            "Apache-2.0",
            REALTIME_DIARIZED_MAX_RAM_MIB + 1
        ),
        Err(OfflineAiError::MemoryBudgetExceeded { .. })
    ));
    // Chunk > 160ms violates <200ms SLA
    let slow = RealtimeDiarizedIndexRequest {
        chunk_ms: 190,
        ..RealtimeDiarizedIndexRequest::default()
    };
    assert!(matches!(
        evaluate_realtime_diarized_index(&slow),
        Err(OfflineAiError::InvalidArgument(_))
    ));
}
