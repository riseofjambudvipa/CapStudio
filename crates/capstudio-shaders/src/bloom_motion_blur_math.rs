// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust linear-light math helpers for M27.1 physical anamorphic bloom,
//! soft-knee threshold glow, and directional shutter motion blur.

use crate::color_wheels_math::{linear_to_srgb_f32, srgb_to_linear_f32};

/// Computes ITU-R BT.709 relative luminance for a linear RGB triplet.
#[inline]
#[must_use]
pub fn rec709_luma_f32(rgb: [f32; 3]) -> f32 {
    0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]
}

/// Applies a `C^1`-continuous quadratic soft-knee bright-pass filter in linear light.
///
/// Pixels with Rec. 709 luma below `threshold - knee` contribute exactly `0.0`.
/// Between `threshold - knee` and `threshold + knee` the response transitions smoothly
/// along a quadratic ramp, and above `threshold + knee` it matches linear excess luma.
#[inline]
#[must_use]
pub fn extract_bright_soft_knee(rgb: [f32; 3], threshold: f32, knee: f32) -> [f32; 3] {
    let br = rec709_luma_f32(rgb).max(0.0);
    if br <= 1.0e-6 {
        return [0.0, 0.0, 0.0];
    }
    let contrib = if knee > 1.0e-6 {
        let soft = (br - threshold + knee).clamp(0.0, 2.0 * knee);
        let soft_term = (soft * soft) / (4.0 * knee);
        soft_term.max(br - threshold).max(0.0)
    } else {
        (br - threshold).max(0.0)
    };
    let weight = contrib / br;
    [rgb[0] * weight, rgb[1] * weight, rgb[2] * weight]
}

/// Maximum supported 1D Gaussian kernel radius in pixels to prevent overflow and OOM.
pub const MAX_GAUSSIAN_RADIUS_PX: u32 = 1024;

/// Builds a separable, unit-energy 1D Gaussian kernel of length `2 * radius_px + 1`
/// (clamped to [`MAX_GAUSSIAN_RADIUS_PX`]).
///
/// When `radius_px == 0`, returns the single-tap identity kernel `[1.0]`.
#[must_use]
pub fn build_gaussian_kernel_1d(radius_px: u32) -> Vec<f32> {
    if radius_px == 0 {
        return vec![1.0];
    }
    let clamped = radius_px.min(MAX_GAUSSIAN_RADIUS_PX);
    let r = clamped as i32;
    let sigma = (clamped as f32 / 2.5).max(0.5);
    let inv_two_sigma2 = 1.0 / (2.0 * sigma * sigma);
    let cap = (clamped as usize).saturating_mul(2).saturating_add(1);
    let mut weights = Vec::with_capacity(cap);
    let mut sum = 0.0_f32;
    for k in -r..=r {
        let kf = k as f32;
        let w = (-kf * kf * inv_two_sigma2).exp();
        weights.push(w);
        sum += w;
    }
    if sum > 0.0 {
        let inv_sum = 1.0 / sum;
        for w in &mut weights {
            *w *= inv_sum;
        }
    }
    weights
}

/// Computes the integer horizontal pixel offset for an anamorphic bloom tap `k`.
#[inline]
#[must_use]
pub fn anamorphic_tap_offset(k: i32, anamorphic_ratio: f32) -> i32 {
    (k as f32 * anamorphic_ratio).round() as i32
}

/// Loads a pixel from a tightly packed linear RGB slice with edge clamping.
#[inline]
#[must_use]
pub fn load_clamped_rgb(buf: &[[f32; 3]], width: u32, height: u32, x: i32, y: i32) -> [f32; 3] {
    let Some(expected) = (width as usize).checked_mul(height as usize) else {
        return [0.0, 0.0, 0.0];
    };
    if width == 0 || height == 0 || buf.len() < expected {
        return [0.0, 0.0, 0.0];
    }
    let max_x = i64::from(width.saturating_sub(1));
    let max_y = i64::from(height.saturating_sub(1));
    let cx = i64::from(x).clamp(0, max_x) as usize;
    let cy = i64::from(y).clamp(0, max_y) as usize;
    cy.checked_mul(width as usize)
        .and_then(|row| row.checked_add(cx))
        .and_then(|idx| buf.get(idx).copied())
        .unwrap_or([0.0, 0.0, 0.0])
}

/// Bilinearly samples a tightly packed linear RGB buffer at floating-point coordinates
/// `(x, y)` with border clamping.
#[must_use]
pub fn sample_bilinear_clamped(
    buf: &[[f32; 3]],
    width: u32,
    height: u32,
    x: f32,
    y: f32,
) -> [f32; 3] {
    if width == 0 || height == 0 || buf.is_empty() {
        return [0.0, 0.0, 0.0];
    }
    let max_x = (width - 1) as f32;
    let max_y = (height - 1) as f32;
    let cx = x.clamp(0.0, max_x);
    let cy = y.clamp(0.0, max_y);

    let x0 = cx.floor() as i32;
    let y0 = cy.floor() as i32;
    let x1 = (x0 + 1).min(width as i32 - 1);
    let y1 = (y0 + 1).min(height as i32 - 1);

    let fx = cx - x0 as f32;
    let fy = cy - y0 as f32;

    let p00 = load_clamped_rgb(buf, width, height, x0, y0);
    let p10 = load_clamped_rgb(buf, width, height, x1, y0);
    let p01 = load_clamped_rgb(buf, width, height, x0, y1);
    let p11 = load_clamped_rgb(buf, width, height, x1, y1);

    let mut out = [0.0_f32; 3];
    for c in 0..3 {
        let top = p00[c] + (p10[c] - p00[c]) * fx;
        let bot = p01[c] + (p11[c] - p01[c]) * fx;
        out[c] = top + (bot - top) * fy;
    }
    out
}

/// Evaluates directional shutter motion blur centered at `(x, y)` using uniform
/// normalized shutter offsets `t_i = i / (N - 1) - 0.5`.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn sample_shutter_blur(
    buf: &[[f32; 3]],
    width: u32,
    height: u32,
    x: u32,
    y: u32,
    length_px: f32,
    angle_rad: f32,
    samples: u32,
) -> [f32; 3] {
    if samples <= 1 || length_px <= 1.0e-6 {
        return load_clamped_rgb(buf, width, height, x as i32, y as i32);
    }
    let dx = angle_rad.cos() * length_px;
    let dy = angle_rad.sin() * length_px;
    let denom = (samples - 1) as f32;
    let mut acc = [0.0_f32; 3];
    for i in 0..samples {
        let t = (i as f32 / denom) - 0.5;
        let sx = x as f32 + dx * t;
        let sy = y as f32 + dy * t;
        let s = sample_bilinear_clamped(buf, width, height, sx, sy);
        acc[0] += s[0];
        acc[1] += s[1];
        acc[2] += s[2];
    }
    let inv_n = 1.0 / samples as f32;
    [acc[0] * inv_n, acc[1] * inv_n, acc[2] * inv_n]
}

/// Decodes an RGBA8 buffer into linear-light RGB triplets (discarding alpha into caller storage).
#[must_use]
pub fn rgba8_to_linear_rgb_buf(rgba8: &[u8]) -> Vec<[f32; 3]> {
    let pixel_count = rgba8.len() / 4;
    let mut out = Vec::with_capacity(pixel_count);
    for px in rgba8.as_chunks::<4>().0 {
        out.push([
            srgb_to_linear_f32(f32::from(px[0]) / 255.0),
            srgb_to_linear_f32(f32::from(px[1]) / 255.0),
            srgb_to_linear_f32(f32::from(px[2]) / 255.0),
        ]);
    }
    out
}

/// Encodes linear-light RGB triplets back into RGBA8 while preserving original alpha bytes.
#[must_use]
pub fn linear_rgb_to_rgba8_buf(linear_rgb: &[[f32; 3]], original_rgba8: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(original_rgba8.len());
    for (rgb, orig) in linear_rgb.iter().zip(original_rgba8.as_chunks::<4>().0) {
        let r = (linear_to_srgb_f32(rgb[0]) * 255.0).round().clamp(0.0, 255.0) as u8;
        let g = (linear_to_srgb_f32(rgb[1]) * 255.0).round().clamp(0.0, 255.0) as u8;
        let b = (linear_to_srgb_f32(rgb[2]) * 255.0).round().clamp(0.0, 255.0) as u8;
        out.push(r);
        out.push(g);
        out.push(b);
        out.push(orig[3]);
    }
    out
}

/// Runs a separable anamorphic 2D Gaussian blur (horizontal stretched pass followed by
/// standard vertical pass) over a linear RGB buffer.
#[must_use]
pub fn convolve_anamorphic_gaussian(
    src: &[[f32; 3]],
    width: u32,
    height: u32,
    radius_px: u32,
    anamorphic_ratio: f32,
) -> Vec<[f32; 3]> {
    let kernel = build_gaussian_kernel_1d(radius_px);
    if radius_px == 0 {
        return src.to_vec();
    }
    let w = width as usize;
    let h = height as usize;
    let r = radius_px as i32;

    let mut temp = vec![[0.0_f32; 3]; src.len()];
    for y in 0..h {
        let yi = y as i32;
        for x in 0..w {
            let xi = x as i32;
            let mut acc = [0.0_f32; 3];
            for (idx, &weight) in kernel.iter().enumerate() {
                let k = idx as i32 - r;
                let off_x = anamorphic_tap_offset(k, anamorphic_ratio);
                let p = load_clamped_rgb(src, width, height, xi + off_x, yi);
                acc[0] += p[0] * weight;
                acc[1] += p[1] * weight;
                acc[2] += p[2] * weight;
            }
            temp[y * w + x] = acc;
        }
    }

    let mut dst = vec![[0.0_f32; 3]; src.len()];
    for y in 0..h {
        let yi = y as i32;
        for x in 0..w {
            let xi = x as i32;
            let mut acc = [0.0_f32; 3];
            for (idx, &weight) in kernel.iter().enumerate() {
                let k = idx as i32 - r;
                let p = load_clamped_rgb(&temp, width, height, xi, yi + k);
                acc[0] += p[0] * weight;
                acc[1] += p[1] * weight;
                acc[2] += p[2] * weight;
            }
            dst[y * w + x] = acc;
        }
    }
    dst
}
