// SPDX-License-Identifier: Apache-2.0
//! Bidirectional optical-flow temporal mask propagation with Brox/UnFlow
//! forward-backward cycle-consistency occlusion detection, hard scene-cut
//! re-invocation, and deterministic SHA-256 content-addressed R8 alpha caching.

use std::collections::HashMap;

use capstudio_shaders::{OpticalFlowConfig, estimate_optical_flow_rgba8};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::{VfxError, VfxResult};
use crate::prompt_mask::{
    MaskDecoderBackend, MaskPromptSet, PromptMaskConfig, R8AlphaStrip,
    generate_refined_keyframe_mask, validate_frame_rgba8,
};
use crate::scene_cut_detector::{SceneCutConfig, SceneCutKind, detect_scene_cuts_luma_rgba8};

/// Maximum frames propagated in a single shot (`600` frames ~= 20 s @ 30 fps).
pub const MAX_PROPAGATE_FRAMES: usize = 600;
/// Maximum cumulative R8 alpha bytes allocated in a single propagation batch (64 MiB).
pub const MAX_PROPAGATE_TOTAL_ALPHA_BYTES: usize = 64 * 1024 * 1024;

/// Upper bound for forward-backward cycle-consistency threshold in pixels.
pub const MAX_FB_THRESHOLD_PX: f32 = 16.0;

/// Canonical Brox/UnFlow cycle-consistency relative scaling constant (`gamma_1 = 0.01`).
pub const BROX_GAMMA_1: f32 = 0.01;

/// Canonical Brox/UnFlow cycle-consistency additive tolerance (`gamma_2 = 0.5`).
pub const BROX_GAMMA_2: f32 = 0.5;

/// Reason the segmentation decoder was re-invoked on a frame.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReinvokeReason {
    /// Frame 0 seed keyframe.
    InitialKeyframe,
    /// Hard scene cut detected by `scene_cut_detector`.
    SceneCut,
    /// Forward-backward occlusion ratio exceeded `occlusion_reinvoke_ratio`.
    OcclusionSpike {
        /// Fraction of pixels failing forward-backward consistency (`[0.0, 1.0]`).
        occluded_ratio: f32,
    },
}

/// Configuration for bidirectional optical-flow mask propagation.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PropagationConfig {
    /// Forward-backward consistency error ceiling in pixels (`(0.0, 16.0]`).
    pub fb_consistency_threshold_px: f32,
    /// Occluded pixel fraction triggering automatic decoder re-invocation (`(0.0, 1.0]`).
    pub occlusion_reinvoke_ratio: f32,
    /// Scene-cut detector configuration.
    pub scene_cut: SceneCutConfig,
    /// Optical-flow smoothness parameter (`[1.0, 50.0]`).
    pub flow_alpha: f32,
    /// Horn-Schunck iterations per pyramid level (`1..=64`).
    pub flow_iterations: u32,
    /// Gaussian pyramid depth (`1..=3`).
    pub pyramid_levels: u32,
    /// Maximum flow vector length in pixels (`[1.0, 64.0]`).
    pub max_flow_px: f32,
}

impl Default for PropagationConfig {
    fn default() -> Self {
        Self {
            fb_consistency_threshold_px: 1.5,
            occlusion_reinvoke_ratio: 0.15,
            scene_cut: SceneCutConfig::default(),
            flow_alpha: 12.0,
            flow_iterations: 16,
            pyramid_levels: 3,
            max_flow_px: 24.0,
        }
    }
}

impl PropagationConfig {
    /// Validate propagation settings fail-closed.
    pub fn validate(&self) -> VfxResult<()> {
        if !self.fb_consistency_threshold_px.is_finite()
            || self.fb_consistency_threshold_px <= 0.0
            || self.fb_consistency_threshold_px > MAX_FB_THRESHOLD_PX
        {
            return Err(VfxError::InvalidConfig {
                reason: "fb_consistency_threshold_px must be finite and in (0.0, 16.0]",
            });
        }
        if !self.occlusion_reinvoke_ratio.is_finite()
            || self.occlusion_reinvoke_ratio <= 0.0
            || self.occlusion_reinvoke_ratio > 1.0
        {
            return Err(VfxError::InvalidConfig {
                reason: "occlusion_reinvoke_ratio must be finite and in (0.0, 1.0]",
            });
        }
        Ok(())
    }
}

/// Per-frame propagated mask output and telemetry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropagatedFrameMask {
    /// Zero-based frame index.
    pub frame_index: u32,
    /// Content-addressed R8 alpha strip.
    pub strip: R8AlphaStrip,
    /// Fraction of pixels marked occluded (`[0.0, 1.0]`).
    pub occluded_ratio: f32,
    /// Mean forward-backward flow cycle error in pixels.
    pub mean_fb_error_px: f32,
    /// Set if the keyframe decoder was invoked instead of pure flow warp.
    pub reinvoked: Option<ReinvokeReason>,
}

/// Summary report returned by [`propagate_prompt_masks`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropagationReport {
    /// Output masks aligned with input frames.
    pub frames: Vec<PropagatedFrameMask>,
    /// Total number of decoder invocations (excluding frame 0 cache hits).
    pub reinvocation_count: usize,
    /// Number of frames served directly from the content-addressed SHA-256 cache.
    pub cache_hits: usize,
}

/// Bounded in-memory SHA-256 content-addressed cache for R8 alpha strips.
#[derive(Debug, Clone, Default)]
pub struct AlphaStripMemoryCache {
    entries: HashMap<[u8; 32], R8AlphaStrip>,
    max_entries: usize,
}

impl AlphaStripMemoryCache {
    /// Create a bounded cache holding at most `max_entries` R8 alpha strips.
    pub fn with_capacity(max_entries: usize) -> Self {
        Self {
            entries: HashMap::new(),
            max_entries: max_entries.max(1),
        }
    }

    /// Look up an immutable strip by its SHA-256 digest.
    pub fn get(&self, key: &[u8; 32]) -> Option<&R8AlphaStrip> {
        self.entries.get(key)
    }

    /// Insert an immutable strip, rejecting malformed dimensions/length and clearing oldest overflow.
    pub fn insert(&mut self, strip: R8AlphaStrip) {
        let Some(expected_len) = (strip.width as usize).checked_mul(strip.height as usize) else {
            return;
        };
        if strip.width == 0 || strip.height == 0 || strip.data.len() != expected_len {
            return;
        }
        if self.entries.len() >= self.max_entries
            && !self.entries.contains_key(&strip.key_sha256)
            && let Some(first_key) = self.entries.keys().next().copied()
        {
            self.entries.remove(&first_key);
        }
        self.entries.insert(strip.key_sha256, strip);
    }
}

/// Derive a deterministic domain-separated SHA-256 key for an R8 alpha strip.
pub fn derive_alpha_strip_sha256(
    media_sha256: &[u8; 32],
    frame_index: u32,
    width: u32,
    height: u32,
    prompts: &MaskPromptSet,
    config: &PromptMaskConfig,
    encoder_version: &str,
) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"capstudio-r8-alpha-v1\0");
    h.update(media_sha256);
    h.update(frame_index.to_be_bytes());
    h.update(width.to_be_bytes());
    h.update(height.to_be_bytes());
    h.update(config.coarse_sigma_color.to_bits().to_be_bytes());
    h.update(config.guided.radius.to_be_bytes());
    h.update(config.guided.eps.to_bits().to_be_bytes());
    h.update((prompts.points.len() as u32).to_be_bytes());
    for p in &prompts.points {
        h.update(p.x_norm.to_bits().to_be_bytes());
        h.update(p.y_norm.to_bits().to_be_bytes());
        h.update([p.label as u8]);
    }
    h.update((prompts.boxes.len() as u32).to_be_bytes());
    for b in &prompts.boxes {
        h.update(b.x_norm.to_bits().to_be_bytes());
        h.update(b.y_norm.to_bits().to_be_bytes());
        h.update(b.width_norm.to_bits().to_be_bytes());
        h.update(b.height_norm.to_bits().to_be_bytes());
    }
    h.update((encoder_version.len() as u32).to_be_bytes());
    h.update(encoder_version.as_bytes());
    let digest = h.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

/// Propagate interactive prompt masks across a sequence of RGBA8 frames using
/// bidirectional optical flow, forward-backward occlusion gating, scene-cut
/// detection, and SHA-256 content-addressed caching.
#[allow(clippy::too_many_arguments)]
pub fn propagate_prompt_masks(
    media_sha256: &[u8; 32],
    frames_rgba8: &[&[u8]],
    width: u32,
    height: u32,
    prompts: &MaskPromptSet,
    mask_cfg: &PromptMaskConfig,
    prop_cfg: &PropagationConfig,
    backend: &dyn MaskDecoderBackend,
    cache: &mut AlphaStripMemoryCache,
) -> VfxResult<PropagationReport> {
    if frames_rgba8.is_empty() || frames_rgba8.len() > MAX_PROPAGATE_FRAMES {
        return Err(VfxError::InvalidConfig {
            reason: "frames_rgba8 must have 1..=600 frames",
        });
    }
    prompts.validate()?;
    mask_cfg.validate()?;
    prop_cfg.validate()?;
    for frame in frames_rgba8 {
        validate_frame_rgba8(frame, width, height)?;
    }

    let scene_cuts = detect_scene_cuts_luma_rgba8(frames_rgba8, width, height, &prop_cfg.scene_cut)?;
    let hard_cut_frames: Vec<usize> = scene_cuts
        .iter()
        .filter(|e| e.kind == SceneCutKind::HardCut)
        .map(|e| e.frame_index as usize)
        .collect();

    let flow_cfg = OpticalFlowConfig {
        alpha: prop_cfg.flow_alpha,
        iterations: prop_cfg.flow_iterations,
        pyramid_levels: prop_cfg.pyramid_levels,
        max_flow_px: prop_cfg.max_flow_px,
        ..OpticalFlowConfig::default()
    };

    let w = width as usize;
    let h = height as usize;
    let pixel_count = w
        .checked_mul(h)
        .ok_or(VfxError::InvalidConfig { reason: "frame pixel count overflow" })?;
    let total_alpha_bytes = pixel_count
        .checked_mul(frames_rgba8.len())
        .ok_or(VfxError::InvalidConfig { reason: "propagation byte budget overflow" })?;
    if total_alpha_bytes > MAX_PROPAGATE_TOTAL_ALPHA_BYTES {
        return Err(VfxError::InvalidConfig {
            reason: "propagation batch exceeds 64 MiB cumulative R8 alpha memory budget",
        });
    }
    let mut out_frames = Vec::with_capacity(frames_rgba8.len());
    let mut reinvocation_count = 0usize;
    let mut cache_hits = 0usize;

    for (idx, &frame) in frames_rgba8.iter().enumerate() {
        let frame_u32 = idx as u32;
        let key = derive_alpha_strip_sha256(
            media_sha256,
            frame_u32,
            width,
            height,
            prompts,
            mask_cfg,
            "prompt-mask-v1",
        );
        if let Some(hit) = cache
            .get(&key)
            .filter(|h| h.width == width && h.height == height && h.data.len() == pixel_count)
        {
            cache_hits += 1;
            out_frames.push(PropagatedFrameMask {
                frame_index: frame_u32,
                strip: hit.clone(),
                occluded_ratio: 0.0,
                mean_fb_error_px: 0.0,
                reinvoked: None,
            });
            continue;
        }

        if idx == 0 {
            let data = generate_refined_keyframe_mask(frame, width, height, prompts, mask_cfg, backend)?;
            let strip = R8AlphaStrip {
                width,
                height,
                frame_index: frame_u32,
                data,
                key_sha256: key,
            };
            cache.insert(strip.clone());
            reinvocation_count += 1;
            out_frames.push(PropagatedFrameMask {
                frame_index: frame_u32,
                strip,
                occluded_ratio: 0.0,
                mean_fb_error_px: 0.0,
                reinvoked: Some(ReinvokeReason::InitialKeyframe),
            });
            continue;
        }

        if hard_cut_frames.contains(&idx) {
            let data = generate_refined_keyframe_mask(frame, width, height, prompts, mask_cfg, backend)?;
            let strip = R8AlphaStrip {
                width,
                height,
                frame_index: frame_u32,
                data,
                key_sha256: key,
            };
            cache.insert(strip.clone());
            reinvocation_count += 1;
            out_frames.push(PropagatedFrameMask {
                frame_index: frame_u32,
                strip,
                occluded_ratio: 1.0,
                mean_fb_error_px: prop_cfg.fb_consistency_threshold_px,
                reinvoked: Some(ReinvokeReason::SceneCut),
            });
            continue;
        }

        let prev_frame = frames_rgba8[idx - 1];
        let prev_alpha = &out_frames[idx - 1].strip.data;
        let (fwd_flow, _) = estimate_optical_flow_rgba8(prev_frame, frame, width, height, flow_cfg)
            .map_err(|_| VfxError::InvalidConfig {
                reason: "forward optical flow estimation failed",
            })?;
        let (bwd_flow, _) = estimate_optical_flow_rgba8(frame, prev_frame, width, height, flow_cfg)
            .map_err(|_| VfxError::InvalidConfig {
                reason: "backward optical flow estimation failed",
            })?;

        let mut warped = vec![0u8; pixel_count];
        let mut occluded = 0usize;
        let mut fb_err_sum = 0.0_f64;

        for y in 0..h {
            for x in 0..w {
                let p = y * w + x;
                // Backward warp from frame `idx` -> `idx - 1`: p_prev = p + bwd_flow[p]
                let bx = bwd_flow[p][0];
                let by = bwd_flow[p][1];
                let px = x as f32 + bx;
                let py = y as f32 + by;
                if !bx.is_finite()
                    || !by.is_finite()
                    || px < 0.0
                    || py < 0.0
                    || px >= w as f32
                    || py >= h as f32
                {
                    occluded += 1;
                    warped[p] = prev_alpha[p];
                    continue;
                }
                let ix = (px.round() as isize).clamp(0, w as isize - 1) as usize;
                let iy = (py.round() as isize).clamp(0, h as isize - 1) as usize;
                let q = iy * w + ix;
                let fx = fwd_flow[q][0];
                let fy = fwd_flow[q][1];
                if !fx.is_finite() || !fy.is_finite() {
                    occluded += 1;
                    warped[p] = prev_alpha[p];
                    continue;
                }
                let err_sq = (bx + fx) * (bx + fx) + (by + fy) * (by + fy);
                let err_px = err_sq.sqrt();
                fb_err_sum += f64::from(err_px);

                let mag_sq = bx * bx + by * by + fx * fx + fy * fy;
                let brox_thresh_sq = BROX_GAMMA_1 * mag_sq + BROX_GAMMA_2;
                let hard_thresh = prop_cfg.fb_consistency_threshold_px;
                if err_px > hard_thresh && err_sq > brox_thresh_sq {
                    occluded += 1;
                }
                warped[p] = prev_alpha[q];
            }
        }

        let occluded_ratio = occluded as f32 / pixel_count.max(1) as f32;
        let mean_fb_error_px = (fb_err_sum / pixel_count.max(1) as f64) as f32;

        let (final_data, reinvoked) = if occluded_ratio >= prop_cfg.occlusion_reinvoke_ratio {
            reinvocation_count += 1;
            let fresh =
                generate_refined_keyframe_mask(frame, width, height, prompts, mask_cfg, backend)?;
            (fresh, Some(ReinvokeReason::OcclusionSpike { occluded_ratio }))
        } else {
            (warped, None)
        };

        let strip = R8AlphaStrip {
            width,
            height,
            frame_index: frame_u32,
            data: final_data,
            key_sha256: key,
        };
        cache.insert(strip.clone());
        out_frames.push(PropagatedFrameMask {
            frame_index: frame_u32,
            strip,
            occluded_ratio,
            mean_fb_error_px,
            reinvoked,
        });
    }

    Ok(PropagationReport {
        frames: out_frames,
        reinvocation_count,
        cache_hits,
    })
}
