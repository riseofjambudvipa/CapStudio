// SPDX-License-Identifier: Apache-2.0

//! CapStudio offline AI crate:
//! - RAM-bounded quantized ONNX session manager contracts (VAD/ASR/TTS/Matting/Aesthetic)
//! - `strsim` sliding-window voice-synced teleprompter tracker
//! - `ADR-005` Tier-2 offline semantic emoji cosine matcher

#![deny(clippy::all)]
#![deny(missing_docs)]

pub mod error;
pub mod onnx_manager;
pub mod semantic_emoji;
pub mod teleprompter;

pub use error::{OfflineAiError, OfflineAiResult};
pub use onnx_manager::{
    ActiveOnnxSession, ExecutionProvider, OfflineTaskKind, OnnxModelDescriptor, OnnxSessionManager,
    QuantizationKind, sha256_hex,
};
pub use semantic_emoji::{EmojiEmbeddingEntry, SemanticEmojiMatch, SemanticEmojiMatcher};
pub use teleprompter::{TeleprompterConfig, TeleprompterUpdate, VoiceTeleprompterTracker};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn onnx_session_manager_enforces_ram_lru_eviction_sha256_and_zero_gpl() {
        let mut manager = OnnxSessionManager::new(256).expect("create manager");

        let vad_bytes = b"synthetic-silero-vad-onnx-weights";
        let tts_bytes = b"synthetic-phonon-31m-apache-onnx-weights";

        manager
            .register_model(OnnxModelDescriptor {
                model_id: "silero_vad_int8".to_string(),
                task: OfflineTaskKind::Vad,
                quantization: QuantizationKind::Int8,
                license_spdx: "MIT".to_string(),
                estimated_ram_mb: 120,
                sha256_hex: sha256_hex(vad_bytes),
                preferred_providers: vec![ExecutionProvider::CoreMl, ExecutionProvider::Cpu],
            })
            .expect("register vad");

        manager
            .register_model(OnnxModelDescriptor {
                model_id: "phonon_tts_31m_int8".to_string(),
                task: OfflineTaskKind::Tts,
                quantization: QuantizationKind::Int8,
                license_spdx: "Apache-2.0".to_string(),
                estimated_ram_mb: 180,
                sha256_hex: sha256_hex(tts_bytes),
                preferred_providers: vec![ExecutionProvider::DirectMl, ExecutionProvider::Cpu],
            })
            .expect("register tts");

        // Verify SHA-256 passes for genuine weights and fails for tampered bytes.
        manager
            .verify_model_weights("silero_vad_int8", vad_bytes)
            .expect("valid sha256");
        assert!(matches!(
            manager.verify_model_weights("silero_vad_int8", b"tampered"),
            Err(OfflineAiError::IntegrityMismatch { .. })
        ));

        // Load VAD (120 MiB), then load TTS (180 MiB): 120+180 > 256 so VAD is LRU-evicted.
        let vad_session = manager
            .acquire_session("silero_vad_int8", &[ExecutionProvider::Cpu])
            .expect("acquire vad");
        assert_eq!(vad_session.provider, ExecutionProvider::Cpu);
        assert_eq!(manager.active_ram_mb(), 120);

        let tts_session = manager
            .acquire_session("phonon_tts_31m_int8", &[ExecutionProvider::DirectMl])
            .expect("acquire tts");
        assert_eq!(tts_session.provider, ExecutionProvider::DirectMl);
        assert_eq!(manager.active_ram_mb(), 180);
        assert_eq!(manager.active_session_count(), 1);

        // Zero-GPL firewall must reject GPL-3.0 models.
        let gpl_err = manager.register_model(OnnxModelDescriptor {
            model_id: "forbidden_gpl_model".to_string(),
            task: OfflineTaskKind::Matting,
            quantization: QuantizationKind::Fp16,
            license_spdx: "GPL-3.0".to_string(),
            estimated_ram_mb: 64,
            sha256_hex: sha256_hex(b"x"),
            preferred_providers: vec![ExecutionProvider::Cpu],
        });
        assert!(matches!(gpl_err, Err(OfflineAiError::DisallowedLicense { .. })));
    }

    #[test]
    fn strsim_voice_teleprompter_tracks_noisy_asr_and_ignores_unrelated_speech() {
        let script = "Welcome back to CapStudio! Today we build a blazing fast offline video editor in Rust.";
        let mut tracker =
            VoiceTeleprompterTracker::new(script, TeleprompterConfig::default())
                .expect("create tracker");

        let u1 = tracker.advance_with_asr("welcome bak to capstudio");
        assert!(u1.matched);
        assert_eq!(u1.cursor_word_index, 3);

        let u2 = tracker.advance_with_asr("today we bild a blazing fast");
        assert!(u2.matched);
        assert!(u2.cursor_word_index >= 8);
        assert!(u2.progress_ratio > 0.5);

        // Unrelated off-script chatter should not jump the cursor.
        let prev_cursor = tracker.cursor();
        let u3 = tracker.advance_with_asr("xyzzy banana submarine");
        assert!(!u3.matched);
        assert_eq!(tracker.cursor(), prev_cursor);
    }

    #[test]
    fn semantic_emoji_matcher_ranks_closest_vector_and_rejects_dim_mismatch() {
        let mut matcher = SemanticEmojiMatcher::new(3).expect("create matcher");
        matcher
            .register(EmojiEmbeddingEntry {
                shortcode: "rocket".to_string(),
                pack_id: "google_noto_animated".to_string(),
                vector: vec![0.9, 0.1, 0.0],
            })
            .expect("register rocket");
        matcher
            .register(EmojiEmbeddingEntry {
                shortcode: "sleepy".to_string(),
                pack_id: "google_noto_animated".to_string(),
                vector: vec![0.0, 0.1, 0.95],
            })
            .expect("register sleepy");

        let hits = matcher.query(&[0.95, 0.05, 0.0], 0.7, 2).expect("query");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].shortcode, "rocket");

        assert!(matches!(
            matcher.query(&[1.0, 0.0], 0.5, 1),
            Err(OfflineAiError::InvalidArgument(_))
        ));
    }
}
