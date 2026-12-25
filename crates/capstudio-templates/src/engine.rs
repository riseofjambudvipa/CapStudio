// SPDX-License-Identifier: Apache-2.0

//! Data-driven Pro Creator Template Engine supporting Evidence Wall, Guided Explainer,
//! Talking Head Canvas, Giant Words Behind Subject, and Paste-a-Link Promo.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::caption_presets::{
    CaptionPresetId, CaptionPresetSpec, CaptionSfxCue, TimedCaptionWord, builtin_caption_preset,
    schedule_caption_sfx_cues,
};
use crate::error::{TemplateError, TemplateResult};
use crate::slots::{
    TemplateSlotValue, optional_color_hex, require_bullet_list, require_https_url,
    require_media_ref, require_text,
};

/// Built-in Pro Creator template categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TemplateKind {
    /// Investigative documentary pinboard with highlighted PDF/document evidence cards.
    EvidenceWall,
    /// Structured step-by-step explainer with numbered beats and progress rail.
    GuidedExplainer,
    /// Creator talking-head frame paired with B-roll cutout canvas and kinetic captions.
    TalkingHeadCanvas,
    /// Depth-matted giant display typography sandwiched behind foreground subject matte.
    GiantWordsBehindSubject,
    /// Zero-Chromium Paste-a-Link product/article promo card with brand palette and CTA.
    PasteALinkPromo,
}

impl TemplateKind {
    /// Canonical lowercase template slug.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::EvidenceWall => "evidence-wall",
            Self::GuidedExplainer => "guided-explainer",
            Self::TalkingHeadCanvas => "talking-head-canvas",
            Self::GiantWordsBehindSubject => "giant-words-behind-subject",
            Self::PasteALinkPromo => "paste-a-link-promo",
        }
    }

    /// Default Captiono-style kinetic caption preset paired with each template.
    #[must_use]
    pub const fn default_caption_preset(self) -> CaptionPresetId {
        match self {
            Self::EvidenceWall => CaptionPresetId::EditorialTypewriter,
            Self::GuidedExplainer => CaptionPresetId::HormoziPop,
            Self::TalkingHeadCanvas => CaptionPresetId::HormoziPop,
            Self::GiantWordsBehindSubject => CaptionPresetId::GiantBehindSubject,
            Self::PasteALinkPromo => CaptionPresetId::NeonKaraokePulse,
        }
    }
}

/// Request to compile a Pro Creator Template into a deterministic layered scene.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemplateCompileRequest {
    /// Target template kind.
    pub template: TemplateKind,
    /// Canvas width in pixels (`120..=7680`).
    pub width: u32,
    /// Canvas height in pixels (`120..=4320`).
    pub height: u32,
    /// Frames per second (`24..=120`).
    pub fps: u32,
    /// Total scene duration in milliseconds (`500..=3_600_000`).
    pub duration_ms: u64,
    /// Data-driven template slot map.
    pub slots: BTreeMap<String, TemplateSlotValue>,
    /// Optional override for the kinetic caption preset.
    pub caption_preset: Option<CaptionPresetId>,
    /// Optional word-level timed captions for Captiono sound-synced SFX scheduling.
    pub caption_words: Vec<TimedCaptionWord>,
}

/// Normalized (`0.0..=1.0`) bounding box for a compiled scene layer.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct NormalizedRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// Semantic role of a compiled layer inside a Pro Creator template.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LayerRole {
    BackgroundCanvas,
    EvidenceDocumentCard,
    GiantTypographyBehindSubject,
    ForegroundSubjectMatte,
    TalkingHeadVideo,
    DynamicBrollCard,
    ExplainerStepList,
    LinkPromoCard,
    KineticCaptionOverlay,
    CallToActionBadge,
}

/// A single deterministic scene layer emitted by [`compile_template`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompiledSceneLayer {
    /// Stable layer identifier.
    pub id: String,
    /// Semantic layer role.
    pub role: LayerRole,
    /// Strict back-to-front draw order (lower draws behind higher).
    pub z_index: i32,
    /// Normalized canvas placement.
    pub rect: NormalizedRect,
    /// Start timestamp in milliseconds.
    pub start_ms: u64,
    /// End timestamp in milliseconds.
    pub end_ms: u64,
    /// Key-value properties passed downstream to `capstudio-render` / `capstudio-code2video`.
    pub properties: BTreeMap<String, String>,
}

/// Complete compiled template output ready for `capstudio-render` and `capstudio-audio`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompiledTemplateScene {
    /// Compiled template kind.
    pub template: TemplateKind,
    /// Canvas width in pixels.
    pub width: u32,
    /// Canvas height in pixels.
    pub height: u32,
    /// Frames per second.
    pub fps: u32,
    /// Total scene duration in milliseconds.
    pub duration_ms: u64,
    /// Back-to-front sorted layers.
    pub layers: Vec<CompiledSceneLayer>,
    /// Active Captiono-style kinetic caption preset specification.
    pub caption_preset: CaptionPresetSpec,
    /// Scheduled sound-synced caption SFX cues.
    pub caption_sfx_cues: Vec<CaptionSfxCue>,
}

/// Validates inputs and compiles any of the 5 Pro Creator Templates into a deterministic
/// back-to-front layered scene with Captiono sound-synced caption cues.
pub fn compile_template(req: &TemplateCompileRequest) -> TemplateResult<CompiledTemplateScene> {
    if !(120..=7680).contains(&req.width) || !(120..=4320).contains(&req.height) {
        return Err(TemplateError::InvalidCanvas {
            reason: format!("canvas {}x{} is outside 120..=7680 x 120..=4320", req.width, req.height),
        });
    }
    if !(24..=120).contains(&req.fps) {
        return Err(TemplateError::InvalidCanvas {
            reason: format!("fps {} is outside 24..=120", req.fps),
        });
    }
    if !(500..=3_600_000).contains(&req.duration_ms) {
        return Err(TemplateError::InvalidCanvas {
            reason: format!("duration {} ms is outside 500..=3_600_000 ms", req.duration_ms),
        });
    }

    let preset_id = req
        .caption_preset
        .unwrap_or_else(|| req.template.default_caption_preset());
    let caption_preset = builtin_caption_preset(preset_id);
    let caption_sfx_cues = schedule_caption_sfx_cues(&caption_preset, &req.caption_words)?;

    let mut layers = match req.template {
        TemplateKind::EvidenceWall => build_evidence_wall(req)?,
        TemplateKind::GuidedExplainer => build_guided_explainer(req)?,
        TemplateKind::TalkingHeadCanvas => build_talking_head_canvas(req)?,
        TemplateKind::GiantWordsBehindSubject => build_giant_words_behind_subject(req)?,
        TemplateKind::PasteALinkPromo => build_paste_a_link_promo(req)?,
    };

    if !req.caption_words.is_empty() {
        let mut props = BTreeMap::new();
        props.insert("preset".to_owned(), caption_preset.display_name.clone());
        props.insert("highlight_hex".to_owned(), caption_preset.highlight_hex.clone());
        props.insert("word_count".to_owned(), req.caption_words.len().to_string());
        layers.push(CompiledSceneLayer {
            id: "kinetic-captions".to_owned(),
            role: LayerRole::KineticCaptionOverlay,
            z_index: 90,
            rect: if req.height > req.width {
                crate::vroll_safe_zone::lower_third_safe_rect()
            } else {
                NormalizedRect {
                    x: 0.08,
                    y: 0.72,
                    w: 0.84,
                    h: 0.16,
                }
            },
            start_ms: 0,
            end_ms: req.duration_ms,
            properties: props,
        });
    }

    if req.height > req.width {
        for layer in &mut layers {
            if !matches!(
                layer.role,
                LayerRole::BackgroundCanvas
                    | LayerRole::TalkingHeadVideo
                    | LayerRole::ForegroundSubjectMatte
            ) {
                layer.rect = crate::vroll_safe_zone::clamp_rect_to_vroll_safe_zone(layer.rect);
            }
        }
    }
    layers.sort_by_key(|l| l.z_index);

    Ok(CompiledTemplateScene {
        template: req.template,
        width: req.width,
        height: req.height,
        fps: req.fps,
        duration_ms: req.duration_ms,
        layers,
        caption_preset,
        caption_sfx_cues,
    })
}

fn build_evidence_wall(req: &TemplateCompileRequest) -> TemplateResult<Vec<CompiledSceneLayer>> {
    let headline = require_text(req, "headline")?;
    let document_ref = require_media_ref(req, "document_ref")?;
    let accent = optional_color_hex(req, "accent_hex", "#E63946")?;

    let mut doc_props = BTreeMap::new();
    doc_props.insert("document_ref".to_owned(), document_ref);
    doc_props.insert("highlight_color".to_owned(), accent.clone());
    doc_props.insert("headline".to_owned(), headline);

    Ok(vec![
        bg_layer(req.duration_ms, "#141619"),
        CompiledSceneLayer {
            id: "evidence-card".to_owned(),
            role: LayerRole::EvidenceDocumentCard,
            z_index: 20,
            rect: NormalizedRect {
                x: 0.12,
                y: 0.14,
                w: 0.76,
                h: 0.54,
            },
            start_ms: 0,
            end_ms: req.duration_ms,
            properties: doc_props,
        },
    ])
}

fn build_guided_explainer(req: &TemplateCompileRequest) -> TemplateResult<Vec<CompiledSceneLayer>> {
    let title = require_text(req, "title")?;
    let steps = require_bullet_list(req, "steps")?;
    let accent = optional_color_hex(req, "accent_hex", "#3A86FF")?;

    let mut step_props = BTreeMap::new();
    step_props.insert("title".to_owned(), title);
    step_props.insert("step_count".to_owned(), steps.len().to_string());
    step_props.insert("accent_hex".to_owned(), accent);

    Ok(vec![
        bg_layer(req.duration_ms, "#0F172A"),
        CompiledSceneLayer {
            id: "explainer-steps".to_owned(),
            role: LayerRole::ExplainerStepList,
            z_index: 20,
            rect: NormalizedRect {
                x: 0.10,
                y: 0.16,
                w: 0.80,
                h: 0.56,
            },
            start_ms: 0,
            end_ms: req.duration_ms,
            properties: step_props,
        },
    ])
}

fn build_talking_head_canvas(
    req: &TemplateCompileRequest,
) -> TemplateResult<Vec<CompiledSceneLayer>> {
    let speaker_video = require_media_ref(req, "speaker_video")?;
    let broll_media = require_media_ref(req, "broll_media")?;

    let mut speaker_props = BTreeMap::new();
    speaker_props.insert("media_ref".to_owned(), speaker_video);

    let mut broll_props = BTreeMap::new();
    broll_props.insert("media_ref".to_owned(), broll_media);

    Ok(vec![
        bg_layer(req.duration_ms, "#0B0D12"),
        CompiledSceneLayer {
            id: "talking-head".to_owned(),
            role: LayerRole::TalkingHeadVideo,
            z_index: 10,
            rect: NormalizedRect {
                x: 0.0,
                y: 0.0,
                w: 1.0,
                h: 1.0,
            },
            start_ms: 0,
            end_ms: req.duration_ms,
            properties: speaker_props,
        },
        CompiledSceneLayer {
            id: "broll-card".to_owned(),
            role: LayerRole::DynamicBrollCard,
            z_index: 30,
            rect: NormalizedRect {
                x: 0.56,
                y: 0.10,
                w: 0.38,
                h: 0.44,
            },
            start_ms: 0,
            end_ms: req.duration_ms,
            properties: broll_props,
        },
    ])
}

fn build_giant_words_behind_subject(
    req: &TemplateCompileRequest,
) -> TemplateResult<Vec<CompiledSceneLayer>> {
    let giant_text = require_text(req, "giant_text")?;
    let subject_matte = require_media_ref(req, "subject_matte")?;
    let text_color = optional_color_hex(req, "text_color_hex", "#FFFFFF")?;

    let mut text_props = BTreeMap::new();
    text_props.insert("text".to_owned(), giant_text);
    text_props.insert("color_hex".to_owned(), text_color);

    let mut matte_props = BTreeMap::new();
    matte_props.insert("matte_ref".to_owned(), subject_matte);

    // Critical z-index invariant: Background (0) < GiantTypography (20) < ForegroundSubjectMatte (40).
    Ok(vec![
        bg_layer(req.duration_ms, "#11131A"),
        CompiledSceneLayer {
            id: "giant-words".to_owned(),
            role: LayerRole::GiantTypographyBehindSubject,
            z_index: 20,
            rect: NormalizedRect {
                x: 0.04,
                y: 0.18,
                w: 0.92,
                h: 0.48,
            },
            start_ms: 0,
            end_ms: req.duration_ms,
            properties: text_props,
        },
        CompiledSceneLayer {
            id: "foreground-subject-matte".to_owned(),
            role: LayerRole::ForegroundSubjectMatte,
            z_index: 40,
            rect: NormalizedRect {
                x: 0.15,
                y: 0.10,
                w: 0.70,
                h: 0.90,
            },
            start_ms: 0,
            end_ms: req.duration_ms,
            properties: matte_props,
        },
    ])
}

fn build_paste_a_link_promo(
    req: &TemplateCompileRequest,
) -> TemplateResult<Vec<CompiledSceneLayer>> {
    let url = require_https_url(req, "source_url")?;
    let headline = require_text(req, "headline")?;
    let cta = require_text(req, "cta_label")?;
    let brand_hex = optional_color_hex(req, "brand_hex", "#2563EB")?;

    let mut card_props = BTreeMap::new();
    card_props.insert("source_url".to_owned(), url);
    card_props.insert("headline".to_owned(), headline);
    card_props.insert("brand_hex".to_owned(), brand_hex.clone());

    let mut cta_props = BTreeMap::new();
    cta_props.insert("cta_label".to_owned(), cta);
    cta_props.insert("brand_hex".to_owned(), brand_hex);

    Ok(vec![
        bg_layer(req.duration_ms, "#090D16"),
        CompiledSceneLayer {
            id: "link-promo-card".to_owned(),
            role: LayerRole::LinkPromoCard,
            z_index: 20,
            rect: NormalizedRect {
                x: 0.10,
                y: 0.16,
                w: 0.80,
                h: 0.46,
            },
            start_ms: 0,
            end_ms: req.duration_ms,
            properties: card_props,
        },
        CompiledSceneLayer {
            id: "cta-badge".to_owned(),
            role: LayerRole::CallToActionBadge,
            z_index: 50,
            rect: NormalizedRect {
                x: 0.25,
                y: 0.80,
                w: 0.50,
                h: 0.10,
            },
            start_ms: req.duration_ms / 2,
            end_ms: req.duration_ms,
            properties: cta_props,
        },
    ])
}

fn bg_layer(duration_ms: u64, color_hex: &str) -> CompiledSceneLayer {
    let mut props = BTreeMap::new();
    props.insert("fill_hex".to_owned(), color_hex.to_owned());
    CompiledSceneLayer {
        id: "background".to_owned(),
        role: LayerRole::BackgroundCanvas,
        z_index: 0,
        rect: NormalizedRect {
            x: 0.0,
            y: 0.0,
            w: 1.0,
            h: 1.0,
        },
        start_ms: 0,
        end_ms: duration_ms,
        properties: props,
    }
}

