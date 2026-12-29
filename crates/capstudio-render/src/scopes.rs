// SPDX-License-Identifier: Apache-2.0

//! Deterministic, pure-Rust broadcast video scopes for 8-bit SDR (`RGBA8`) and
//! 10-bit/linear HDR (`RGBA32F`) frames: luma waveform, RGB parade, multi-channel
//! histogram, `Cb`/`Cr` vectorscope with I-line skin-tone alignment, and gamut
//! legality telemetry.

use serde::{Deserialize, Serialize};

use crate::error::{RenderError, RenderResult};

/// Minimum allowed horizontal column count for waveform and RGB parade scopes.
pub const MIN_SCOPE_COLUMNS: usize = 16;
/// Maximum allowed horizontal column count for waveform and RGB parade scopes.
pub const MAX_SCOPE_COLUMNS: usize = 256;
/// Minimum allowed bin count for per-channel histograms.
pub const MIN_HISTOGRAM_BINS: usize = 16;
/// Maximum allowed bin count for per-channel histograms.
pub const MAX_HISTOGRAM_BINS: usize = 256;
/// Minimum allowed grid dimension (`size x size`) for the `Cb`/`Cr` vectorscope.
pub const MIN_VECTORSCOPE_SIZE: usize = 16;
/// Maximum allowed grid dimension (`size x size`) for the `Cb`/`Cr` vectorscope.
pub const MAX_VECTORSCOPE_SIZE: usize = 128;
/// Maximum supported frame width or height in pixels (8K UHD guard).
pub const MAX_SCOPE_DIMENSION: u32 = 8_192;

const SKIN_TONE_I_LINE_DEG: f32 = 123.0;
const SKIN_TONE_TOLERANCE_DEG: f32 = 15.0;
const CHROMA_ACTIVITY_THRESHOLD: f32 = 0.03;

/// Broadcast color matrix used to derive luma (`Y'`) and chroma (`Cb`, `Cr`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScopeColorSpace {
    /// ITU-R BT.709 (SDR HDTV) luma/chroma matrix.
    #[default]
    Rec709,
    /// ITU-R BT.2020 (UHD/HDR) non-constant luminance luma/chroma matrix.
    Bt2020,
}

impl ScopeColorSpace {
    /// Returns `(Kr, Kg, Kb)` luma weights for this color space.
    #[must_use]
    pub const fn luma_weights(self) -> (f32, f32, f32) {
        match self {
            Self::Rec709 => (0.2126, 0.7152, 0.0722),
            Self::Bt2020 => (0.2627, 0.6780, 0.0593),
        }
    }

    /// Computes `(Y', Cb, Cr)` from normalized RGB (`Cb`/`Cr` lie in `[-0.5, 0.5]` for SDR).
    #[must_use]
    pub fn rgb_to_ycbcr(self, r: f32, g: f32, b: f32) -> (f32, f32, f32) {
        let (kr, kg, kb) = self.luma_weights();
        let y = kr * r + kg * g + kb * b;
        let cb = (b - y) / (2.0 * (1.0 - kb));
        let cr = (r - y) / (2.0 * (1.0 - kr));
        (y, cb, cr)
    }
}

/// Configuration for broadcast video scope analysis.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ScopeConfig {
    /// Horizontal column bins for luma waveform and RGB parade (`16..=256`).
    pub columns: usize,
    /// Intensity bins per channel for histograms (`16..=256`).
    pub bins: usize,
    /// Grid side length (`size x size`) for `Cb`/`Cr` vectorscope scatter (`16..=128`).
    pub vectorscope_size: usize,
    /// Color matrix (`Rec709` or `Bt2020`).
    pub color_space: ScopeColorSpace,
    /// Lower broadcast legal signal bound (normalized, e.g. `0.0` full or `16.0 / 255.0` studio).
    pub legal_range_min: f32,
    /// Upper broadcast legal signal bound (normalized, e.g. `1.0` full or `235.0 / 255.0` studio).
    pub legal_range_max: f32,
}

impl Default for ScopeConfig {
    fn default() -> Self {
        Self {
            columns: 64,
            bins: 256,
            vectorscope_size: 64,
            color_space: ScopeColorSpace::Rec709,
            legal_range_min: 0.0,
            legal_range_max: 1.0,
        }
    }
}

impl ScopeConfig {
    /// Returns a copy of this configuration with resolution fields clamped into valid bounds.
    #[must_use]
    pub fn clamped(self) -> Self {
        Self {
            columns: self.columns.clamp(MIN_SCOPE_COLUMNS, MAX_SCOPE_COLUMNS),
            bins: self.bins.clamp(MIN_HISTOGRAM_BINS, MAX_HISTOGRAM_BINS),
            vectorscope_size: self.vectorscope_size.clamp(MIN_VECTORSCOPE_SIZE, MAX_VECTORSCOPE_SIZE),
            ..self
        }
    }

    /// Validates all scope resolution and legal-range bounds fail-closed.
    pub fn validate(&self) -> RenderResult<()> {
        if !(MIN_SCOPE_COLUMNS..=MAX_SCOPE_COLUMNS).contains(&self.columns) {
            return Err(RenderError::InvalidArgument(format!("columns {} out of {MIN_SCOPE_COLUMNS}..={MAX_SCOPE_COLUMNS}", self.columns)));
        }
        if !(MIN_HISTOGRAM_BINS..=MAX_HISTOGRAM_BINS).contains(&self.bins) {
            return Err(RenderError::InvalidArgument(format!("bins {} out of {MIN_HISTOGRAM_BINS}..={MAX_HISTOGRAM_BINS}", self.bins)));
        }
        if !(MIN_VECTORSCOPE_SIZE..=MAX_VECTORSCOPE_SIZE).contains(&self.vectorscope_size) {
            return Err(RenderError::InvalidArgument(format!("vectorscope_size {} out of {MIN_VECTORSCOPE_SIZE}..={MAX_VECTORSCOPE_SIZE}", self.vectorscope_size)));
        }
        if !self.legal_range_min.is_finite() || !self.legal_range_max.is_finite() || self.legal_range_min >= self.legal_range_max {
            return Err(RenderError::InvalidArgument(format!(
                "invalid legal range [{}..{}]", self.legal_range_min, self.legal_range_max
            )));
        }
        Ok(())
    }
}

/// Single vertical column summary of the luma waveform in IRE (`0.0..=100.0` for SDR).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WaveformColumn {
    /// Minimum luma in IRE across pixels mapped to this column.
    pub min_ire: f32,
    /// Maximum luma in IRE across pixels mapped to this column.
    pub max_ire: f32,
    /// Mean luma in IRE across pixels mapped to this column.
    pub avg_ire: f32,
}

/// Single vertical column summary for one RGB parade channel (normalized signal).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ParadeColumn {
    /// Mean channel value in this column.
    pub avg: f32,
    /// Peak (maximum) channel value in this column.
    pub peak: f32,
}

/// Column-binned RGB parade profiles for red, green, and blue channels.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RgbParade {
    /// Red channel column-binned average and peak values.
    pub r: Vec<ParadeColumn>,
    /// Green channel column-binned average and peak values.
    pub g: Vec<ParadeColumn>,
    /// Blue channel column-binned average and peak values.
    pub b: Vec<ParadeColumn>,
}

/// Per-channel raw count and normalized intensity histograms spanning `[0.0, 1.0]`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScopeHistogram {
    /// Number of bins per channel.
    pub bins: usize,
    /// Raw pixel counts per bin for red.
    pub r_counts: Vec<u32>,
    /// Raw pixel counts per bin for green.
    pub g_counts: Vec<u32>,
    /// Raw pixel counts per bin for blue.
    pub b_counts: Vec<u32>,
    /// Raw pixel counts per bin for luma.
    pub luma_counts: Vec<u32>,
    /// Normalized pixel distribution (`0.0..=1.0`) for red.
    pub r_norm: Vec<f32>,
    /// Normalized pixel distribution (`0.0..=1.0`) for green.
    pub g_norm: Vec<f32>,
    /// Normalized pixel distribution (`0.0..=1.0`) for blue.
    pub b_norm: Vec<f32>,
    /// Normalized pixel distribution (`0.0..=1.0`) for luma.
    pub luma_norm: Vec<f32>,
}

/// `Cb`/`Cr` vectorscope scatter grid and chroma telemetry.
///
/// Row-major (`gy * size + gx`): `gx` increases with `+Cb` (`-0.5..=+0.5`),
/// and `gy` decreases with `+Cr` (`0` at `Cr = +0.5`, `size - 1` at `Cr = -0.5`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Vectorscope {
    /// Grid side length (`size x size`).
    pub size: usize,
    /// Row-major scatter density counts (`size * size` entries).
    pub density_grid: Vec<u32>,
    /// Percentage (`0.0..=100.0`) of chromatic pixels within `+/-15 deg` of the `123 deg` I-line.
    pub skin_tone_alignment_pct: f32,
    /// Peak chroma saturation magnitude (`max(2.0 * hypot(Cb, Cr))`; `0.0` for neutral gray).
    pub peak_saturation: f32,
}

/// Broadcast legal range and luminance summary statistics.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GamutStats {
    /// Percentage (`0.0..=100.0`) of pixels with any channel or luma below `legal_range_min`.
    pub below_legal_pct: f32,
    /// Percentage (`0.0..=100.0`) of pixels with any channel or luma above `legal_range_max`.
    pub above_legal_pct: f32,
    /// Peak pixel luma in IRE (`luma * 100.0`).
    pub peak_luma_ire: f32,
    /// Mean pixel luma in IRE (`mean_luma * 100.0`).
    pub avg_luma_ire: f32,
    /// `true` iff zero pixels fall below `legal_range_min` or above `legal_range_max`.
    pub broadcast_safe: bool,
}

/// Complete broadcast video scopes report for a single frame.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VideoScopesReport {
    /// Source frame width in pixels.
    pub width: u32,
    /// Source frame height in pixels.
    pub height: u32,
    /// Color matrix used for luma/chroma conversion.
    pub color_space: ScopeColorSpace,
    /// Column-binned luma waveform in IRE.
    pub luma_waveform: Vec<WaveformColumn>,
    /// Column-binned RGB parade waveforms.
    pub rgb_parade: RgbParade,
    /// Per-channel R, G, B, and luma histograms.
    pub histogram: ScopeHistogram,
    /// `Cb`/`Cr` vectorscope density grid and chroma metrics.
    pub vectorscope: Vectorscope,
    /// Broadcast legal range and luma statistics.
    pub gamut_stats: GamutStats,
}

fn validate_frame_len(width: u32, height: u32, actual_len: usize, label: &str) -> RenderResult<usize> {
    if width == 0 || height == 0 || width > MAX_SCOPE_DIMENSION || height > MAX_SCOPE_DIMENSION {
        return Err(RenderError::InvalidDimensions {
            width,
            height,
            reason: format!("scope dimensions must be within 1..={MAX_SCOPE_DIMENSION}"),
        });
    }
    let total_pixels = (width as usize).checked_mul(height as usize).ok_or_else(|| {
        RenderError::InvalidDimensions { width, height, reason: "pixel count overflow".to_string() }
    })?;
    let expected = total_pixels
        .checked_mul(4)
        .ok_or_else(|| RenderError::InvalidArgument(format!("{label} buffer size overflow")))?;
    if actual_len != expected {
        return Err(RenderError::InvalidArgument(format!(
            "{label} buffer length {actual_len} does not match {width}x{height}x4 ({expected})"
        )));
    }
    Ok(total_pixels)
}

#[inline]
fn value_to_bin(v: f32, bins: usize) -> usize {
    ((v.clamp(0.0, 1.0) * ((bins - 1) as f32)).round() as usize).min(bins - 1)
}

#[inline]
fn angular_diff_deg(a: f32, b: f32) -> f32 {
    let diff = (a - b).rem_euclid(360.0);
    if diff > 180.0 { 360.0 - diff } else { diff }
}

fn compute_scopes_inner<F>(
    width: u32,
    height: u32,
    total_pixels: usize,
    cfg: &ScopeConfig,
    pixel_rgb: F,
) -> VideoScopesReport
where
    F: Fn(usize) -> [f32; 3],
{
    let (w, h, bins, vs_size) = (width as usize, height as usize, cfg.bins, cfg.vectorscope_size);
    let mut r_counts = vec![0_u32; bins];
    let mut g_counts = vec![0_u32; bins];
    let mut b_counts = vec![0_u32; bins];
    let mut luma_counts = vec![0_u32; bins];
    let mut density_grid = vec![0_u32; vs_size * vs_size];

    let (mut below_legal, mut above_legal, mut chroma_pixels, mut skin_aligned) = (0_u64, 0_u64, 0_u64, 0_u64);
    let (mut peak_luma, mut peak_saturation, mut sum_luma) = (f32::NEG_INFINITY, 0.0_f32, 0.0_f64);
    let vs_scale = (vs_size - 1) as f32;

    // Precompute column membership per x so waveform & RGB parade fold into a single row-major pass.
    let cols = cfg.columns;
    let buckets = cols.min(w);
    let mut col_min_y = vec![f32::INFINITY; buckets];
    let mut col_max_y = vec![f32::NEG_INFINITY; buckets];
    let mut col_sum_y = vec![0.0_f64; buckets];
    let mut col_sum_r = vec![0.0_f64; buckets];
    let mut col_sum_g = vec![0.0_f64; buckets];
    let mut col_sum_b = vec![0.0_f64; buckets];
    let mut col_peak_r = vec![f32::NEG_INFINITY; buckets];
    let mut col_peak_g = vec![f32::NEG_INFINITY; buckets];
    let mut col_peak_b = vec![f32::NEG_INFINITY; buckets];
    let mut col_count = vec![0_u64; buckets];
    let x_to_bucket: Vec<usize> = (0..w).map(|x| ((x * buckets) / w).min(buckets - 1)).collect();

    for y_row in 0..h {
        let row_base = y_row * w;
        for (x, &bkt) in x_to_bucket.iter().enumerate() {
            let [r, g, b] = pixel_rgb(row_base + x);
            let (y, cb, cr) = cfg.color_space.rgb_to_ycbcr(r, g, b);

            r_counts[value_to_bin(r, bins)] += 1;
            g_counts[value_to_bin(g, bins)] += 1;
            b_counts[value_to_bin(b, bins)] += 1;
            luma_counts[value_to_bin(y, bins)] += 1;

            let gx = (((cb + 0.5).clamp(0.0, 1.0) * vs_scale).round() as usize).min(vs_size - 1);
            let gy = (((0.5 - cr).clamp(0.0, 1.0) * vs_scale).round() as usize).min(vs_size - 1);
            density_grid[gy * vs_size + gx] += 1;

            let chroma_mag = cb.hypot(cr);
            peak_saturation = peak_saturation.max(chroma_mag * 2.0);
            if chroma_mag >= CHROMA_ACTIVITY_THRESHOLD {
                chroma_pixels += 1;
                let angle_deg = cr.atan2(cb).to_degrees().rem_euclid(360.0);
                if angular_diff_deg(angle_deg, SKIN_TONE_I_LINE_DEG) <= SKIN_TONE_TOLERANCE_DEG {
                    skin_aligned += 1;
                }
            }
            if r < cfg.legal_range_min || g < cfg.legal_range_min || b < cfg.legal_range_min || y < cfg.legal_range_min {
                below_legal += 1;
            }
            if r > cfg.legal_range_max || g > cfg.legal_range_max || b > cfg.legal_range_max || y > cfg.legal_range_max {
                above_legal += 1;
            }
            peak_luma = peak_luma.max(y);
            sum_luma += f64::from(y);

            col_min_y[bkt] = col_min_y[bkt].min(y);
            col_max_y[bkt] = col_max_y[bkt].max(y);
            col_sum_y[bkt] += f64::from(y);
            col_sum_r[bkt] += f64::from(r);
            col_sum_g[bkt] += f64::from(g);
            col_sum_b[bkt] += f64::from(b);
            col_peak_r[bkt] = col_peak_r[bkt].max(r);
            col_peak_g[bkt] = col_peak_g[bkt].max(g);
            col_peak_b[bkt] = col_peak_b[bkt].max(b);
            col_count[bkt] += 1;
        }
    }

    let mut luma_waveform = Vec::with_capacity(cols);
    let (mut parade_r, mut parade_g, mut parade_b) = (
        Vec::with_capacity(cols),
        Vec::with_capacity(cols),
        Vec::with_capacity(cols),
    );
    for col in 0..cols {
        let bkt = if w >= cols { col } else { ((col * w) / cols).min(buckets - 1) };
        let inv_n = 1.0 / (col_count[bkt].max(1) as f64);
        luma_waveform.push(WaveformColumn { min_ire: col_min_y[bkt] * 100.0, max_ire: col_max_y[bkt] * 100.0, avg_ire: (col_sum_y[bkt] * inv_n) as f32 * 100.0 });
        parade_r.push(ParadeColumn { avg: (col_sum_r[bkt] * inv_n) as f32, peak: col_peak_r[bkt] });
        parade_g.push(ParadeColumn { avg: (col_sum_g[bkt] * inv_n) as f32, peak: col_peak_g[bkt] });
        parade_b.push(ParadeColumn { avg: (col_sum_b[bkt] * inv_n) as f32, peak: col_peak_b[bkt] });
    }

    let inv_total = 1.0 / (total_pixels as f32);
    let norm = |counts: &[u32]| -> Vec<f32> { counts.iter().map(|&c| (c as f32) * inv_total).collect() };
    let skin_tone_alignment_pct = if chroma_pixels == 0 { 0.0 } else { ((skin_aligned as f64 / chroma_pixels as f64) * 100.0) as f32 };
    let total_f64 = total_pixels as f64;

    VideoScopesReport {
        width,
        height,
        color_space: cfg.color_space,
        luma_waveform,
        rgb_parade: RgbParade { r: parade_r, g: parade_g, b: parade_b },
        histogram: ScopeHistogram {
            bins,
            r_norm: norm(&r_counts),
            g_norm: norm(&g_counts),
            b_norm: norm(&b_counts),
            luma_norm: norm(&luma_counts),
            r_counts,
            g_counts,
            b_counts,
            luma_counts,
        },
        vectorscope: Vectorscope { size: vs_size, density_grid, skin_tone_alignment_pct, peak_saturation },
        gamut_stats: GamutStats {
            below_legal_pct: ((below_legal as f64 / total_f64) * 100.0) as f32,
            above_legal_pct: ((above_legal as f64 / total_f64) * 100.0) as f32,
            peak_luma_ire: peak_luma * 100.0,
            avg_luma_ire: (sum_luma / total_f64) as f32 * 100.0,
            broadcast_safe: below_legal == 0 && above_legal == 0,
        },
    }
}

/// Computes deterministic broadcast video scopes for an 8-bit SDR `RGBA8` frame.
pub fn compute_scopes_rgba8(width: u32, height: u32, rgba: &[u8], cfg: &ScopeConfig) -> RenderResult<VideoScopesReport> {
    cfg.validate()?;
    let total_pixels = validate_frame_len(width, height, rgba.len(), "rgba8")?;
    Ok(compute_scopes_inner(width, height, total_pixels, cfg, |idx| {
        let base = idx * 4;
        [f32::from(rgba[base]) / 255.0, f32::from(rgba[base + 1]) / 255.0, f32::from(rgba[base + 2]) / 255.0]
    }))
}

/// Computes deterministic broadcast video scopes for a 32-bit float (`RGBA32F` / linear HDR) frame.
/// Rejects any non-finite (`NaN` / `Inf`) pixel component fail-closed.
pub fn compute_scopes_rgba32f(width: u32, height: u32, rgba: &[f32], cfg: &ScopeConfig) -> RenderResult<VideoScopesReport> {
    cfg.validate()?;
    let total_pixels = validate_frame_len(width, height, rgba.len(), "rgba32f")?;
    if rgba.iter().any(|v| !v.is_finite()) {
        return Err(RenderError::InvalidArgument("rgba32f buffer contains non-finite NaN/Inf values".to_string()));
    }
    Ok(compute_scopes_inner(width, height, total_pixels, cfg, |idx| {
        let base = idx * 4;
        [rgba[base], rgba[base + 1], rgba[base + 2]]
    }))
}
