// SPDX-License-Identifier: Apache-2.0

//! Positive and negative E2E tests for `capstudio_ai_offline::realtime_speech_voxtral`.

use capstudio_ai_offline::{
    MAX_REALTIME_SPEECH_LATENCY_MS, OnnxSessionManager, RealtimeSpeechConfig,
    RealtimeSpeechModelKind, RealtimeSpeechSession, register_realtime_speech_model,
    validate_realtime_speech_model,
};

#[test]
fn voxtral_realtime_streams_under_200ms_and_registers_within_128mib() {
    let cfg = RealtimeSpeechConfig {
        model: RealtimeSpeechModelKind::VoxtralMini4bRealtime,
        chunk_ms: 80,
        language_code: "hi".to_owned(),
        ..RealtimeSpeechConfig::default()
    };
    assert_eq!(cfg.model.spdx_license(), "Apache-2.0");
    assert!(cfg.end_to_end_latency_ms() < MAX_REALTIME_SPEECH_LATENCY_MS);
    assert!(cfg.model.estimated_ram_mib() <= 128);

    let mut manager = OnnxSessionManager::new(128).expect("manager");
    let fake_sha = "a".repeat(64);
    let session_info = register_realtime_speech_model(
        &mut manager,
        RealtimeSpeechModelKind::VoxtralMini4bRealtime,
        None,
        &fake_sha,
    )
    .expect("voxtral registration succeeds");
    assert_eq!(session_info.model_id, "voxtral-mini-4b-realtime-int8");

    let mut stream = RealtimeSpeechSession::new(cfg).expect("session init");
    let voiced: Vec<f32> = (0..1280).map(|i| 0.25 * (i as f32 * 0.1).sin()).collect();
    let silence = vec![0.0_f32; 1280];

    let d0 = stream.push_audio_chunk(&voiced).expect("chunk 0");
    assert!(d0.speech_active);
    assert!(!d0.is_final);
    assert!(d0.latency_ms < MAX_REALTIME_SPEECH_LATENCY_MS);

    let d1 = stream.push_audio_chunk(&silence).expect("chunk 1");
    assert!(!d1.is_final);

    let d2 = stream.push_audio_chunk(&silence).expect("chunk 2");
    assert!(d2.is_final);
    assert!(d2.text.contains("hi:final"));
}

#[test]
fn realtime_speech_firewall_and_bounds_fail_closed() {
    assert!(validate_realtime_speech_model("voxtral-mini-4b-realtime-int8", "Apache-2.0").is_ok());
    assert!(validate_realtime_speech_model("whisper-large-v3-turbo-int8", "MIT").is_ok());

    for (model, lic) in [
        ("mmaudio-v2", "CC-BY-NC-4.0"),
        ("mm_audio_realtime", "Apache-2.0"),
        ("voxtral_nc_preview", "Apache-2.0"),
        ("gpl-asr-engine", "GPL-3.0"),
        ("custom-asr", "CC-BY-NC-4.0"),
    ] {
        assert!(
            validate_realtime_speech_model(model, lic).is_err(),
            "expected firewall block for ({model}, {lic})"
        );
    }

    // Latency >= 200 ms rejected (160 ms chunk + 40 ms lookahead = 200 ms).
    let too_slow = RealtimeSpeechConfig {
        chunk_ms: 160,
        ..RealtimeSpeechConfig::default()
    };
    assert!(RealtimeSpeechSession::new(too_slow).is_err());

    // Empty / non-finite audio chunks rejected.
    let mut stream = RealtimeSpeechSession::new(RealtimeSpeechConfig::default()).expect("valid");
    assert!(stream.push_audio_chunk(&[]).is_err());
    assert!(stream.push_audio_chunk(&[0.1, f32::NAN]).is_err());

    // Bad SHA-256 rejected on registration.
    let mut manager = OnnxSessionManager::new(128).expect("manager");
    assert!(
        register_realtime_speech_model(
            &mut manager,
            RealtimeSpeechModelKind::VoxtralMini4bRealtime,
            None,
            "not-a-sha",
        )
        .is_err()
    );
}
