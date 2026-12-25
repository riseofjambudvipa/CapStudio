// SPDX-License-Identifier: Apache-2.0

//! Viral Effects FX Pack (`M29.3`): `naga`-validated WGSL compute shader and deterministic
//! CPU RGBA8 reference oracle covering 10 high-demand creator effects with 0-LSB identity bypass:
//! VHS/CRT scanlines, Digital Glitch blocks, Handheld Camera Shake (`trauma^2`), Ghost/Echo
//! trail, Neon Sobel Edge Glow, Prism/Kaleidoscope, Pixelate/Mosaic Censor, Dreamy Soft Focus
//! (Orton), Directional RGB Chromatic Split, and Duotone/Posterize + CRT aperture grille.


use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};

/// Embedded WGSL compute shader source for the Viral Effects FX Pack.
pub const VIRAL_FX_PACK_WGSL: &str = include_str!("wgsl/viral_fx_pack.wgsl");

/// Maximum supported frame dimension for the CPU Viral FX reference oracle.
pub const MAX_VIRAL_FX_DIM: u32 = 8192;
/// Maximum kaleidoscope fold sectors.
pub const MAX_KALEIDOSCOPE_SECTORS: u32 = 16;
/// Maximum pixelate block size in pixels.
pub const MAX_PIXELATE_BLOCK_PX: f32 = 128.0;
/// Maximum directional RGB chromatic split in pixels.
pub const MAX_RGB_SPLIT_PX: f32 = 32.0;
/// Maximum posterize quantization levels.
pub const MAX_POSTERIZE_LEVELS: u32 = 32;

/// Named one-tap Viral FX presets for Creator Dashboard & CLI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ViralFxPreset {
    /// Clean 0-LSB identity bypass.
    None,
    /// Retro VHS camcorder with scanlines, tracking jitter, and chroma bleed.
    VhsRetro,
    /// Cyberpunk digital glitch block shift + RGB tear.
    CyberGlitch,
    /// High-energy handheld camera trauma shake.
    HandheldTrauma,
    /// Neon Sobel edge glow (cyan-magenta synthwave).
    NeonSynthwave,
    /// Dreamy Orton soft-focus glow.
    DreamyOrton,
    /// Prism kaleidoscope mirror fold.
    PrismKaleida,
    /// Mosaic privacy censor block.
    MosaicCensor,
    /// Duotone comic posterize with subtle CRT phosphor grille.
    DuotoneComic,
}

/// Complete uniform configuration for `apply_viral_fx_pack_rgba8`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ViralFxPackConfig {
    /// Playback timestamp in seconds for animated effects (`>= 0.0`).
    pub time_sec: f32,
    /// Deterministic PRNG seed.
    pub seed: u32,
    /// VHS/CRT scanlines + tracking noise strength (`0.0..=1.0`).
    pub vhs_amount: f32,
    /// Digital glitch row/block displacement strength (`0.0..=1.0`).
    pub glitch_amount: f32,
    /// Handheld camera shake trauma (`0.0..=1.0`, applied quadratically).
    pub shake_trauma: f32,
    /// Ghost/Echo directional trail strength (`0.0..=1.0`).
    pub echo_amount: f32,
    /// Neon Sobel edge glow strength (`0.0..=1.0`).
    pub neon_amount: f32,
    /// Neon edge tint RGB (`[0.0..=1.0; 3]`).
    pub neon_tint_rgb: [f32; 3],
    /// Prism kaleidoscope mirror sectors (`0` = off, `2..=16` = active).
    pub kaleidoscope_sectors: u32,
    /// Pixelate/mosaic block size (`<= 1.0` = off, `2.0..=128.0` = active).
    pub pixelate_block_px: f32,
    /// Dreamy Orton soft-focus amount (`0.0..=1.0`).
    pub dreamy_amount: f32,
    /// Directional RGB chromatic split offset in pixels (`0.0..=32.0`).
    pub rgb_split_px: f32,
    /// Directional RGB split angle in radians.
    pub rgb_split_angle_rad: f32,
    /// Duotone/posterize luma quantization levels (`0` = off, `2..=32` = active).
    pub posterize_levels: u32,
    /// Duotone shadow RGB (`[0.0..=1.0; 3]`).
    pub duotone_shadow_rgb: [f32; 3],
    /// Duotone highlight RGB (`[0.0..=1.0; 3]`).
    pub duotone_highlight_rgb: [f32; 3],
    /// CRT aperture grille intensity (`0.0..=1.0`).
    pub crt_grille_amount: f32,
}

impl Default for ViralFxPackConfig {
    fn default() -> Self {
        Self {
            time_sec: 0.0,
            seed: 42,
            vhs_amount: 0.0,
            glitch_amount: 0.0,
            shake_trauma: 0.0,
            echo_amount: 0.0,
            neon_amount: 0.0,
            neon_tint_rgb: [0.0, 0.95, 1.0],
            kaleidoscope_sectors: 0,
            pixelate_block_px: 0.0,
            dreamy_amount: 0.0,
            rgb_split_px: 0.0,
            rgb_split_angle_rad: 0.0,
            posterize_levels: 0,
            duotone_shadow_rgb: [0.06, 0.04, 0.18],
            duotone_highlight_rgb: [1.0, 0.85, 0.35],
            crt_grille_amount: 0.0,
        }
    }
}

impl ViralFxPackConfig {
    /// Builds a ready-to-use configuration from a named viral preset.
    #[must_use]
    pub fn from_preset(preset: ViralFxPreset, time_sec: f32) -> Self {
        let mut cfg = Self {
            time_sec: time_sec.max(0.0),
            ..Self::default()
        };
        match preset {
            ViralFxPreset::None => {}
            ViralFxPreset::VhsRetro => {
                cfg.vhs_amount = 0.72;
                cfg.crt_grille_amount = 0.35;
                cfg.rgb_split_px = 1.5;
            }
            ViralFxPreset::CyberGlitch => {
                cfg.glitch_amount = 0.80;
                cfg.rgb_split_px = 4.5;
                cfg.rgb_split_angle_rad = 0.15;
            }
            ViralFxPreset::HandheldTrauma => {
                cfg.shake_trauma = 0.65;
                cfg.echo_amount = 0.25;
            }
            ViralFxPreset::NeonSynthwave => {
                cfg.neon_amount = 0.85;
                cfg.neon_tint_rgb = [1.0, 0.12, 0.88];
                cfg.dreamy_amount = 0.25;
            }
            ViralFxPreset::DreamyOrton => {
                cfg.dreamy_amount = 0.70;
            }
            ViralFxPreset::PrismKaleida => {
                cfg.kaleidoscope_sectors = 6;
                cfg.rgb_split_px = 2.0;
            }
            ViralFxPreset::MosaicCensor => {
                cfg.pixelate_block_px = 12.0;
            }
            ViralFxPreset::DuotoneComic => {
                cfg.posterize_levels = 5;
                cfg.crt_grille_amount = 0.25;
            }
        }
        cfg
    }

    /// Returns `true` when all effects are neutral (triggers exact 0-LSB identity bypass).
    #[must_use]
    pub fn is_identity(&self) -> bool {
        self.vhs_amount == 0.0
            && self.glitch_amount == 0.0
            && self.shake_trauma == 0.0
            && self.echo_amount == 0.0
            && self.neon_amount == 0.0
            && self.kaleidoscope_sectors < 2
            && self.pixelate_block_px <= 1.0
            && self.dreamy_amount == 0.0
            && self.rgb_split_px == 0.0
            && self.posterize_levels < 2
            && self.crt_grille_amount == 0.0
    }

    /// Counts how many distinct effects are active in this stack.
    #[must_use]
    pub fn active_effect_count(&self) -> usize {
        let flags = [
            self.vhs_amount > 0.0,
            self.glitch_amount > 0.0,
            self.shake_trauma > 0.0,
            self.echo_amount > 0.0,
            self.neon_amount > 0.0,
            self.kaleidoscope_sectors >= 2,
            self.pixelate_block_px > 1.0,
            self.dreamy_amount > 0.0,
            self.rgb_split_px > 0.0,
            self.posterize_levels >= 2 || self.crt_grille_amount > 0.0,
        ];
        flags.into_iter().filter(|&b| b).count()
    }

    /// Validates all parameters fail-closed.
    pub fn validate(&self) -> ShaderResult<()> {
        let unit = [
            self.vhs_amount,
            self.glitch_amount,
            self.shake_trauma,
            self.echo_amount,
            self.neon_amount,
            self.dreamy_amount,
            self.crt_grille_amount,
        ];
        if unit.iter().any(|&v| !v.is_finite() || !(0.0..=1.0).contains(&v)) {
            return Err(ShaderError::InvalidUniform {
                field: "viral_fx_pack",
                reason: "viral fx unit intensities must be finite and in 0.0..=1.0".to_owned(),
            });
        }
        if !self.time_sec.is_finite() || self.time_sec < 0.0 {
            return Err(ShaderError::InvalidUniform {
                field: "viral_fx_pack",
                reason: "time_sec must be finite and >= 0.0".to_owned(),
            });
        }
        if self.kaleidoscope_sectors > MAX_KALEIDOSCOPE_SECTORS
            || self.kaleidoscope_sectors == 1
        {
            return Err(ShaderError::InvalidUniform {
                field: "viral_fx_pack",
                reason: "kaleidoscope_sectors must be 0 or in 2..=16".to_owned(),
            });
        }
        if !self.pixelate_block_px.is_finite()
            || !(0.0..=MAX_PIXELATE_BLOCK_PX).contains(&self.pixelate_block_px)
        {
            return Err(ShaderError::InvalidUniform {
                field: "viral_fx_pack",
                reason: "pixelate_block_px must be in 0.0..=128.0".to_owned(),
            });
        }
        if !self.rgb_split_px.is_finite()
            || !(0.0..=MAX_RGB_SPLIT_PX).contains(&self.rgb_split_px)
        {
            return Err(ShaderError::InvalidUniform {
                field: "viral_fx_pack",
                reason: "rgb_split_px must be in 0.0..=32.0".to_owned(),
            });
        }
        if !self.rgb_split_angle_rad.is_finite() {
            return Err(ShaderError::InvalidUniform {
                field: "viral_fx_pack",
                reason: "rgb_split_angle_rad must be finite".to_owned(),
            });
        }
        if self.posterize_levels > MAX_POSTERIZE_LEVELS || self.posterize_levels == 1 {
            return Err(ShaderError::InvalidUniform {
                field: "viral_fx_pack",
                reason: "posterize_levels must be 0 or in 2..=32".to_owned(),
            });
        }
        for rgb in [self.neon_tint_rgb, self.duotone_shadow_rgb, self.duotone_highlight_rgb] {
            if rgb.iter().any(|&c| !c.is_finite() || !(0.0..=1.0).contains(&c)) {
                return Err(ShaderError::InvalidUniform {
                field: "viral_fx_pack",
                    reason: "viral fx RGB tint components must be in 0.0..=1.0".to_owned(),
                });
            }
        }
        Ok(())
    }
}

/// Telemetry returned by `apply_viral_fx_pack_rgba8`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ViralFxPackReport {
    /// Output frame width.
    pub width: u32,
    /// Output frame height.
    pub height: u32,
    /// Number of active effects applied (`0..=10`).
    pub active_effect_count: usize,
    /// Whether the 0-LSB identity bypass path was taken.
    pub identity_bypass: bool,
    /// Mean absolute RGB channel delta (`0.0..=255.0`) vs input frame.
    pub mean_abs_delta_rgb: f32,
}

