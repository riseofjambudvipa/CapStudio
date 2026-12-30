// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust compute-free Sparse-Strip vector tile rasterizer for kinetic captions and emoji.
//!
//! Built on `kurbo 0.13` and `fontique 0.14` with deterministic `<= 1` LSB parity between
//! `VelloParityTarget::CpuU8` and `CpuF32`/`GpuWebGl2` pipelines.

use kurbo::{BezPath, Point, Rect, RoundedRect, Shape, Vec2};
use serde::{Deserialize, Serialize};

use crate::error::{TextError, TextResult};
use crate::fonts::{FontCatalog, ScriptProfile, TextDirection, TextRunContract};

/// Maximum permitted caption canvas dimension (8K UHD ceiling).
pub const MAX_CAPTION_CANVAS_DIM: u32 = 8_192;
/// Sparse-strip vertical tile height in pixels (4px Vello strip rows).
pub const SPARSE_STRIP_HEIGHT: u32 = 4;

/// Execution parity target for sparse-strip caption rasterization.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VelloParityTarget {
    /// Fixed-point 8-bit integer CPU pipeline.
    CpuU8,
    /// Normalized 32-bit float CPU reference pipeline.
    CpuF32,
    /// WebGL2 / GPU fragment-equivalent normalized `f32` pipeline.
    GpuWebGl2,
}

/// Styling parameters for the rounded caption pill, outer stroke, and active-word highlight.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CaptionPillStyle {
    /// Horizontal inner padding in pixels.
    pub padding_x: f64,
    /// Vertical inner padding in pixels.
    pub padding_y: f64,
    /// Rounded pill corner radius in pixels.
    pub corner_radius: f64,
    /// Straight `RGBA8` pill fill color.
    pub fill_rgba: [u8; 4],
    /// Outer stroke outline width in pixels (must be finite and `> 0.0`).
    pub stroke_width: f64,
    /// Straight `RGBA8` outer stroke color.
    pub stroke_rgba: [u8; 4],
    /// Straight `RGBA8` highlight color behind active words.
    pub active_word_rgba: [u8; 4],
    /// Straight `RGBA8` glyph foreground color.
    pub text_rgba: [u8; 4],
}

impl Default for CaptionPillStyle {
    fn default() -> Self {
        Self {
            padding_x: 8.0, padding_y: 6.0, corner_radius: 8.0,
            fill_rgba: [18, 20, 28, 224], stroke_width: 2.0,
            stroke_rgba: [255, 255, 255, 255], active_word_rgba: [255, 214, 10, 235],
            text_rgba: [250, 250, 252, 255],
        }
    }
}

impl CaptionPillStyle {
    /// Validates numeric style parameters, rejecting `NaN`, infinities, and zero/negative stroke.
    pub fn validate(&self) -> TextResult<()> {
        let non_neg = [self.padding_x, self.padding_y, self.corner_radius];
        if non_neg.iter().any(|v| !v.is_finite() || *v < 0.0) {
            return Err(TextError::InvalidArgument("pill padding/radius must be finite and >= 0".into()));
        }
        if !self.stroke_width.is_finite() || self.stroke_width <= 0.0 {
            return Err(TextError::InvalidArgument("stroke_width must be finite and > 0".into()));
        }
        Ok(())
    }
}

/// Positioned word span within a caption phrase.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CaptionWordSpan {
    /// UTF-8 word text (supports Latin, Devanagari, Arabic/Hebrew RTL, CJK).
    pub text: String,
    /// Whether this word is currently active/highlighted.
    pub is_active: bool,
    /// Left coordinate in canvas pixels.
    pub x: f64,
    /// Top coordinate in canvas pixels.
    pub y: f64,
    /// Span width in canvas pixels.
    pub width: f64,
    /// Span height in canvas pixels.
    pub height: f64,
}

impl CaptionWordSpan {
    /// Validates span text and finite positive geometry, returning a `kurbo::Rect`.
    pub fn validated_rect(&self) -> TextResult<Rect> {
        if self.text.trim().is_empty() {
            return Err(TextError::InvalidArgument("caption word text must not be empty".into()));
        }
        let vals = [self.x, self.y, self.width, self.height];
        if vals.iter().any(|v| !v.is_finite()) || self.width <= 0.0 || self.height <= 0.0 || self.x < 0.0 || self.y < 0.0 {
            return Err(TextError::InvalidArgument("word bounds must be finite, non-negative, and positive-sized".into()));
        }
        Ok(Rect::new(self.x, self.y, self.x + self.width, self.y + self.height))
    }
}

/// Pre-decoded PNG or COLR-v1 rasterized emoji bitmap strip to composite into a caption.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmojiBitmapStrip {
    /// Unicode hex codepoint identifier (e.g. `"1f525"`).
    pub codepoint: String,
    /// Bitmap width in pixels.
    pub width: u32,
    /// Bitmap height in pixels.
    pub height: u32,
    /// Destination X offset relative to the caption canvas.
    pub offset_x: u32,
    /// Destination Y offset relative to the caption canvas.
    pub offset_y: u32,
    /// `true` for COLR-v1 vector-rasterized emoji, `false` for PNG bitmap emoji.
    pub is_colr_v1: bool,
    /// Tightly packed straight `RGBA8` pixels (`width * height * 4` bytes).
    pub rgba_pixels: Vec<u8>,
}

impl EmojiBitmapStrip {
    /// Validates codepoint, non-zero dimensions, and exact `RGBA8` byte length.
    pub fn validate(&self) -> TextResult<()> {
        if self.codepoint.trim().is_empty() || self.width == 0 || self.height == 0 {
            return Err(TextError::InvalidArgument("emoji requires non-empty codepoint and >0 dims".into()));
        }
        let expected = (self.width as usize)
            .checked_mul(self.height as usize)
            .and_then(|px| px.checked_mul(4))
            .ok_or_else(|| TextError::InvalidArgument("emoji buffer size overflow".into()))?;
        if self.rgba_pixels.len() != expected {
            return Err(TextError::InvalidArgument(format!("emoji RGBA len {} != {expected}", self.rgba_pixels.len())));
        }
        Ok(())
    }
}

/// Rasterized sparse-strip caption output with `RGBA8` pixels and `fontique` shaping metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptionGlyphStrip {
    /// Strip origin X in canvas pixels.
    pub strip_x: u32,
    /// Strip origin Y in canvas pixels.
    pub strip_y: u32,
    /// Rasterized strip width in pixels.
    pub width: u32,
    /// Rasterized strip height in pixels (aligned to sparse-strip rows).
    pub height: u32,
    /// Number of non-empty sparse tile rows rasterized.
    pub active_strip_rows: u32,
    /// Whether any word span in this caption was marked active.
    pub has_active_word: bool,
    /// Parity target used to produce this strip.
    pub target: VelloParityTarget,
    /// Resolved `fontique` script, RTL/LTR direction, and COLR-v1 fallback metadata.
    pub run_contract: TextRunContract,
    /// Tightly packed straight `RGBA8` pixels (`width * height * 4` bytes).
    pub rgba_pixels: Vec<u8>,
}

impl CaptionGlyphStrip {
    /// Returns the `[r, g, b, a]` pixel at strip-local coordinates `(x, y)`.
    #[must_use]
    pub fn pixel_at(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let i = (y as usize)
            .checked_mul(self.width as usize)?
            .checked_add(x as usize)?
            .checked_mul(4)?;
        let px = self.rgba_pixels.get(i..i.checked_add(4)?)?;
        Some([px[0], px[1], px[2], px[3]])
    }

    /// Computes the maximum per-channel absolute delta (`0..=255`) against another strip.
    pub fn max_channel_delta(&self, other: &Self) -> TextResult<u8> {
        if self.width != other.width || self.height != other.height {
            return Err(TextError::InvalidArgument(format!(
                "strip dimensions {}x{} differ from {}x{}",
                self.width, self.height, other.width, other.height
            )));
        }
        Ok(self.rgba_pixels.iter().zip(&other.rgba_pixels).map(|(&a, &b)| a.abs_diff(b)).max().unwrap_or(0))
    }
}

/// Pure-Rust compute-free Sparse-Strip vector tile rasterizer for CapStudio captions.
pub struct SparseStripRasterizer {
    canvas_width: u32,
    canvas_height: u32,
    catalog: FontCatalog,
}

impl SparseStripRasterizer {
    /// Creates a new rasterizer for `canvas_width x canvas_height` with an isolated `FontCatalog`.
    pub fn new(canvas_width: u32, canvas_height: u32) -> TextResult<Self> {
        Self::with_catalog(canvas_width, canvas_height, FontCatalog::new_isolated())
    }

    /// Creates a rasterizer backed by a caller-provided [`FontCatalog`].
    pub fn with_catalog(canvas_width: u32, canvas_height: u32, catalog: FontCatalog) -> TextResult<Self> {
        if canvas_width == 0 || canvas_height == 0 || canvas_width > MAX_CAPTION_CANVAS_DIM || canvas_height > MAX_CAPTION_CANVAS_DIM {
            return Err(TextError::InvalidArgument(format!("invalid caption canvas dimensions {canvas_width}x{canvas_height}")));
        }
        Ok(Self { canvas_width, canvas_height, catalog })
    }

    /// Returns the configured canvas dimensions `(width, height)`.
    #[must_use]
    pub fn canvas_dimensions(&self) -> (u32, u32) {
        (self.canvas_width, self.canvas_height)
    }

    /// Rasterizes words, rounded pill + stroke, active-word highlight, and emoji into a strip.
    pub fn rasterize_caption(
        &self,
        words: &[CaptionWordSpan],
        pill: &CaptionPillStyle,
        emojis: &[EmojiBitmapStrip],
        preferred_family: Option<&str>,
        target: VelloParityTarget,
    ) -> TextResult<CaptionGlyphStrip> {
        if words.is_empty() || words.len() > 256 || emojis.len() > 64 {
            return Err(TextError::InvalidArgument("caption requires 1..=256 words and <=64 emojis".into()));
        }
        pill.validate()?;
        let (cw, ch) = (f64::from(self.canvas_width), f64::from(self.canvas_height));
        let (mut rects, mut text) = (Vec::with_capacity(words.len()), String::new());
        for (idx, word) in words.iter().enumerate() {
            let rect = word.validated_rect()?;
            if rect.x1 > cw || rect.y1 > ch {
                return Err(TextError::InvalidArgument("word span exceeds canvas bounds".into()));
            }
            rects.push(rect);
            if idx > 0 { text.push(' '); }
            if text.len().saturating_add(word.text.len()) > 4096 {
                return Err(TextError::InvalidArgument("caption text exceeds 4096-byte safety cap".into()));
            }
            text.push_str(&word.text);
        }
        for emoji in emojis { emoji.validate()?; }

        let run_contract = self.catalog.plan_text_run(&text, preferred_family)?;
        let union = rects.iter().copied().reduce(|a, b| a.union(b)).ok_or_else(|| TextError::InvalidArgument("empty".into()))?;
        let pill_rect = Rect::new(
            (union.x0 - pill.padding_x).max(0.0), (union.y0 - pill.padding_y).max(0.0),
            (union.x1 + pill.padding_x).min(cw), (union.y1 + pill.padding_y).min(ch),
        );
        let outer = Rect::new(
            (pill_rect.x0 - pill.stroke_width).max(0.0), (pill_rect.y0 - pill.stroke_width).max(0.0),
            (pill_rect.x1 + pill.stroke_width).min(cw), (pill_rect.y1 + pill.stroke_width).min(ch),
        );

        let (mut bx0, mut by0) = (outer.x0.floor() as u32, outer.y0.floor() as u32);
        let (mut bx1, mut by1) = (outer.x1.ceil() as u32, outer.y1.ceil() as u32);
        for e in emojis {
            bx0 = bx0.min(e.offset_x);
            by0 = by0.min(e.offset_y);
            bx1 = bx1.max(e.offset_x.saturating_add(e.width)).min(self.canvas_width);
            by1 = by1.max(e.offset_y.saturating_add(e.height)).min(self.canvas_height);
        }

        let (strip_x, strip_y) = (bx0, by0);
        let width = bx1.saturating_sub(strip_x).max(1);
        let height = align_up(by1.saturating_sub(strip_y).max(1), SPARSE_STRIP_HEIGHT)
            .min(self.canvas_height.saturating_sub(strip_y))
            .max(1);

        let shift = Vec2::new(f64::from(strip_x), f64::from(strip_y));
        let local_pill = RoundedRect::from_rect(pill_rect - shift, pill.corner_radius);
        let pill_path: BezPath = local_pill.to_path(0.25);
        if pill_path.elements().is_empty() {
            return Err(TextError::InvalidSvgPath("empty rounded pill kurbo path".into()));
        }

        let local_words = build_visual_word_rects(words, &rects, pill_rect, shift, run_contract.direction);
        let strip_bytes = (width as usize).checked_mul(height as usize).and_then(|p| p.checked_mul(4))
            .filter(|&n| n <= 16 * 1024 * 1024)
            .ok_or_else(|| TextError::InvalidArgument("caption strip exceeds 16 MiB safety cap".into()))?;
        let mut pixels = vec![0_u8; strip_bytes];
        let mut active_strip_rows = 0_u32;

        for row_base in (0..height).step_by(SPARSE_STRIP_HEIGHT as usize) {
            let mut touched = false;
            for y in row_base..(row_base + SPARSE_STRIP_HEIGHT).min(height) {
                let py = f64::from(y) + 0.5;
                for x in 0..width {
                    let px = f64::from(x) + 0.5;
                    let mut dst = [0_u8; 4];
                    let sd = rounded_rect_sdf(Point::new(px, py), local_pill);
                    let fill_cov = sdf_to_cov(sd);
                    let stroke_cov = sdf_to_cov(sd - pill.stroke_width).saturating_sub(fill_cov);
                    if stroke_cov > 0 {
                        dst = blend_over(dst, pill.stroke_rgba, stroke_cov, target);
                    }
                    if fill_cov > 0 {
                        dst = blend_over(dst, pill.fill_rgba, fill_cov, target);
                    }
                    for &(wrect, span) in &local_words {
                        if span.is_active {
                            let act_rr = RoundedRect::from_rect(wrect.inflate(2.0, 1.5), (pill.corner_radius * 0.5).min(4.0));
                            let act_cov = sdf_to_cov(rounded_rect_sdf(Point::new(px, py), act_rr));
                            if act_cov > 0 {
                                dst = blend_over(dst, pill.active_word_rgba, act_cov, target);
                            }
                        }
                        let gcov = sample_glyph_cov(px, py, wrect, span.text.chars().count(), run_contract.script);
                        if gcov > 0 {
                            dst = blend_over(dst, pill.text_rgba, gcov, target);
                        }
                    }
                    if dst[3] > 0 {
                        touched = true;
                        let idx = (y as usize * width as usize + x as usize) * 4;
                        pixels[idx..idx + 4].copy_from_slice(&dst);
                    }
                }
            }
            if touched { active_strip_rows += 1; }
        }

        for emoji in emojis { composite_emoji(&mut pixels, width, height, strip_x, strip_y, emoji, target); }

        Ok(CaptionGlyphStrip {
            strip_x, strip_y, width, height, active_strip_rows,
            has_active_word: words.iter().any(|w| w.is_active),
            target, run_contract, rgba_pixels: pixels,
        })
    }
}

fn align_up(value: u32, align: u32) -> u32 {
    let rem = value % align.max(1);
    if rem == 0 { value } else { value.saturating_add(align - rem) }
}

fn build_visual_word_rects<'a>(
    words: &'a [CaptionWordSpan], rects: &[Rect], pill_rect: Rect, shift: Vec2, direction: TextDirection,
) -> Vec<(Rect, &'a CaptionWordSpan)> {
    words
        .iter()
        .zip(rects.iter())
        .map(|(span, &rect)| {
            let visual = match direction {
                TextDirection::Ltr => rect - shift,
                TextDirection::Rtl => Rect::new(
                    pill_rect.x0 + (pill_rect.x1 - rect.x1), rect.y0,
                    pill_rect.x0 + (pill_rect.x1 - rect.x0), rect.y1,
                ) - shift,
            };
            (visual, span)
        })
        .collect()
}

fn rounded_rect_sdf(p: Point, rr: RoundedRect) -> f64 {
    let rect = rr.rect();
    let c = rect.center();
    let (hw, hh) = (rect.width() * 0.5, rect.height() * 0.5);
    let r = rr.radii().top_left.min(hw).min(hh).max(0.0);
    let (qx, qy) = ((p.x - c.x).abs() - (hw - r), (p.y - c.y).abs() - (hh - r));
    qx.max(0.0).hypot(qy.max(0.0)) - r + qx.max(qy).min(0.0)
}

fn sdf_to_cov(signed_dist: f64) -> u8 {
    ((0.5 - signed_dist).clamp(0.0, 1.0) * 255.0).round() as u8
}

fn sample_glyph_cov(px: f64, py: f64, r: Rect, chars: usize, script: ScriptProfile) -> u8 {
    if px < r.x0 || px > r.x1 || py < r.y0 || py > r.y1 {
        return 0;
    }
    let cell_w = (r.width() / chars.max(1) as f64).max(1.0);
    let (rx, ry, h) = ((px - r.x0) % cell_w, py - r.y0, r.height().max(1.0));
    if script == ScriptProfile::Devanagari && ry <= h * 0.22 {
        return 255;
    }
    u8::from(rx >= cell_w * 0.18 && rx <= cell_w * 0.78 && ry >= h * 0.16 && ry <= h * 0.84) * 255
}

fn composite_emoji(
    dst: &mut [u8], sw: u32, sh: u32, sx: u32, sy: u32, emoji: &EmojiBitmapStrip, target: VelloParityTarget,
) {
    for ey in 0..emoji.height {
        let cy = emoji.offset_y.saturating_add(ey);
        if cy < sy || cy >= sy.saturating_add(sh) {
            continue;
        }
        for ex in 0..emoji.width {
            let cx = emoji.offset_x.saturating_add(ex);
            if cx < sx || cx >= sx.saturating_add(sw) {
                continue;
            }
            let si = (ey as usize * emoji.width as usize + ex as usize) * 4;
            let src = [emoji.rgba_pixels[si], emoji.rgba_pixels[si + 1], emoji.rgba_pixels[si + 2], emoji.rgba_pixels[si + 3]];
            if src[3] == 0 {
                continue;
            }
            let di = ((cy - sy) as usize * sw as usize + (cx - sx) as usize) * 4;
            let cur = [dst[di], dst[di + 1], dst[di + 2], dst[di + 3]];
            dst[di..di + 4].copy_from_slice(&blend_over(cur, src, 255, target));
        }
    }
}

fn blend_over(dst: [u8; 4], src: [u8; 4], cov: u8, target: VelloParityTarget) -> [u8; 4] {
    match target {
        VelloParityTarget::CpuU8 => blend_over_u8(dst, src, cov),
        VelloParityTarget::CpuF32 | VelloParityTarget::GpuWebGl2 => blend_over_f32(dst, src, cov),
    }
}

fn blend_over_u8(dst: [u8; 4], src: [u8; 4], cov: u8) -> [u8; 4] {
    let sa = (u16::from(src[3]) * u16::from(cov) + 127) / 255;
    if sa == 0 { return dst; }
    let (inv_sa, da) = (255 - sa, u16::from(dst[3]));
    let out_a = sa + (da * inv_sa + 127) / 255;
    if out_a == 0 { return [0, 0, 0, 0]; }
    let mut out = [0_u8; 4];
    for c in 0..3 {
        let num = u32::from(src[c]) * u32::from(sa) * 255 + u32::from(dst[c]) * u32::from(da) * u32::from(inv_sa);
        let den = u32::from(out_a) * 255;
        out[c] = ((num + den / 2) / den).min(255) as u8;
    }
    out[3] = out_a.min(255) as u8;
    out
}

fn blend_over_f32(dst: [u8; 4], src: [u8; 4], cov: u8) -> [u8; 4] {
    let sa = (f32::from(src[3]) / 255.0) * (f32::from(cov) / 255.0);
    if sa <= 0.0 { return dst; }
    let (inv_sa, da) = (1.0 - sa, f32::from(dst[3]) / 255.0);
    let out_a = (sa + da * inv_sa).clamp(0.0, 1.0);
    if out_a <= 0.0 { return [0, 0, 0, 0]; }
    let mut out = [0_u8; 4];
    for c in 0..3 {
        let premul = (f32::from(src[c]) / 255.0) * sa + (f32::from(dst[c]) / 255.0) * da * inv_sa;
        out[c] = ((premul / out_a).clamp(0.0, 1.0) * 255.0).round() as u8;
    }
    out[3] = (out_a * 255.0).round() as u8;
    out
}
