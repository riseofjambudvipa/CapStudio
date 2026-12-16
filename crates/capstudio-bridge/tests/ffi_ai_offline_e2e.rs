// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Live E2E positive and negative tests for Milestone 15.6 on-device AI C-ABI FFI exports.

use std::ffi::{CStr, CString, c_char};
use std::ptr;

use capstudio_bridge::ffi_abi::capstudio_string_free;
use capstudio_bridge::ffi_ai_offline::{
    capstudio_diarize_ahc_json, capstudio_dtw_align_json, capstudio_neural_vad_json,
    capstudio_semantic_emoji_json, capstudio_tts_viseme_json, capstudio_whisper_plan_decode_json,
};
use serde_json::{Value, json};

fn call_json(func: extern "C" fn(*const c_char) -> *mut c_char, payload: &Value) -> Value {
    let c_in = CString::new(payload.to_string()).expect("valid json");
    let raw = func(c_in.as_ptr());
    assert!(!raw.is_null(), "FFI must never return null");
    // SAFETY: Pointer was allocated by capstudio-bridge via into_c_string.
    let parsed: Value = serde_json::from_str(
        unsafe { CStr::from_ptr(raw) }.to_str().expect("valid utf8"),
    )
    .expect("valid json response");
    unsafe { capstudio_string_free(raw); }
    parsed
}

fn call_null(func: extern "C" fn(*const c_char) -> *mut c_char) -> Value {
    let raw = func(ptr::null());
    assert!(!raw.is_null());
    // SAFETY: Pointer was allocated by capstudio-bridge via into_c_string.
    let parsed: Value = serde_json::from_str(
        unsafe { CStr::from_ptr(raw) }.to_str().expect("valid utf8"),
    )
    .expect("valid json error");
    unsafe { capstudio_string_free(raw); }
    parsed
}

#[test]
fn whisper_plan_decode_and_dtw_align_work_end_to_end() {
    let whisper = call_json(
        capstudio_whisper_plan_decode_json,
        &json!({
            "tier": "whisper-hinglish-tiny-onnx",
            "available_cpu_cores": 6,
            "ram_budget_mb": 256,
            "max_words_per_cue": 3,
            "tokens": [
                {"text": "<|0.00|>", "confidence": 0.99},
                {"text": "Namaste", "confidence": 0.95},
                {"text": "<|0.50|>", "confidence": 0.99},
                {"text": "CapStudio", "confidence": 0.96},
                {"text": "<|1.20|>", "confidence": 0.99}
            ]
        }),
    );
    assert_eq!(whisper["ok"], true, "whisper resp: {whisper}");
    assert_eq!(whisper["model_id"], "whisper_tiny_int8");
    assert_eq!(whisper["worker_threads"], 4);
    assert_eq!(whisper["word_count"], 2);
    assert_eq!(whisper["cue_count"], 1);

    let dtw = call_json(
        capstudio_dtw_align_json,
        &json!({
            "num_tokens": 2,
            "num_frames": 4,
            "frame_hop_ms": 20.0,
            "median_kernel": 1,
            "attention": [0.9, 0.8, 0.1, 0.0, 0.0, 0.1, 0.8, 0.9],
            "words": ["Namaste", "CapStudio"]
        }),
    );
    assert_eq!(dtw["ok"], true, "dtw resp: {dtw}");
    assert_eq!(dtw["aligned_count"], 2);
    assert!(dtw["words"][0]["start_ms"].as_f64().unwrap() <= dtw["words"][1]["start_ms"].as_f64().unwrap());
}

#[test]
fn neural_vad_and_ahc_diarization_work_end_to_end() {
    let mut pcm = vec![0.0_f32; 8_000]; // 0.5 s silence
    for i in 0..8_000 {
        let t = i as f32 / 16_000.0;
        pcm.push(0.45 * (2.0 * std::f32::consts::PI * 300.0 * t).sin());
    }
    pcm.extend(vec![0.0_f32; 8_000]);

    let vad = call_json(
        capstudio_neural_vad_json,
        &json!({
            "pcm_16k": pcm,
            "aggressiveness": "aggressive",
            "min_speech_ms": 60,
            "min_silence_ms": 100
        }),
    );
    assert_eq!(vad["ok"], true, "vad resp: {vad}");
    assert!(vad["speech_count"].as_u64().unwrap() >= 1);

    let ahc = call_json(
        capstudio_diarize_ahc_json,
        &json!({
            "expected_dim": 3,
            "cosine_distance_threshold": 0.35,
            "min_speakers": 1,
            "max_speakers": 4,
            "segments": [
                {"start_ms": 0, "end_ms": 1000, "embedding": [1.0, 0.0, 0.0]},
                {"start_ms": 1000, "end_ms": 2000, "embedding": [0.0, 1.0, 0.0]},
                {"start_ms": 2000, "end_ms": 3000, "embedding": [0.98, 0.05, 0.0]}
            ]
        }),
    );
    assert_eq!(ahc["ok"], true, "ahc resp: {ahc}");
    assert_eq!(ahc["speaker_count"], 2);
    assert_eq!(ahc["segments"][0]["speaker"], ahc["segments"][2]["speaker"]);
}

#[test]
fn tts_viseme_and_semantic_emoji_enforce_zero_gpl_and_match_hinglish() {
    let tts = call_json(
        capstudio_tts_viseme_json,
        &json!({
            "text": "Bhai ekdum mast video hai",
            "language": "hinglish",
            "total_duration_ms": 1000
        }),
    );
    assert_eq!(tts["ok"], true, "tts resp: {tts}");
    assert!(tts["phoneme_count"].as_u64().unwrap() >= 3);
    assert_eq!(tts["viseme_frame_count"], 60);

    let banned = call_json(
        capstudio_tts_viseme_json,
        &json!({
            "text": "hello",
            "language": "en",
            "backend_id": "espeak-ng"
        }),
    );
    assert_eq!(banned["ok"], false, "GPL espeak-ng must be rejected");

    let emoji = call_json(
        capstudio_semantic_emoji_json,
        &json!({
            "caption": "Bhai paisa vasool video bana hai",
            "embedding_dim": 3,
            "embeddings": [
                {"shortcode": "rocket", "pack_id": "google_noto_animated", "vector": [1.0, 0.0, 0.0]}
            ],
            "query_embedding": [0.95, 0.05, 0.0],
            "min_cosine_score": 0.6,
            "limit": 3
        }),
    );
    assert_eq!(emoji["ok"], true, "emoji resp: {emoji}");
    assert!(!emoji["hits"].as_array().unwrap().is_empty());
}

#[test]
fn all_six_ai_offline_exports_reject_null_and_invalid_inputs_safely() {
    for func in [
        capstudio_whisper_plan_decode_json,
        capstudio_dtw_align_json,
        capstudio_neural_vad_json,
        capstudio_diarize_ahc_json,
        capstudio_tts_viseme_json,
        capstudio_semantic_emoji_json,
    ] {
        let resp = call_null(func);
        assert_eq!(resp["ok"], false);
        assert!(resp["error"].as_str().unwrap().contains("null"));
    }

    let bad_ram = call_json(
        capstudio_whisper_plan_decode_json,
        &json!({"tier": "medium", "available_cpu_cores": 4, "ram_budget_mb": 64}),
    );
    assert_eq!(bad_ram["ok"], false);
}
