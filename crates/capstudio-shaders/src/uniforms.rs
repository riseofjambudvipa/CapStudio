// SPDX-License-Identifier: Apache-2.0

//! Uniform parameter structs and CPU-side Oklab MKL color-transfer helpers.

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};

/// GPU uniform layout for `chroma_key_despill.wgsl`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ChromaKeyUniforms {
    /// Linear sRGB key color (`[r, g, b]`, typically `[0.0, 0.72, 0.15]` for green screen).
    pub key_rgb: [f32; 3],
    /// Inner chroma distance below which pixels become fully transparent (`0.0..=1.0`).
    pub similarity: f32,
    /// Feather width added above `similarity` (`0.001..=1.0`).
    pub smoothness: f32,
    /// Despill suppression strength (`0.0..=1.5`).
    pub despill_strength: f32,
    /// Edge light-wrap intensity from background (`0.0..=1.0`).
    pub light_wrap_strength: f32,
    /// Edge softness multiplier (`0.0..=2.0`).
    pub edge_softness: f32,
}

impl Default for ChromaKeyUniforms {
    fn default() -> Self {
        Self {
            key_rgb: [0.0, 0.72, 0.15],
            similarity: 0.18,
            smoothness: 0.08,
            despill_strength: 0.85,
            light_wrap_strength: 0.25,
            edge_softness: 1.0,
        }
    }
}

impl ChromaKeyUniforms {
    /// Validates all fields are finite and within physically meaningful bounds.
    pub fn validate(&self) -> ShaderResult<()> {
        validate_vec3_unit("key_rgb", self.key_rgb)?;
        validate_range("similarity", self.similarity, 0.0, 1.0)?;
        validate_range("smoothness", self.smoothness, 0.001, 1.0)?;
        validate_range("despill_strength", self.despill_strength, 0.0, 1.5)?;
        validate_range("light_wrap_strength", self.light_wrap_strength, 0.0, 1.0)?;
        validate_range("edge_softness", self.edge_softness, 0.0, 2.0)?;
        Ok(())
    }
}

/// GPU uniform layout for `oklab_color_match.wgsl`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct OklabColorMatchUniforms {
    /// Mean `[L, a, b, 0.0]` of the source clip in Oklab space.
    pub src_mean: [f32; 4],
    /// Mean `[L, a, b, 0.0]` of the reference clip in Oklab space.
    pub dst_mean: [f32; 4],
    /// First row of the 3x3 MKL linear transfer matrix (`[m00, m01, m02, 0.0]`).
    pub mkl_row0: [f32; 4],
    /// Second row of the 3x3 MKL linear transfer matrix (`[m10, m11, m12, 0.0]`).
    pub mkl_row1: [f32; 4],
    /// Third row of the 3x3 MKL linear transfer matrix (`[m20, m21, m22, 0.0]`).
    pub mkl_row2: [f32; 4],
    /// Blend strength between original (`0.0`) and matched (`1.0`).
    pub strength: f32,
    /// Explicit 16-byte WGSL uniform alignment padding.
    pub _pad: [f32; 3],
}

impl Default for OklabColorMatchUniforms {
    fn default() -> Self {
        Self {
            src_mean: [0.5, 0.0, 0.0, 0.0],
            dst_mean: [0.5, 0.0, 0.0, 0.0],
            mkl_row0: [1.0, 0.0, 0.0, 0.0],
            mkl_row1: [0.0, 1.0, 0.0, 0.0],
            mkl_row2: [0.0, 0.0, 1.0, 0.0],
            strength: 1.0,
            _pad: [0.0; 3],
        }
    }
}

impl OklabColorMatchUniforms {
    /// Validates finiteness of all matrix/mean terms and `strength` in `[0.0, 1.0]`.
    pub fn validate(&self) -> ShaderResult<()> {
        for (name, v) in [
            ("src_mean", self.src_mean),
            ("dst_mean", self.dst_mean),
            ("mkl_row0", self.mkl_row0),
            ("mkl_row1", self.mkl_row1),
            ("mkl_row2", self.mkl_row2),
        ] {
            if v.iter().any(|x| !x.is_finite()) {
                return Err(ShaderError::InvalidUniform {
                    field: name,
                    reason: "contains non-finite float".to_string(),
                });
            }
        }
        validate_range("strength", self.strength, 0.0, 1.0)?;
        Ok(())
    }
}

/// GPU uniform layout for `virtual_relighting_25d.wgsl`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct VirtualRelightingUniforms {
    /// Key light direction `[x, y, z, 0.0]` (must be non-zero).
    pub light_dir: [f32; 4],
    /// Key light linear RGB color `[r, g, b, 1.0]`.
    pub light_color: [f32; 4],
    /// Finite-difference depth-to-normal gradient multiplier (`0.1..=20.0`).
    pub normal_strength: f32,
    /// Ambient fill intensity (`0.0..=2.0`).
    pub ambient_intensity: f32,
    /// Back-rim silhouette highlight intensity (`0.0..=2.0`).
    pub rim_intensity: f32,
    /// Blinn-Phong specular exponent (`1.0..=128.0`).
    pub specular_power: f32,
}

impl Default for VirtualRelightingUniforms {
    fn default() -> Self {
        Self {
            light_dir: [0.4, 0.5, 0.76, 0.0],
            light_color: [1.0, 0.96, 0.9, 1.0],
            normal_strength: 3.5,
            ambient_intensity: 0.35,
            rim_intensity: 0.45,
            specular_power: 24.0,
        }
    }
}

impl VirtualRelightingUniforms {
    /// Validates light direction magnitude and intensity bounds.
    pub fn validate(&self) -> ShaderResult<()> {
        if self.light_dir.iter().any(|x| !x.is_finite()) {
            return Err(ShaderError::InvalidUniform {
                field: "light_dir",
                reason: "contains non-finite float".to_string(),
            });
        }
        let mag_sq = self.light_dir[0] * self.light_dir[0]
            + self.light_dir[1] * self.light_dir[1]
            + self.light_dir[2] * self.light_dir[2];
        if mag_sq <= 1e-6 {
            return Err(ShaderError::InvalidUniform {
                field: "light_dir",
                reason: "light_dir must have non-zero magnitude".to_string(),
            });
        }
        if self.light_color.iter().any(|x| !x.is_finite() || *x < 0.0) {
            return Err(ShaderError::InvalidUniform {
                field: "light_color",
                reason: "light_color components must be finite and >= 0.0".to_string(),
            });
        }
        validate_range("normal_strength", self.normal_strength, 0.1, 20.0)?;
        validate_range("ambient_intensity", self.ambient_intensity, 0.0, 2.0)?;
        validate_range("rim_intensity", self.rim_intensity, 0.0, 2.0)?;
        validate_range("specular_power", self.specular_power, 1.0, 128.0)?;
        Ok(())
    }
}

/// Converts linear sRGB `[r, g, b]` to Oklab `[L, a, b]`.
#[must_use]
pub fn linear_srgb_to_oklab(rgb: [f32; 3]) -> [f32; 3] {
    let l = 0.412_221_47 * rgb[0] + 0.536_332_55 * rgb[1] + 0.051_445_995 * rgb[2];
    let m = 0.211_903_5 * rgb[0] + 0.680_699_5 * rgb[1] + 0.107_396_96 * rgb[2];
    let s = 0.088_302_46 * rgb[0] + 0.281_718_85 * rgb[1] + 0.629_978_7 * rgb[2];

    let l_ = l.max(0.0).cbrt();
    let m_ = m.max(0.0).cbrt();
    let s_ = s.max(0.0).cbrt();

    [
        0.210_454_26 * l_ + 0.793_617_8 * m_ - 0.004_072_047 * s_,
        1.977_998_5 * l_ - 2.428_592_2 * m_ + 0.450_593_7 * s_,
        0.025_904_037 * l_ + 0.782_771_77 * m_ - 0.808_675_77 * s_,
    ]
}

/// Converts Oklab `[L, a, b]` back to linear sRGB `[r, g, b]`.
#[must_use]
pub fn oklab_to_linear_srgb(lab: [f32; 3]) -> [f32; 3] {
    let l_ = lab[0] + 0.396_337_78 * lab[1] + 0.215_803_76 * lab[2];
    let m_ = lab[0] - 0.105_561_346 * lab[1] - 0.063_854_17 * lab[2];
    let s_ = lab[0] - 0.089_484_18 * lab[1] - 1.291_485_5 * lab[2];

    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;

    [
        4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s,
        -1.268_438 * l + 2.609_757_4 * m - 0.341_319_4 * s,
        -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s,
    ]
}

/// Computes diagonal-variance-matched Oklab MKL uniforms from source and reference linear sRGB samples.
pub fn compute_oklab_mkl_uniforms(
    source_rgb: &[[f32; 3]],
    reference_rgb: &[[f32; 3]],
    strength: f32,
) -> ShaderResult<OklabColorMatchUniforms> {
    if source_rgb.is_empty() || reference_rgb.is_empty() {
        return Err(ShaderError::InvalidUniform {
            field: "source_rgb",
            reason: "source and reference sample slices must not be empty".to_string(),
        });
    }
    validate_range("strength", strength, 0.0, 1.0)?;

    let (src_mean, src_std) = lab_mean_and_std(source_rgb);
    let (dst_mean, dst_std) = lab_mean_and_std(reference_rgb);

    let scale_l = safe_std_ratio(dst_std[0], src_std[0]);
    let scale_a = safe_std_ratio(dst_std[1], src_std[1]);
    let scale_b = safe_std_ratio(dst_std[2], src_std[2]);

    let uniforms = OklabColorMatchUniforms {
        src_mean: [src_mean[0], src_mean[1], src_mean[2], 0.0],
        dst_mean: [dst_mean[0], dst_mean[1], dst_mean[2], 0.0],
        mkl_row0: [scale_l, 0.0, 0.0, 0.0],
        mkl_row1: [0.0, scale_a, 0.0, 0.0],
        mkl_row2: [0.0, 0.0, scale_b, 0.0],
        strength,
        _pad: [0.0; 3],
    };
    uniforms.validate()?;
    Ok(uniforms)
}

fn lab_mean_and_std(samples: &[[f32; 3]]) -> ([f32; 3], [f32; 3]) {
    let n = samples.len() as f64;
    let mut sum = [0.0_f64; 3];
    let labs: Vec<[f32; 3]> = samples
        .iter()
        .map(|&rgb| {
            let lab = linear_srgb_to_oklab(rgb);
            sum[0] += f64::from(lab[0]);
            sum[1] += f64::from(lab[1]);
            sum[2] += f64::from(lab[2]);
            lab
        })
        .collect();

    let mean = [
        (sum[0] / n) as f32,
        (sum[1] / n) as f32,
        (sum[2] / n) as f32,
    ];

    let mut var = [0.0_f64; 3];
    for lab in labs {
        for c in 0..3 {
            let d = f64::from(lab[c] - mean[c]);
            var[c] += d * d;
        }
    }

    let std = [
        (var[0] / n).sqrt() as f32,
        (var[1] / n).sqrt() as f32,
        (var[2] / n).sqrt() as f32,
    ];
    (mean, std)
}

fn safe_std_ratio(dst_std: f32, src_std: f32) -> f32 {
    if src_std <= 1e-4 {
        1.0
    } else {
        (dst_std / src_std).clamp(0.25, 4.0)
    }
}

fn validate_vec3_unit(field: &'static str, v: [f32; 3]) -> ShaderResult<()> {
    for x in v {
        if !x.is_finite() || !(0.0..=1.0).contains(&x) {
            return Err(ShaderError::InvalidUniform {
                field,
                reason: "components must be finite and within [0.0, 1.0]".to_string(),
            });
        }
    }
    Ok(())
}

fn validate_range(field: &'static str, value: f32, min: f32, max: f32) -> ShaderResult<()> {
    if !value.is_finite() || value < min || value > max {
        return Err(ShaderError::InvalidUniform {
            field,
            reason: format!("value {value} must be finite and within [{min}, {max}]"),
        });
    }
    Ok(())
}
