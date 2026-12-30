// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_ai_offline::{
    RealtimeCaptionFormat, RealtimeSpeechCaptionConfig, evaluate_realtime_speech_captions,
};

#[test]
fn realtime_speech_captions_emits_sub200ms_srt_and_webvtt_cues() {
    let active: Vec<f32> = vec![0.12; 1280];
    let silent: Vec<f32> = vec![0.0; 1280];
    let stream: Vec<&[f32]> = vec![&active, &active, &silent, &silent];

    let cfg = RealtimeSpeechCaptionConfig {
        chunk_ms: 80,
        language_code: "hi".to_owned(),
        format: RealtimeCaptionFormat::Srt,
        ..Default::default()
    };
    let report = evaluate_realtime_speech_captions(&stream, &cfg).expect("srt report");
    assert_eq!(report.spdx_license, "Apache-2.0");
    assert!(report.meets_sub200ms_target);
    assert!(report.end_to_end_latency_ms < 200);
    assert!(report.within_mobile_ram_cap);
    assert!(!report.bypass_zero_lsb);
    assert_eq!(report.cue_count, 1);
    assert!(report.formatted_captions.contains("00:00:00,000 --> 00:00:00,320"));

    let vtt_cfg = RealtimeSpeechCaptionConfig {
        format: RealtimeCaptionFormat::WebVtt,
        ..cfg
    };
    let vtt = evaluate_realtime_speech_captions(&stream, &vtt_cfg).expect("vtt report");
    assert!(vtt.formatted_captions.starts_with("WEBVTT"));
    assert!(vtt.formatted_captions.contains("00:00:00.000 --> 00:00:00.320"));
}

#[test]
fn realtime_speech_captions_enforces_zero_lsb_bypass_and_license_firewall() {
    let active: Vec<f32> = vec![0.15; 1280];
    let bypass_cfg = RealtimeSpeechCaptionConfig {
        bypass: true,
        ..Default::default()
    };
    let bypassed = evaluate_realtime_speech_captions(&[&active], &bypass_cfg).expect("bypass");
    assert!(bypassed.bypass_zero_lsb);
    assert_eq!(bypassed.cue_count, 0);

    // Negative: blocked non-commercial / GPL / MMAudio models and licenses.
    for (model_id, license) in [
        ("mmaudio-v2", "Apache-2.0"),
        ("voxtral_nc_4b", "Apache-2.0"),
        ("voxtral-mini-4b-realtime-int8", "GPL-3.0"),
        ("voxtral-mini-4b-realtime-int8", "CC-BY-NC-4.0"),
    ] {
        let bad_cfg = RealtimeSpeechCaptionConfig {
            model_id: model_id.to_owned(),
            license: license.to_owned(),
            ..Default::default()
        };
        assert!(
            evaluate_realtime_speech_captions(&[&active], &bad_cfg).is_err(),
            "must block {model_id} ({license})"
        );
    }

    // Negative: chunk_ms + lookahead >= 200 ms rejected.
    let slow_cfg = RealtimeSpeechCaptionConfig {
        chunk_ms: 160,
        ..Default::default()
    };
    assert!(evaluate_realtime_speech_captions(&[&active], &slow_cfg).is_err());
}
