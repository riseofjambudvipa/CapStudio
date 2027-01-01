// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Offline Zero-GPL Prompt-to-Mask temporal tracker & SHA-256 content-addressed
//! R8 alpha strip cache evaluator (`SAM 2.1 Hiera-Tiny` Apache-2.0 + pure-Rust
//! bilateral color-affinity offline backend) with `<= 128 MiB` mobile RAM
//! verification, Brox forward-backward occlusion gating, scene-cut re-keyframing,
//! and exact `0-LSB` bypass.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::{VfxError, VfxResult};
use crate::guided_filter_matte::GuidedMatteConfig;
use crate::prompt_mask::{
    BilateralPromptDecoder, MaskPromptSet, PromptMaskConfig, PromptPoint, PromptPointLabel,
};
use crate::prompt_mask_flow::{
    AlphaStripMemoryCache, PropagationConfig, ReinvokeReason, propagate_prompt_masks,
};

/// Default commercial-safe Apache-2.0 segmentation model identifier.
pub const DEFAULT_PROMPT_MASK_MODEL_ID: &str = "sam2.1-hiera-tiny-int8";

/// Maximum frame width or height accepted for temporal Prompt-to-Mask tracking (`2048 px`).
pub const MAX_PROMPT_MASK_TRACK_DIM: u32 = 2_048;

/// Maximum frames evaluated per temporal Prompt-to-Mask track call (`240`).
pub const MAX_PROMPT_MASK_TRACK_FRAMES: usize = 240;

/// Mobile RAM ceiling for Prompt-to-Mask alpha strips & working buffers (`128 MiB`).
pub const MOBILE_PROMPT_MASK_RAM_CAP_BYTES: usize = 128 * 1024 * 1024;

/// Representative micro-frame resolution used for fast CPU optical-flow oracle verification.
const ORACLE_TILE_W: u32 = 16;
const ORACLE_TILE_H: u32 = 16;
const MAX_ORACLE_FRAMES: usize = 12;

const ALLOWED_LICENSES: &[&str] = &[
    "apache-2.0",
    "mit",
    "bsd-2-clause",
    "bsd-3-clause",
    "cc0-1.0",
];

const BLOCKED_MODEL_TOKENS: &[&str] = &[
    "edgesam",
    "slab",
    "samhq",
    "mobileclip",
    "mmaudio",
    "wav2lip",
    "sadtalker",
    "liveportrait",
    "latentsync",
    "gpl",
    "agpl",
    "lgpl",
    "ccbync",
    "noncommercial",
    "researchonly",
];

/// Configuration for [`evaluate_prompt_mask_track`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PromptMaskTrackConfig {
    /// Segmentation model identifier (e.g. `sam2.1-hiera-tiny-int8`).
    pub model_id: String,
    /// SPDX license identifier (must be commercial-safe permissive).
    pub license: String,
    /// Target frame width in pixels (`1..=2048`).
    pub width: u32,
    /// Target frame height in pixels (`1..=2048`).
    pub height: u32,
    /// Number of frames in the shot (`1..=240`).
    pub frame_count: usize,
    /// Normalized click X coordinate in `[0.0, 1.0]`.
    pub point_x_norm: f32,
    /// Normalized click Y coordinate in `[0.0, 1.0]`.
    pub point_y_norm: f32,
    /// True for foreground point prompt, false for background exclusion.
    pub positive_prompt: bool,
    /// Forward-backward occlusion threshold triggering automatic re-keyframe (`(0.0, 1.0]`).
    pub occlusion_reinvoke_ratio: f32,
    /// Guided-filter edge refinement radius (`1..=16`).
    pub guided_radius: u32,
    /// Inject a hard scene-cut halfway through the oracle sequence to verify auto-rekeyframing.
    pub scene_cut_reset: bool,
    /// Exact `0-LSB` bypass mode (skips segmentation and returns deterministic bypass telemetry).
    pub bypass: bool,
}

impl Default for PromptMaskTrackConfig {
    fn default() -> Self {
        Self {
            model_id: DEFAULT_PROMPT_MASK_MODEL_ID.to_owned(),
            license: "Apache-2.0".to_owned(),
            width: 1280,
            height: 720,
            frame_count: 16,
            point_x_norm: 0.5,
            point_y_norm: 0.5,
            positive_prompt: true,
            occlusion_reinvoke_ratio: 0.15,
            guided_radius: 4,
            scene_cut_reset: false,
            bypass: false,
        }
    }
}

/// Per-frame telemetry emitted by [`evaluate_prompt_mask_track`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PromptMaskTrackFrameTelemetry {
    /// Zero-based frame index.
    pub frame_index: u32,
    /// Content-addressed SHA-256 hex digest of the frame's R8 alpha strip.
    pub alpha_strip_sha256: String,
    /// Mean alpha coverage in `[0.0, 1.0]`.
    pub foreground_coverage: f32,
    /// Forward-backward occluded pixel fraction in `[0.0, 1.0]`.
    pub occluded_ratio: f32,
    /// Whether the decoder was invoked on this frame.
    pub reinvoked: bool,
}

/// Aggregated report returned by [`evaluate_prompt_mask_track`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PromptMaskTrackReport {
    /// Validated segmentation model identifier.
    pub model_id: String,
    /// Validated SPDX license identifier.
    pub spdx_license: String,
    /// Target frame width in pixels.
    pub width: u32,
    /// Target frame height in pixels.
    pub height: u32,
    /// Total frames planned for the shot.
    pub frame_count: usize,
    /// Number of oracle frames evaluated through optical-flow + guided filter.
    pub oracle_frames_evaluated: usize,
    /// Number of decoder invocations across the evaluated sequence.
    pub decoder_invocations: usize,
    /// Number of hard scene-cut re-keyframe resets detected.
    pub scene_cut_resets: usize,
    /// Second-pass SHA-256 content-addressed cache hits (proves deterministic cache reuse).
    pub cache_hits_on_replay: usize,
    /// True when exact `0-LSB` bypass was requested.
    pub zero_lsb_bypass: bool,
    /// Estimated mobile RAM footprint in bytes (`alpha strips + 12 B/px working buffers`).
    pub estimated_ram_bytes: usize,
    /// True when `estimated_ram_bytes <= 128 MiB`.
    pub ram_within_128mib: bool,
    /// First frame's SHA-256 hex digest (or deterministic bypass digest).
    pub root_alpha_sha256: String,
    /// Per-frame telemetry samples.
    pub frames: Vec<PromptMaskTrackFrameTelemetry>,
}

fn normalize_ascii_token(raw: &str) -> Option<String> {
    if !raw.is_ascii() {
        return None;
    }
    let cleaned: String = raw
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect();
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned)
    }
}

/// Fail-closed commercial-safe license firewall for Prompt-to-Mask models.
pub fn validate_prompt_mask_model_firewall(model_id: &str, license: &str) -> VfxResult<()> {
    let Some(norm_model) = normalize_ascii_token(model_id) else {
        return Err(VfxError::InvalidConfig {
            reason: "model_id must be non-empty ASCII",
        });
    };
    if !license.is_ascii() || license.trim().is_empty() {
        return Err(VfxError::InvalidConfig {
            reason: "license must be non-empty ASCII",
        });
    }
    let norm_lic = license.trim().to_ascii_lowercase();
    if !ALLOWED_LICENSES.contains(&norm_lic.as_str()) {
        return Err(VfxError::InvalidConfig {
            reason: "blocked non-commercial or copyleft license for Prompt-to-Mask",
        });
    }
    for blocked in BLOCKED_MODEL_TOKENS {
        if norm_model.contains(blocked) {
            return Err(VfxError::InvalidConfig {
                reason: "blocked non-commercial segmentation model (EdgeSAM/S-Lab/GPL/CC-BY-NC)",
            });
        }
    }
    if model_id.split(|c: char| !c.is_ascii_alphanumeric()).any(|seg| seg.eq_ignore_ascii_case("nc")) {
        return Err(VfxError::InvalidConfig {
            reason: "blocked non-commercial segmentation model token",
        });
    }
    if !(norm_model.starts_with("sam21")
        || norm_model.starts_with("sam2")
        || norm_model.starts_with("capstudiobilateral")
        || norm_model.starts_with("promptmask"))
    {
        return Err(VfxError::InvalidConfig {
            reason: "Prompt-to-Mask model must be SAM 2.1 Hiera-Tiny or bilateral offline backend",
        });
    }
    Ok(())
}

fn hex_encode_32(bytes: &[u8; 32]) -> String {
    let mut out = String::with_capacity(64);
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn synthesize_oracle_frames(count: usize, inject_scene_cut: bool) -> Vec<Vec<u8>> {
    let w = ORACLE_TILE_W as usize;
    let h = ORACLE_TILE_H as usize;
    let cut_idx = if inject_scene_cut && count >= 2 {
        count / 2
    } else {
        usize::MAX
    };
    let mut frames = Vec::with_capacity(count);
    for f in 0..count {
        let mut buf = vec![0u8; w * h * 4];
        let after_cut = f >= cut_idx;
        let cx = ((w as i32) / 2 + (f as i32 % 3) - 1).clamp(3, (w as i32) - 4);
        let cy = (h as i32) / 2;
        for y in 0..h {
            for x in 0..w {
                let idx = (y * w + x) * 4;
                let dx = x as i32 - cx;
                let dy = y as i32 - cy;
                let inside = dx * dx + dy * dy <= 16;
                let (r, g, b) = if after_cut {
                    if inside { (20, 40, 220) } else { (245, 240, 235) }
                } else if inside {
                    (235, 85, 45)
                } else {
                    (24, 30, 38)
                };
                buf[idx] = r;
                buf[idx + 1] = g;
                buf[idx + 2] = b;
                buf[idx + 3] = 255;
            }
        }
        frames.push(buf);
    }
    frames
}

/// Evaluates an offline Prompt-to-Mask temporal tracking shot, verifies the
/// commercial-safe license firewall and `<= 128 MiB` mobile RAM ceiling,
/// propagates R8 alpha strips through optical-flow + guided-filter refinement,
/// and verifies deterministic SHA-256 content-addressed cache replay.
pub fn evaluate_prompt_mask_track(cfg: &PromptMaskTrackConfig) -> VfxResult<PromptMaskTrackReport> {
    validate_prompt_mask_model_firewall(&cfg.model_id, &cfg.license)?;
    if cfg.width == 0
        || cfg.height == 0
        || cfg.width > MAX_PROMPT_MASK_TRACK_DIM
        || cfg.height > MAX_PROMPT_MASK_TRACK_DIM
    {
        return Err(VfxError::InvalidConfig {
            reason: "width and height must be within 1..=2048",
        });
    }
    if cfg.frame_count == 0 || cfg.frame_count > MAX_PROMPT_MASK_TRACK_FRAMES {
        return Err(VfxError::InvalidConfig {
            reason: "frame_count must be within 1..=240",
        });
    }
    if !cfg.point_x_norm.is_finite()
        || !cfg.point_y_norm.is_finite()
        || !(0.0..=1.0).contains(&cfg.point_x_norm)
        || !(0.0..=1.0).contains(&cfg.point_y_norm)
    {
        return Err(VfxError::InvalidConfig {
            reason: "point coordinates must be finite and within 0.0..=1.0",
        });
    }
    if !cfg.occlusion_reinvoke_ratio.is_finite()
        || cfg.occlusion_reinvoke_ratio <= 0.0
        || cfg.occlusion_reinvoke_ratio > 1.0
    {
        return Err(VfxError::InvalidConfig {
            reason: "occlusion_reinvoke_ratio must be finite and within (0.0, 1.0]",
        });
    }
    if cfg.guided_radius == 0 || cfg.guided_radius > 16 {
        return Err(VfxError::InvalidConfig {
            reason: "guided_radius must be within 1..=16",
        });
    }

    let px = (cfg.width as usize)
        .checked_mul(cfg.height as usize)
        .ok_or(VfxError::InvalidConfig {
            reason: "pixel count overflow",
        })?;
    let estimated_ram_bytes = px
        .checked_mul(cfg.frame_count)
        .and_then(|s| px.checked_mul(12).and_then(|w| s.checked_add(w)))
        .ok_or(VfxError::InvalidConfig {
            reason: "RAM budget calculation overflow",
        })?;
    if estimated_ram_bytes > MOBILE_PROMPT_MASK_RAM_CAP_BYTES {
        return Err(VfxError::InvalidConfig {
            reason: "estimated Prompt-to-Mask RAM exceeds 128 MiB mobile ceiling",
        });
    }

    let mut media_hasher = Sha256::new();
    media_hasher.update(b"capstudio-prompt-mask-track-v1\0");
    media_hasher.update(cfg.model_id.as_bytes());
    media_hasher.update(cfg.width.to_be_bytes());
    media_hasher.update(cfg.height.to_be_bytes());
    media_hasher.update((cfg.frame_count as u32).to_be_bytes());
    let media_digest = media_hasher.finalize();
    let mut media_sha256 = [0u8; 32];
    media_sha256.copy_from_slice(&media_digest);

    if cfg.bypass {
        return Ok(PromptMaskTrackReport {
            model_id: cfg.model_id.clone(),
            spdx_license: cfg.license.clone(),
            width: cfg.width,
            height: cfg.height,
            frame_count: cfg.frame_count,
            oracle_frames_evaluated: 0,
            decoder_invocations: 0,
            scene_cut_resets: 0,
            cache_hits_on_replay: 0,
            zero_lsb_bypass: true,
            estimated_ram_bytes,
            ram_within_128mib: true,
            root_alpha_sha256: hex_encode_32(&media_sha256),
            frames: Vec::new(),
        });
    }

    let oracle_count = cfg.frame_count.min(MAX_ORACLE_FRAMES);
    let owned_frames = synthesize_oracle_frames(oracle_count, cfg.scene_cut_reset);
    let frame_refs: Vec<&[u8]> = owned_frames.iter().map(Vec::as_slice).collect();

    let prompts = MaskPromptSet {
        points: vec![PromptPoint {
            x_norm: cfg.point_x_norm,
            y_norm: cfg.point_y_norm,
            label: if cfg.positive_prompt {
                PromptPointLabel::Foreground
            } else {
                PromptPointLabel::Background
            },
        }],
        boxes: Vec::new(),
    };
    let mask_cfg = PromptMaskConfig {
        guided: GuidedMatteConfig {
            radius: cfg.guided_radius.min(4),
            ..GuidedMatteConfig::default()
        },
        ..PromptMaskConfig::default()
    };
    let prop_cfg = PropagationConfig {
        occlusion_reinvoke_ratio: cfg.occlusion_reinvoke_ratio,
        ..PropagationConfig::default()
    };
    let backend = BilateralPromptDecoder;
    let mut cache = AlphaStripMemoryCache::with_capacity(oracle_count.max(16));

    let pass1 = propagate_prompt_masks(
        &media_sha256,
        &frame_refs,
        ORACLE_TILE_W,
        ORACLE_TILE_H,
        &prompts,
        &mask_cfg,
        &prop_cfg,
        &backend,
        &mut cache,
    )?;
    let pass2 = propagate_prompt_masks(
        &media_sha256,
        &frame_refs,
        ORACLE_TILE_W,
        ORACLE_TILE_H,
        &prompts,
        &mask_cfg,
        &prop_cfg,
        &backend,
        &mut cache,
    )?;

    let mut scene_cut_resets = 0usize;
    let mut frames = Vec::with_capacity(pass1.frames.len());
    for f in &pass1.frames {
        if matches!(f.reinvoked, Some(ReinvokeReason::SceneCut)) {
            scene_cut_resets += 1;
        }
        let sum_alpha: u64 = f.strip.data.iter().map(|&v| u64::from(v)).sum();
        let denom = (f.strip.data.len().max(1) as f64) * 255.0;
        frames.push(PromptMaskTrackFrameTelemetry {
            frame_index: f.frame_index,
            alpha_strip_sha256: hex_encode_32(&f.strip.key_sha256),
            foreground_coverage: (sum_alpha as f64 / denom) as f32,
            occluded_ratio: f.occluded_ratio,
            reinvoked: f.reinvoked.is_some(),
        });
    }
    let root_alpha_sha256 = frames
        .first()
        .map(|f| f.alpha_strip_sha256.clone())
        .unwrap_or_else(|| hex_encode_32(&media_sha256));

    Ok(PromptMaskTrackReport {
        model_id: cfg.model_id.clone(),
        spdx_license: cfg.license.clone(),
        width: cfg.width,
        height: cfg.height,
        frame_count: cfg.frame_count,
        oracle_frames_evaluated: oracle_count,
        decoder_invocations: pass1.reinvocation_count,
        scene_cut_resets,
        cache_hits_on_replay: pass2.cache_hits,
        zero_lsb_bypass: false,
        estimated_ram_bytes,
        ram_within_128mib: true,
        root_alpha_sha256,
        frames,
    })
}
