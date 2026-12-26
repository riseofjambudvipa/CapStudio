// SPDX-License-Identifier: Apache-2.0

//! `capstudio-templates`: Data-driven Pro Creator Template Engine (Evidence Wall,
//! Guided Explainer, Talking Head Canvas, Giant Words Behind Subject, Paste-a-Link Promo)
//! and Captiono-style live sound-synced kinetic caption presets.

pub mod caption_presets;
pub mod engine;
pub mod error;
pub mod slots;

pub use caption_presets::{
    CaptionMotionStyle, CaptionPresetId, CaptionPresetSpec, CaptionSfxCue, CaptionSfxTriggerMode,
    CaptionSfxVoice, TimedCaptionWord, builtin_caption_preset, schedule_caption_sfx_cues,
};
pub use engine::{
    CompiledSceneLayer, CompiledTemplateScene, LayerRole, NormalizedRect, TemplateCompileRequest,
    TemplateKind, compile_template,
};
pub use error::{TemplateError, TemplateResult};
pub use slots::TemplateSlotValue;

/// Milestone 30.3 — Strict 9:16 Cross-Platform Safe Zone & V-Roll Motion Overlays.
/// Milestone 33.1 — Analytical Spring Physics & Shutter-Angle Kinetic Motion Graphics.
pub mod spring_motion;
pub use spring_motion::{
    KineticGraphicKind, KineticMotionFrame, KineticMotionRequest, MAX_SHUTTER_SAMPLES,
    MotionBlurSample, SPRING_REGIME_EPS, SpringConfig, SpringRegime, SpringState,
    evaluate_kinetic_motion, evaluate_spring, validate_spring_config,
};

pub mod vroll_safe_zone;
pub use vroll_safe_zone::{VROLL_REF_HEIGHT, VROLL_REF_WIDTH, VROLL_SAFE_BOTTOM_PX, VROLL_SAFE_LEFT_PX, VROLL_SAFE_RIGHT_PX, VROLL_SAFE_TOP_PX, VROLL_SAFE_X_MAX, VROLL_SAFE_X_MIN, VROLL_SAFE_Y_MAX, VROLL_SAFE_Y_MIN, VRollOverlayMotion, VRollOverlayPresetKind, VRollOverlaySpec, VRollSafeZone, builtin_vroll_overlay, clamp_rect_to_vroll_safe_zone, is_within_vroll_safe_zone, lower_third_safe_rect, overlay_overlap_px};

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    fn sample_words() -> Vec<TimedCaptionWord> {
        vec![
            TimedCaptionWord {
                text: "Build".to_owned(),
                start_ms: 0,
                end_ms: 350,
                emphasized: true,
            },
            TimedCaptionWord {
                text: "fast".to_owned(),
                start_ms: 400,
                end_ms: 700,
                emphasized: false,
            },
        ]
    }

    #[test]
    fn all_five_pro_creator_templates_compile_with_expected_layer_z_order() {
        // 1. Evidence Wall
        let mut slots = BTreeMap::new();
        slots.insert("headline".to_owned(), TemplateSlotValue::Text("Audit Report".to_owned()));
        slots.insert("document_ref".to_owned(), TemplateSlotValue::MediaRef("docs/report.pdf".to_owned()));
        let ev = compile_template(&TemplateCompileRequest {
            template: TemplateKind::EvidenceWall,
            width: 1920,
            height: 1080,
            fps: 60,
            duration_ms: 5000,
            slots,
            caption_preset: None,
            caption_words: sample_words(),
        })
        .unwrap();
        assert_eq!(ev.caption_preset.id, CaptionPresetId::EditorialTypewriter);
        assert_eq!(ev.caption_sfx_cues.len(), 9); // "Build" (5) + "fast" (4) per-character cues

        // 2. Giant Words Behind Subject: verify text z_index < foreground subject matte z_index
        let mut giant_slots = BTreeMap::new();
        giant_slots.insert("giant_text".to_owned(), TemplateSlotValue::Text("FOCUS".to_owned()));
        giant_slots.insert("subject_matte".to_owned(), TemplateSlotValue::MediaRef("matte/speaker.png".to_owned()));
        let giant = compile_template(&TemplateCompileRequest {
            template: TemplateKind::GiantWordsBehindSubject,
            width: 1080,
            height: 1920,
            fps: 30,
            duration_ms: 4000,
            slots: giant_slots,
            caption_preset: None,
            caption_words: Vec::new(),
        })
        .unwrap();
        let text_z = giant
            .layers
            .iter()
            .find(|l| l.role == LayerRole::GiantTypographyBehindSubject)
            .unwrap()
            .z_index;
        let matte_z = giant
            .layers
            .iter()
            .find(|l| l.role == LayerRole::ForegroundSubjectMatte)
            .unwrap()
            .z_index;
        assert!(text_z < matte_z, "giant words must sit behind foreground subject matte");

        // 3. Guided Explainer, 4. Talking Head Canvas, 5. Paste-a-Link Promo
        let mut exp_slots = BTreeMap::new();
        exp_slots.insert("title".to_owned(), TemplateSlotValue::Text("3 Steps".to_owned()));
        exp_slots.insert("steps".to_owned(), TemplateSlotValue::BulletList(vec!["Plan".to_owned(), "Ship".to_owned()]));
        assert!(compile_template(&TemplateCompileRequest {
            template: TemplateKind::GuidedExplainer,
            width: 1920,
            height: 1080,
            fps: 30,
            duration_ms: 6000,
            slots: exp_slots,
            caption_preset: None,
            caption_words: Vec::new(),
        }).is_ok());

        let mut th_slots = BTreeMap::new();
        th_slots.insert("speaker_video".to_owned(), TemplateSlotValue::MediaRef("cam/a.mp4".to_owned()));
        th_slots.insert("broll_media".to_owned(), TemplateSlotValue::MediaRef("broll/ui.mp4".to_owned()));
        assert!(compile_template(&TemplateCompileRequest {
            template: TemplateKind::TalkingHeadCanvas,
            width: 1920,
            height: 1080,
            fps: 60,
            duration_ms: 8000,
            slots: th_slots,
            caption_preset: None,
            caption_words: sample_words(),
        }).is_ok());

        let mut link_slots = BTreeMap::new();
        link_slots.insert("source_url".to_owned(), TemplateSlotValue::HttpsUrl("https://capstudio.dev/launch".to_owned()));
        link_slots.insert("headline".to_owned(), TemplateSlotValue::Text("CapStudio 0.1.0".to_owned()));
        link_slots.insert("cta_label".to_owned(), TemplateSlotValue::Text("Download Now".to_owned()));
        assert!(compile_template(&TemplateCompileRequest {
            template: TemplateKind::PasteALinkPromo,
            width: 1080,
            height: 1920,
            fps: 60,
            duration_ms: 5000,
            slots: link_slots,
            caption_preset: None,
            caption_words: Vec::new(),
        }).is_ok());
    }

    #[test]
    fn captiono_sfx_scheduler_avoids_consecutive_repeats_and_rejects_overlapping_words() {
        let preset = builtin_caption_preset(CaptionPresetId::EditorialTypewriter);
        let cues = schedule_caption_sfx_cues(&preset, &sample_words()).unwrap();
        assert_eq!(cues.len(), 9);
        for pair in cues.windows(2) {
            assert_ne!(pair[0].variant_index, pair[1].variant_index);
            assert!((0.96..=1.04).contains(&pair[0].pitch_ratio));
        }

        // Overlapping words must fail closed
        let overlapping = vec![
            TimedCaptionWord {
                text: "One".to_owned(),
                start_ms: 0,
                end_ms: 500,
                emphasized: false,
            },
            TimedCaptionWord {
                text: "Two".to_owned(),
                start_ms: 400,
                end_ms: 800,
                emphasized: false,
            },
        ];
        assert!(matches!(
            schedule_caption_sfx_cues(&preset, &overlapping).unwrap_err(),
            TemplateError::InvalidCaptionTiming { .. }
        ));
    }

    #[test]
    fn compiler_rejects_missing_slots_unsafe_urls_bad_colors_and_invalid_canvas() {
        // Unsafe javascript: URL in Paste-a-Link Promo
        let mut bad_url_slots = BTreeMap::new();
        bad_url_slots.insert(
            "source_url".to_owned(),
            TemplateSlotValue::HttpsUrl("javascript:alert(1)".to_owned()),
        );
        bad_url_slots.insert("headline".to_owned(), TemplateSlotValue::Text("Test".to_owned()));
        bad_url_slots.insert("cta_label".to_owned(), TemplateSlotValue::Text("Go".to_owned()));
        assert!(matches!(
            compile_template(&TemplateCompileRequest {
                template: TemplateKind::PasteALinkPromo,
                width: 1080,
                height: 1920,
                fps: 30,
                duration_ms: 3000,
                slots: bad_url_slots,
                caption_preset: None,
                caption_words: Vec::new(),
            })
            .unwrap_err(),
            TemplateError::InvalidSlotValue { .. }
        ));

        // Missing required slot
        assert!(matches!(
            compile_template(&TemplateCompileRequest {
                template: TemplateKind::EvidenceWall,
                width: 1920,
                height: 1080,
                fps: 30,
                duration_ms: 3000,
                slots: BTreeMap::new(),
                caption_preset: None,
                caption_words: Vec::new(),
            })
            .unwrap_err(),
            TemplateError::MissingRequiredSlot { .. }
        ));

        // Invalid canvas width
        assert!(matches!(
            compile_template(&TemplateCompileRequest {
                template: TemplateKind::EvidenceWall,
                width: 0,
                height: 1080,
                fps: 30,
                duration_ms: 3000,
                slots: BTreeMap::new(),
                caption_preset: None,
                caption_words: Vec::new(),
            })
            .unwrap_err(),
            TemplateError::InvalidCanvas { .. }
        ));
    }
}
