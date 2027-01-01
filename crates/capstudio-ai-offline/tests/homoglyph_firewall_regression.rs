// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_ai_offline::asr_router::validate_asr_license_and_model_id;
use capstudio_ai_offline::denoise_matting::validate_denoise_matting_model_id;
use capstudio_ai_offline::multimodal_embedding_registry::validate_commercial_multimodal_model;
use capstudio_ai_offline::tts_g2p_lipsync::validate_g2p_backend_id;

#[test]
fn offline_ai_firewalls_allow_clean_ascii_and_reject_homoglyphs() {
    assert!(validate_commercial_multimodal_model("siglip2-base-patch16-224-int8", "Apache-2.0").is_ok());
    assert!(validate_asr_license_and_model_id("whisper-large-v3-turbo", "MIT").is_ok());
    assert!(validate_denoise_matting_model_id("modnet-photographic-int8").is_ok());
    assert!(validate_g2p_backend_id("kokoro-82m-onnx").is_ok());

    assert!(validate_commercial_multimodal_model("m\u{043e}bileclip-s2", "Apache-2.0").is_err());
    assert!(validate_asr_license_and_model_id("met\u{0430}-mms-300m", "Apache-2.0").is_err());
    assert!(validate_denoise_matting_model_id("rvm-m\u{043e}bilenetv3").is_err());
    assert!(validate_g2p_backend_id("e\u{0455}peak-ng").is_err());
}
