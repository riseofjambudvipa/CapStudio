// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_ai_offline::dtw_align::dtw_align_tokens;
use capstudio_ai_offline::nextgen_vision_onnx::{NextGenVisionAdapterConfig, NextGenVisionModelKind};
use capstudio_ai_offline::subtitles::{parse_ass, parse_srt};
use capstudio_ai_offline::tts_g2p_lipsync::generate_viseme_track_60fps;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn viseme_track_enforces_duration_cap_and_accepts_valid_input() {
    let phonemes = vec!["a".to_string(), "m".to_string()];
    let ok = generate_viseme_track_60fps(&phonemes, 500);
    assert!(ok.is_ok(), "valid viseme duration should succeed");
    assert!(!ok.unwrap_or_default().is_empty());

    let overflow = generate_viseme_track_60fps(&phonemes, u64::MAX);
    assert!(overflow.is_err(), "extreme duration must fail closed without OOM");

    let over_cap = generate_viseme_track_60fps(&phonemes, 600_001);
    assert!(over_cap.is_err(), "duration above 600_000 ms cap must be rejected");
}

#[test]
fn subtitle_parsers_reject_timestamp_overflow_and_parse_valid_cues() {
    let valid_srt = "1\n00:00:01,000 --> 00:00:02,500\nHello\n";
    let parsed = parse_srt(valid_srt);
    assert!(parsed.is_ok(), "valid SRT should parse");

    let bad_srt = "1\n99999999999999999:00:00,000 --> 99999999999999999:00:01,000\nBoom\n";
    assert!(parse_srt(bad_srt).is_err(), "overflowing SRT hours must return Err");

    let bad_ass = "[Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\nDialogue: 0,99999999999999999:00:00.00,99999999999999999:00:01.00,Default,,0,0,0,,Boom\n";
    assert!(parse_ass(bad_ass).is_err(), "overflowing ASS hours must return Err");
}

#[test]
fn vision_onnx_requires_sha256_when_model_path_is_set() {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = std::env::temp_dir().join(format!("capstudio_vision_onnx_test_{ts}.onnx"));
    assert!(fs::write(&tmp, b"dummy_onnx_bytes").is_ok());

    let mut cfg = NextGenVisionAdapterConfig::for_kind(NextGenVisionModelKind::Siglip2BaseInt8);
    cfg.model_path = Some(tmp.clone());
    cfg.expected_sha256_hex = None;
    let err = cfg.validate_for(NextGenVisionModelKind::Siglip2BaseInt8);
    assert!(err.is_err(), "model_path without expected_sha256_hex must fail closed");

    let _ = fs::remove_file(&tmp);
}

#[test]
fn dtw_align_rejects_oversized_dp_table_and_accepts_valid_matrix() {
    let attn = vec![0.9_f32, 0.1, 0.1, 0.9];
    let words = vec!["hello".to_string(), "world".to_string()];
    let ok = dtw_align_tokens(&attn, 2, 2, 20.0, &words);
    assert!(ok.is_ok(), "small valid DTW alignment should succeed");

    let err = dtw_align_tokens(&[], usize::MAX, 2, 20.0, &words);
    assert!(err.is_err(), "overflowing DP dimensions must return Err");
}
