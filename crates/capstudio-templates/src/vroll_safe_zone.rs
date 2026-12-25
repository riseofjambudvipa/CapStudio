// SPDX-License-Identifier: Apache-2.0
//! Milestone 30.3 — Strict 9:16 Cross-Platform Safe Zone & V-Roll Motion Overlays.

use serde::{Deserialize, Serialize};

use crate::engine::NormalizedRect;

/// Reference 9:16 vertical canvas width in pixels (`1080`).
pub const VROLL_REF_WIDTH: u32 = 1080;
/// Reference 9:16 vertical canvas height in pixels (`1920`).
pub const VROLL_REF_HEIGHT: u32 = 1920;
/// Top chrome exclusion zone (`288 px` = `15.0%` of `1920`).
pub const VROLL_SAFE_TOP_PX: u32 = 288;
/// Bottom chrome exclusion zone (`672 px` = `35.0%` of `1920`).
pub const VROLL_SAFE_BOTTOM_PX: u32 = 672;
/// Left margin exclusion zone (`120 px` = `11.11%` of `1080`).
pub const VROLL_SAFE_LEFT_PX: u32 = 120;
/// Right action-rail exclusion zone (`300 px` = `27.78%` of `1080`).
pub const VROLL_SAFE_RIGHT_PX: u32 = 300;

/// Normalized safe-zone left boundary (`120 / 1080`).
pub const VROLL_SAFE_X_MIN: f32 = 120.0 / 1080.0;
/// Normalized safe-zone right boundary (`780 / 1080`).
pub const VROLL_SAFE_X_MAX: f32 = 780.0 / 1080.0;
/// Normalized safe-zone top boundary (`288 / 1920 = 0.150`).
pub const VROLL_SAFE_Y_MIN: f32 = 288.0 / 1920.0;
/// Normalized safe-zone bottom boundary (`1248 / 1920 = 0.650`).
pub const VROLL_SAFE_Y_MAX: f32 = 1248.0 / 1920.0;

/// Strict cross-platform 9:16 safe-zone bounding box (Reels / Shorts / TikTok).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct VRollSafeZone {
    /// Minimum normalized `x` (`0.111111`).
    pub x_min: f32,
    /// Maximum normalized `x` (`0.722222`).
    pub x_max: f32,
    /// Minimum normalized `y` (`0.150`).
    pub y_min: f32,
    /// Maximum normalized `y` (`0.650`).
    pub y_max: f32,
}

impl Default for VRollSafeZone {
    fn default() -> Self {
        Self {
            x_min: VROLL_SAFE_X_MIN,
            x_max: VROLL_SAFE_X_MAX,
            y_min: VROLL_SAFE_Y_MIN,
            y_max: VROLL_SAFE_Y_MAX,
        }
    }
}

/// Built-in V-Roll motion overlay layout presets guaranteed inside the 9:16 safe zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VRollOverlayPresetKind {
    /// Upper-safe punchy kinetic callout pill.
    KineticCallout,
    /// Mid-upper split comparison / evidence card.
    SplitCard,
    /// Lower-third safe caption/title band (`y = 0.51..0.63`, escaping `0.72..0.88`).
    LowerThirdSafe,
    /// Floating picture-in-picture B-roll frame inside safe rails.
    BrollFrameInFrame,
}

impl VRollOverlayPresetKind {
    /// Returns all 4 built-in V-Roll overlay presets.
    #[must_use]
    pub const fn all() -> [Self; 4] {
        [
            Self::KineticCallout,
            Self::SplitCard,
            Self::LowerThirdSafe,
            Self::BrollFrameInFrame,
        ]
    }

    /// Parses a preset name case-insensitively.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "kinetic_callout" => Some(Self::KineticCallout),
            "split_card" => Some(Self::SplitCard),
            "lower_third_safe" => Some(Self::LowerThirdSafe),
            "broll_frame_in_frame" => Some(Self::BrollFrameInFrame),
            _ => None,
        }
    }
}

/// Motion curve applied to a V-Roll overlay entrance/exit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VRollOverlayMotion {
    /// Overshoot spring pop-in.
    SpringPopIn,
    /// Crisp horizontal slide from safe left edge.
    SlideFromLeft,
    /// Wipe-masked reveal.
    MaskedReveal,
    /// Subtle zoom settle.
    ZoomSettle,
}

/// Fully specified V-Roll overlay card placement and timing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VRollOverlaySpec {
    /// Overlay preset kind.
    pub kind: VRollOverlayPresetKind,
    /// Safe-zone-verified normalized rectangle.
    pub rect: NormalizedRect,
    /// Compositing z-order.
    pub z_index: i32,
    /// Entrance/exit motion curve.
    pub motion: VRollOverlayMotion,
    /// Entrance timestamp in milliseconds.
    pub enter_ms: u64,
    /// Exit timestamp in milliseconds.
    pub exit_ms: u64,
    /// Corner radius in reference pixels.
    pub border_radius_px: f32,
    /// Stroke color hex string.
    pub stroke_hex: String,
    /// Fill color hex string.
    pub fill_hex: String,
}

/// Returns the canonical lower-third safe rectangle (`x=0.12..0.71, y=0.51..0.63`).
#[must_use]
pub const fn lower_third_safe_rect() -> NormalizedRect {
    NormalizedRect {
        x: 0.12,
        y: 0.51,
        w: 0.59,
        h: 0.12,
    }
}

/// Returns `true` when `rect` is finite, non-negative, and strictly within the 9:16 safe zone.
#[must_use]
pub fn is_within_vroll_safe_zone(rect: NormalizedRect) -> bool {
    const EPS: f32 = 1e-4;
    if !rect.x.is_finite() || !rect.y.is_finite() || !rect.w.is_finite() || !rect.h.is_finite() {
        return false;
    }
    if rect.w < 0.0 || rect.h < 0.0 {
        return false;
    }
    rect.x >= VROLL_SAFE_X_MIN - EPS
        && rect.y >= VROLL_SAFE_Y_MIN - EPS
        && rect.x + rect.w <= VROLL_SAFE_X_MAX + EPS
        && rect.y + rect.h <= VROLL_SAFE_Y_MAX + EPS
}

/// Clamps any normalized rectangle (including non-finite or oversized inputs) into the 9:16 safe zone.
#[must_use]
pub fn clamp_rect_to_vroll_safe_zone(rect: NormalizedRect) -> NormalizedRect {
    let max_w = VROLL_SAFE_X_MAX - VROLL_SAFE_X_MIN;
    let max_h = VROLL_SAFE_Y_MAX - VROLL_SAFE_Y_MIN;
    let raw_w = if rect.w.is_finite() { rect.w.max(0.0) } else { 0.0 };
    let raw_h = if rect.h.is_finite() { rect.h.max(0.0) } else { 0.0 };
    let w = raw_w.min(max_w);
    let h = raw_h.min(max_h);
    let raw_x = if rect.x.is_finite() { rect.x } else { VROLL_SAFE_X_MIN };
    let raw_y = if rect.y.is_finite() { rect.y } else { VROLL_SAFE_Y_MIN };
    let x = raw_x.clamp(VROLL_SAFE_X_MIN, (VROLL_SAFE_X_MAX - w).max(VROLL_SAFE_X_MIN));
    let y = raw_y.clamp(VROLL_SAFE_Y_MIN, (VROLL_SAFE_Y_MAX - h).max(VROLL_SAFE_Y_MIN));
    NormalizedRect { x, y, w, h }
}

/// Computes pixel overlap violations `(left, top, right, bottom)` relative to the 9:16 safe zone.
#[must_use]
pub fn overlay_overlap_px(rect: NormalizedRect, width: u32, height: u32) -> (u32, u32, u32, u32) {
    let wf = width as f32;
    let hf = height as f32;
    let left_viol = ((VROLL_SAFE_X_MIN - rect.x).max(0.0) * wf).round() as u32;
    let top_viol = ((VROLL_SAFE_Y_MIN - rect.y).max(0.0) * hf).round() as u32;
    let right_viol = (((rect.x + rect.w) - VROLL_SAFE_X_MAX).max(0.0) * wf).round() as u32;
    let bottom_viol = (((rect.y + rect.h) - VROLL_SAFE_Y_MAX).max(0.0) * hf).round() as u32;
    (left_viol, top_viol, right_viol, bottom_viol)
}

/// Builds a built-in V-Roll motion overlay specification guaranteed inside the 9:16 safe zone.
#[must_use]
pub fn builtin_vroll_overlay(
    kind: VRollOverlayPresetKind,
    enter_ms: u64,
    exit_ms: u64,
) -> VRollOverlaySpec {
    let exit_ms = exit_ms.max(enter_ms.saturating_add(100));
    match kind {
        VRollOverlayPresetKind::KineticCallout => VRollOverlaySpec {
            kind,
            rect: NormalizedRect { x: 0.13, y: 0.18, w: 0.57, h: 0.14 },
            z_index: 60,
            motion: VRollOverlayMotion::SpringPopIn,
            enter_ms,
            exit_ms,
            border_radius_px: 20.0,
            stroke_hex: "#FFFFFF".to_string(),
            fill_hex: "#14141F".to_string(),
        },
        VRollOverlayPresetKind::SplitCard => VRollOverlaySpec {
            kind,
            rect: NormalizedRect { x: 0.12, y: 0.16, w: 0.59, h: 0.34 },
            z_index: 35,
            motion: VRollOverlayMotion::SlideFromLeft,
            enter_ms,
            exit_ms,
            border_radius_px: 18.0,
            stroke_hex: "#38BDF8".to_string(),
            fill_hex: "#0F172A".to_string(),
        },
        VRollOverlayPresetKind::LowerThirdSafe => VRollOverlaySpec {
            kind,
            rect: lower_third_safe_rect(),
            z_index: 90,
            motion: VRollOverlayMotion::MaskedReveal,
            enter_ms,
            exit_ms,
            border_radius_px: 14.0,
            stroke_hex: "#FACC15".to_string(),
            fill_hex: "#111827".to_string(),
        },
        VRollOverlayPresetKind::BrollFrameInFrame => VRollOverlaySpec {
            kind,
            rect: NormalizedRect { x: 0.34, y: 0.17, w: 0.37, h: 0.25 },
            z_index: 30,
            motion: VRollOverlayMotion::ZoomSettle,
            enter_ms,
            exit_ms,
            border_radius_px: 16.0,
            stroke_hex: "#E2E8F0".to_string(),
            fill_hex: "#020617".to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_four_vroll_overlay_presets_are_safe() {
        for kind in VRollOverlayPresetKind::all() {
            let spec = builtin_vroll_overlay(kind, 0, 2000);
            assert!(is_within_vroll_safe_zone(spec.rect));
            assert_eq!(overlay_overlap_px(spec.rect, VROLL_REF_WIDTH, VROLL_REF_HEIGHT), (0, 0, 0, 0));
        }
    }

    #[test]
    fn clamp_handles_extreme_and_non_finite_rects() {
        let extreme = NormalizedRect { x: -0.5, y: 0.85, w: 1.5, h: 0.9 };
        let clamped = clamp_rect_to_vroll_safe_zone(extreme);
        assert!(is_within_vroll_safe_zone(clamped));
        assert_eq!(overlay_overlap_px(clamped, VROLL_REF_WIDTH, VROLL_REF_HEIGHT), (0, 0, 0, 0));

        let nan_rect = NormalizedRect { x: f32::NAN, y: f32::INFINITY, w: f32::NEG_INFINITY, h: f32::NAN };
        let safe_nan = clamp_rect_to_vroll_safe_zone(nan_rect);
        assert!(is_within_vroll_safe_zone(safe_nan));
    }
}
