// SPDX-License-Identifier: Apache-2.0

//! CPU math oracle helpers for HSL secondary qualification, power-window SDF masking,
//! and secondary color grading.

use crate::hsl_power_window::{
    HslPowerWindowGrade, HslQualifierUniforms, PowerWindowShape, PowerWindowUniforms,
};

#[inline]
pub(crate) fn bt709_luma(rgb: [f32; 3]) -> f32 {
    rgb[0] * 0.2126 + rgb[1] * 0.7152 + rgb[2] * 0.0722
}

#[inline]
pub(crate) fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub(crate) fn rgb_to_hsl(rgb: [f32; 3]) -> [f32; 3] {
    let max_c = rgb[0].max(rgb[1].max(rgb[2]));
    let min_c = rgb[0].min(rgb[1].min(rgb[2]));
    let delta = max_c - min_c;
    let l = 0.5 * (max_c + min_c);

    let mut h = 0.0_f32;
    let mut s = 0.0_f32;

    if delta > 1e-6 {
        let denom = (1.0 - (2.0 * l - 1.0).abs()).max(1e-6);
        s = (delta / denom).clamp(0.0, 1.0);

        if max_c == rgb[0] {
            let raw = (rgb[1] - rgb[2]) / delta;
            h = 60.0 * (raw - 6.0 * (raw / 6.0).floor());
        } else if max_c == rgb[1] {
            h = 60.0 * (((rgb[2] - rgb[0]) / delta) + 2.0);
        } else {
            h = 60.0 * (((rgb[0] - rgb[1]) / delta) + 4.0);
        }
        h -= 360.0 * (h / 360.0).floor();
    }

    [h, s, l]
}

#[inline]
pub(crate) fn circular_hue_distance_deg(a: f32, b: f32) -> f32 {
    let diff = (a - b).abs();
    let wrapped = diff - 360.0 * (diff / 360.0).floor();
    wrapped.min(360.0 - wrapped)
}

#[inline]
pub(crate) fn band_mask(value: f32, lo: f32, hi: f32, softness: f32) -> f32 {
    let s = softness.max(1e-4);
    let lo_edge = smoothstep(lo - s, lo, value);
    let hi_edge = 1.0 - smoothstep(hi, hi + s, value);
    (lo_edge * hi_edge).clamp(0.0, 1.0)
}

#[inline]
pub(crate) fn eval_qualifier(rgb: [f32; 3], q: &HslQualifierUniforms) -> f32 {
    if !q.enabled {
        return 1.0;
    }

    let hsl = rgb_to_hsl(rgb);
    let luma = bt709_luma(rgb);
    let hue_dist = circular_hue_distance_deg(hsl[0], q.hue_center_deg);
    let hue_soft = q.hue_softness_deg.max(1e-4);
    let hue_mask = 1.0 - smoothstep(q.hue_width_deg, q.hue_width_deg + hue_soft, hue_dist);
    let sat_mask = band_mask(hsl[1], q.sat_min, q.sat_max, q.sat_softness);
    let luma_mask = band_mask(luma, q.luma_min, q.luma_max, q.luma_softness);

    (hue_mask * sat_mask * luma_mask).clamp(0.0, 1.0)
}

#[inline]
pub(crate) fn eval_power_window(uv: [f32; 2], w: &PowerWindowUniforms) -> f32 {
    if w.shape == PowerWindowShape::None {
        return 1.0;
    }

    let dx = uv[0] - w.center_uv[0];
    let dy = uv[1] - w.center_uv[1];
    let c = (-w.rotation_rad).cos();
    let s = (-w.rotation_rad).sin();
    let nx = (dx * c - dy * s) / w.radii_uv[0];
    let ny = (dx * s + dy * c) / w.radii_uv[1];

    let sdf = match w.shape {
        PowerWindowShape::None => -1.0,
        PowerWindowShape::Ellipse => (nx * nx + ny * ny).sqrt() - 1.0,
        PowerWindowShape::LinearGradient => nx,
        PowerWindowShape::RoundedRect => {
            let r = w.corner_radius.clamp(0.0, 1.0);
            let qx = nx.abs() - (1.0 - r);
            let qy = ny.abs() - (1.0 - r);
            let outside_x = qx.max(0.0);
            let outside_y = qy.max(0.0);
            (outside_x * outside_x + outside_y * outside_y).sqrt() + qx.max(qy).min(0.0) - r
        }
    };

    let half_f = w.feather.max(1e-4) * 0.5;
    (1.0 - smoothstep(-half_f, half_f, sdf)).clamp(0.0, 1.0)
}

#[inline]
pub(crate) fn apply_secondary_grade(rgb: [f32; 3], grade: &HslPowerWindowGrade) -> [f32; 3] {
    let mut graded = [
        (rgb[0] * grade.gain_rgb[0] - 0.5) * grade.contrast + 0.5,
        (rgb[1] * grade.gain_rgb[1] - 0.5) * grade.contrast + 0.5,
        (rgb[2] * grade.gain_rgb[2] - 0.5) * grade.contrast + 0.5,
    ];
    let y = bt709_luma(graded);
    for c in &mut graded {
        *c = (y + (*c - y) * grade.saturation).clamp(0.0, 1.0);
    }
    graded
}
