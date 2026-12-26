// SPDX-License-Identifier: Apache-2.0

//! Milestone 32.1 — Dual-Kawase Blur Pyramid, Angled Split-Screen Before/After Wipe &
//! Exposure Assist Overlay (False Color / Zebra Stripes) with `preview_only` Export Guard.

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};
use crate::registry::validate_wgsl_source;

/// Embedded WGSL source for the Dual-Kawase + Split-Screen Wipe + Exposure Assist shader.
pub const SPLIT_WIPE_KAWASE_WGSL: &str = include_str!("wgsl/split_wipe_kawase.wgsl");

/// Maximum supported frame dimension (8K UHD).
pub const MAX_SPLIT_WIPE_DIM: u32 = 7_680;
/// Maximum Dual-Kawase pyramid pass depth.
pub const MAX_KAWASE_PASSES: u32 = 5;
/// Maximum Dual-Kawase tap offset in pixels.
pub const MAX_KAWASE_OFFSET_PX: f32 = 8.0;

/// Exposure assist overlay mode (strictly preview-only; forbidden during export).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExposureOverlayMode {
    /// No exposure overlay.
    None = 0,
    /// Rec.709 IRE False Color zones (shadows/mid-gray/skin/highlights/clipping).
    FalseColor = 1,
    /// Diagonal Zebra hatch on high/low clipping thresholds.
    Zebra = 2,
}

/// Configuration for Dual-Kawase blur, split-screen A/B wipe, and exposure assist.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SplitWipeKawaseConfig {
    /// Normalized wipe origin X in `[0.0, 1.0]`.
    pub wipe_pos_x: f32,
    /// Normalized wipe origin Y in `[0.0, 1.0]`.
    pub wipe_pos_y: f32,
    /// Wipe plane angle in degrees (`0.0` = vertical split, `90.0` = horizontal split).
    pub wipe_angle_deg: f32,
    /// Divider line thickness in pixels (`0.0..=6.0`, preview-only).
    pub divider_px: f32,
    /// Number of Dual-Kawase blur pyramid passes on the After frame (`0..=5`; `0` = no blur).
    pub kawase_passes: u32,
    /// Dual-Kawase sample offset in pixels (`0.0..=8.0`).
    pub kawase_offset_px: f32,
    /// Exposure assist overlay mode (`None`, `FalseColor`, `Zebra`).
    pub overlay_mode: ExposureOverlayMode,
    /// High-luma zebra threshold (`0.50..=1.00`, default `0.95`).
    pub zebra_hi: f32,
    /// Low-luma zebra threshold (`0.00..=0.50`, default `0.02`).
    pub zebra_lo: f32,
    /// When `true`, enforces export isolation: strips overlays & divider line and returns pure graded/before output.
    pub export_mode: bool,
    /// When `true`, forces 0-LSB bit-exact passthrough of the `before` frame.
    pub bypass: bool,
}

impl Default for SplitWipeKawaseConfig {
    fn default() -> Self {
        Self {
            wipe_pos_x: 0.5,
            wipe_pos_y: 0.5,
            wipe_angle_deg: 0.0,
            divider_px: 1.5,
            kawase_passes: 0,
            kawase_offset_px: 1.0,
            overlay_mode: ExposureOverlayMode::None,
            zebra_hi: 0.95,
            zebra_lo: 0.02,
            export_mode: false,
            bypass: false,
        }
    }
}

impl SplitWipeKawaseConfig {
    /// Validates all parameters fail-closed.
    pub fn validate(&self) -> ShaderResult<()> {
        if !self.wipe_pos_x.is_finite() || !(0.0..=1.0).contains(&self.wipe_pos_x) {
            return Err(ShaderError::InvalidUniform {
                field: "wipe_pos_x",
                reason: "must be finite in [0.0, 1.0]".to_owned(),
            });
        }
        if !self.wipe_pos_y.is_finite() || !(0.0..=1.0).contains(&self.wipe_pos_y) {
            return Err(ShaderError::InvalidUniform {
                field: "wipe_pos_y",
                reason: "must be finite in [0.0, 1.0]".to_owned(),
            });
        }
        if !self.wipe_angle_deg.is_finite() || !(-360.0..=360.0).contains(&self.wipe_angle_deg) {
            return Err(ShaderError::InvalidUniform {
                field: "wipe_angle_deg",
                reason: "must be finite in [-360.0, 360.0]".to_owned(),
            });
        }
        if !self.divider_px.is_finite() || !(0.0..=6.0).contains(&self.divider_px) {
            return Err(ShaderError::InvalidUniform {
                field: "divider_px",
                reason: "must be finite in [0.0, 6.0]".to_owned(),
            });
        }
        if self.kawase_passes > MAX_KAWASE_PASSES {
            return Err(ShaderError::InvalidUniform {
                field: "kawase_passes",
                reason: format!("must be <= {MAX_KAWASE_PASSES}"),
            });
        }
        if !self.kawase_offset_px.is_finite()
            || !(0.0..=MAX_KAWASE_OFFSET_PX).contains(&self.kawase_offset_px)
        {
            return Err(ShaderError::InvalidUniform {
                field: "kawase_offset_px",
                reason: format!("must be finite in [0.0, {MAX_KAWASE_OFFSET_PX}]"),
            });
        }
        if !self.zebra_hi.is_finite()
            || !self.zebra_lo.is_finite()
            || !(0.50..=1.0).contains(&self.zebra_hi)
            || !(0.0..=0.50).contains(&self.zebra_lo)
            || self.zebra_lo >= self.zebra_hi
        {
            return Err(ShaderError::InvalidUniform {
                field: "zebra_hi",
                reason: "zebra thresholds must satisfy 0.0 <= lo <= 0.50 < hi <= 1.0".to_owned(),
            });
        }
        Ok(())
    }
}

/// Telemetry report returned by [`apply_split_wipe_kawase_rgba8`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SplitWipeKawaseReport {
    /// Processed width in pixels.
    pub width: u32,
    /// Processed height in pixels.
    pub height: u32,
    /// True when 0-LSB identity bypass fast-path ran.
    pub bit_exact_bypass: bool,
    /// True when export guard suppressed preview-only overlays & divider.
    pub export_overlay_suppressed: bool,
    /// Fraction of pixels in the After (B) side of the wipe.
    pub after_side_ratio: f32,
    /// Fraction of pixels exceeding `zebra_hi` luma clipping threshold.
    pub highlight_clip_ratio: f32,
    /// Fraction of pixels below `zebra_lo` shadow crush threshold.
    pub shadow_crush_ratio: f32,
}

/// Validates [`SPLIT_WIPE_KAWASE_WGSL`] with `naga` against strict WebGPU rules.
pub fn validate_split_wipe_kawase_wgsl() -> ShaderResult<()> {
    validate_wgsl_source("split_wipe_kawase", SPLIT_WIPE_KAWASE_WGSL)
}

#[inline]
fn sample_clamped(buf: &[f32], w: usize, h: usize, x: isize, y: isize) -> [f32; 4] {
    let cx = x.clamp(0, (w as isize) - 1) as usize;
    let cy = y.clamp(0, (h as isize) - 1) as usize;
    let idx = (cy * w + cx) * 4;
    [buf[idx], buf[idx + 1], buf[idx + 2], buf[idx + 3]]
}

/// Runs a 5-tap Dual-Kawase downsample + 8-tap upsample blur pass in linear-float RGBA.
fn dual_kawase_blur_rgba(src: &[u8], w: usize, h: usize, passes: u32, offset_px: f32) -> Vec<f32> {
    let mut cur: Vec<f32> = src.iter().map(|&b| f32::from(b) / 255.0).collect();
    if passes == 0 || offset_px <= 0.0 {
        return cur;
    }
    let mut next = vec![0.0_f32; cur.len()];
    let base_off = offset_px.round().max(1.0) as isize;
    for pass in 0..passes {
        let off = base_off * (1_isize << pass.min(3));
        // 5-tap downsample kernel: center=4, 4 diagonal corners=1, /8.0
        for y in 0..h as isize {
            for x in 0..w as isize {
                let c = sample_clamped(&cur, w, h, x, y);
                let c0 = sample_clamped(&cur, w, h, x - off, y - off);
                let c1 = sample_clamped(&cur, w, h, x + off, y - off);
                let c2 = sample_clamped(&cur, w, h, x - off, y + off);
                let c3 = sample_clamped(&cur, w, h, x + off, y + off);
                let dst = ((y as usize) * w + (x as usize)) * 4;
                for ch in 0..4 {
                    next[dst + ch] = (4.0 * c[ch] + c0[ch] + c1[ch] + c2[ch] + c3[ch]) * 0.125;
                }
            }
        }
        // 8-tap upsample kernel: 4 axis (±2o) weight 1, 4 diag (±o) weight 2, /12.0
        for y in 0..h as isize {
            for x in 0..w as isize {
                let a0 = sample_clamped(&next, w, h, x - 2 * off, y);
                let a1 = sample_clamped(&next, w, h, x + 2 * off, y);
                let a2 = sample_clamped(&next, w, h, x, y - 2 * off);
                let a3 = sample_clamped(&next, w, h, x, y + 2 * off);
                let d0 = sample_clamped(&next, w, h, x - off, y - off);
                let d1 = sample_clamped(&next, w, h, x + off, y - off);
                let d2 = sample_clamped(&next, w, h, x - off, y + off);
                let d3 = sample_clamped(&next, w, h, x + off, y + off);
                let dst = ((y as usize) * w + (x as usize)) * 4;
                for ch in 0..4 {
                    cur[dst + ch] = (a0[ch]
                        + a1[ch]
                        + a2[ch]
                        + a3[ch]
                        + 2.0 * (d0[ch] + d1[ch] + d2[ch] + d3[ch]))
                        / 12.0;
                }
            }
        }
    }
    cur
}

#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    if (edge1 - edge0).abs() < 1e-6 {
        return if x >= edge1 { 1.0 } else { 0.0 };
    }
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn false_color_ire(luma: f32) -> [f32; 3] {
    if luma < 0.05 {
        [0.28, 0.05, 0.55]
    } else if luma < 0.18 {
        [0.05, 0.32, 0.85]
    } else if luma < 0.45 {
        [0.10, 0.72, 0.25]
    } else if luma < 0.72 {
        [0.92, 0.62, 0.68]
    } else if luma < 0.92 {
        [0.96, 0.84, 0.12]
    } else {
        [0.95, 0.10, 0.10]
    }
}

/// Executes the CPU oracle for Dual-Kawase blur + angled A/B split-screen wipe + exposure assist.
pub fn apply_split_wipe_kawase_rgba8(
    before_rgba8: &[u8],
    after_rgba8: &[u8],
    width: u32,
    height: u32,
    config: &SplitWipeKawaseConfig,
) -> ShaderResult<(Vec<u8>, SplitWipeKawaseReport)> {
    config.validate()?;
    if width == 0 || height == 0 || width > MAX_SPLIT_WIPE_DIM || height > MAX_SPLIT_WIPE_DIM {
        return Err(ShaderError::InvalidBuffer {
            reason: format!("dimensions {width}x{height} out of 1..={MAX_SPLIT_WIPE_DIM}"),
        });
    }
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or_else(|| ShaderError::InvalidBuffer {
            reason: "buffer size overflow".to_owned(),
        })?;
    if before_rgba8.len() != expected || after_rgba8.len() != expected {
        return Err(ShaderError::InvalidBuffer {
            reason: format!(
                "expected {expected} bytes for both frames, got {} and {}",
                before_rgba8.len(),
                after_rgba8.len()
            ),
        });
    }

    // 0-LSB identity fast-path when bypass is enabled.
    if config.bypass {
        return Ok((
            before_rgba8.to_vec(),
            SplitWipeKawaseReport {
                width,
                height,
                bit_exact_bypass: true,
                export_overlay_suppressed: false,
                after_side_ratio: 0.0,
                highlight_clip_ratio: 0.0,
                shadow_crush_ratio: 0.0,
            },
        ));
    }

    let w = width as usize;
    let h = height as usize;
    let after_blur = dual_kawase_blur_rgba(
        after_rgba8,
        w,
        h,
        config.kawase_passes,
        config.kawase_offset_px,
    );

    let rad = config.wipe_angle_deg.to_radians();
    let nx = rad.cos();
    let ny = rad.sin();
    let ox = config.wipe_pos_x * width as f32;
    let oy = config.wipe_pos_y * height as f32;

    let mut out = vec![0_u8; expected];
    let mut after_count = 0_usize;
    let mut hi_clip = 0_usize;
    let mut lo_crush = 0_usize;
    let export_suppressed = config.export_mode
        && (config.overlay_mode != ExposureOverlayMode::None || config.divider_px > 0.0);

    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) * 4;
            let dist = ((x as f32 + 0.5) - ox) * nx + ((y as f32 + 0.5) - oy) * ny;
            let mask_b = smoothstep(-0.5, 0.5, dist);
            if mask_b >= 0.5 {
                after_count += 1;
            }
            let mut px = [
                (f32::from(before_rgba8[idx]) / 255.0) * (1.0 - mask_b)
                    + after_blur[idx] * mask_b,
                (f32::from(before_rgba8[idx + 1]) / 255.0) * (1.0 - mask_b)
                    + after_blur[idx + 1] * mask_b,
                (f32::from(before_rgba8[idx + 2]) / 255.0) * (1.0 - mask_b)
                    + after_blur[idx + 2] * mask_b,
                (f32::from(before_rgba8[idx + 3]) / 255.0) * (1.0 - mask_b)
                    + after_blur[idx + 3] * mask_b,
            ];

            let luma = 0.2126 * px[0] + 0.7152 * px[1] + 0.0722 * px[2];
            if luma >= config.zebra_hi {
                hi_clip += 1;
            }
            if luma <= config.zebra_lo {
                lo_crush += 1;
            }

            if !config.export_mode {
                match config.overlay_mode {
                    ExposureOverlayMode::None => {}
                    ExposureOverlayMode::FalseColor => {
                        let fc = false_color_ire(luma);
                        px[0] = fc[0];
                        px[1] = fc[1];
                        px[2] = fc[2];
                    }
                    ExposureOverlayMode::Zebra => {
                        let hi = luma >= config.zebra_hi;
                        let lo = luma <= config.zebra_lo;
                        if (hi || lo) && ((x + y) % 8 < 4) {
                            let col = if hi { [1.0, 0.15, 0.15] } else { [0.10, 0.55, 1.0] };
                            px[0] = col[0];
                            px[1] = col[1];
                            px[2] = col[2];
                        }
                    }
                }
                let div_half = config.divider_px * 0.5;
                if div_half > 0.0 && dist.abs() <= div_half + 0.5 {
                    let alpha = 1.0 - smoothstep(div_half - 0.5, div_half + 0.5, dist.abs());
                    for c in px.iter_mut().take(3) {
                        *c = *c * (1.0 - alpha) + alpha;
                    }
                }
            }

            for ch in 0..4 {
                out[idx + ch] = (px[ch].clamp(0.0, 1.0) * 255.0).round() as u8;
            }
        }
    }

    let total = (w * h) as f32;
    Ok((
        out,
        SplitWipeKawaseReport {
            width,
            height,
            bit_exact_bypass: false,
            export_overlay_suppressed: export_suppressed,
            after_side_ratio: after_count as f32 / total,
            highlight_clip_ratio: hi_clip as f32 / total,
            shadow_crush_ratio: lo_crush as f32 / total,
        },
    ))
}
