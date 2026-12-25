// SPDX-License-Identifier: Apache-2.0
//! Milestone 30.2 — Cubic Hermite Speed-Ramp Curve Engine & Shutter-Blur Coupling.

use capstudio_api::{ApiError, ApiResult, RationalTime};
use serde::{Deserialize, Serialize};

/// Minimum allowed playback speed multiplier (`0.25x`).
pub const MIN_RAMP_SPEED: f64 = 0.25;
/// Maximum allowed playback speed multiplier (`4.0x`).
pub const MAX_RAMP_SPEED: f64 = 4.0;
/// Minimum valid shutter angle in degrees (`0 deg` = crisp/no blur).
pub const MIN_SHUTTER_ANGLE_DEG: f64 = 0.0;
/// Maximum valid shutter angle in degrees (`360 deg` = full frame exposure).
pub const MAX_SHUTTER_ANGLE_DEG: f64 = 360.0;
/// Standard cinema 180-degree shutter angle.
pub const DEFAULT_SHUTTER_ANGLE_DEG: f64 = 180.0;
/// Upper safety clamp for coupled motion-blur radius in pixels.
pub const MAX_BLUR_RADIUS_PX: f64 = 64.0;

const GL_NODES: [f64; 4] = [
    -0.861_136_311_594_052_6,
    -0.339_981_043_584_856_3,
    0.339_981_043_584_856_3,
    0.861_136_311_594_052_6,
];
const GL_WEIGHTS: [f64; 4] = [
    0.347_854_845_137_453_85,
    0.652_145_154_862_546_1,
    0.652_145_154_862_546_1,
    0.347_854_845_137_453_85,
];

/// Eight creator speed-ramp curve presets introduced in Milestone 30.2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpeedRampPreset {
    /// Fast entry and exit framing a slow center beat (`3.5x -> 0.5x -> 3.5x`).
    Montage,
    /// Smooth dip into heroic slow-motion (`1.0x -> 0.25x -> 1.0x`).
    HeroTime,
    /// Sharp plunge to `0.25x` bullet time with rapid recovery.
    Bullet,
    /// Brief `4.0x` hyper-burst peak in the middle.
    JumpCut,
    /// Fast `4.0x` entry settling into `1.0x` normal playback.
    FlashIn,
    /// Normal `1.0x` playback accelerating out to `4.0x`.
    FlashOut,
    /// Smooth S-curve acceleration from `0.25x` to `4.0x`.
    SCurve,
    /// Symmetric forward-then-reverse ping-pong ramp returning to tick 0.
    Boomerang,
}

/// Single control knot on a normalized `[0.0, 1.0]` Hermite velocity curve.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HermiteKnot {
    /// Normalized output timeline position in `[0.0, 1.0]`.
    pub u: f64,
    /// Instantaneous playback velocity in `[0.25, 4.0]`.
    pub speed: f64,
    /// Cubic Hermite derivative `dv/du` at this knot.
    pub tangent: f64,
}

/// Shutter-angle motion blur coupling configuration.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ShutterBlurConfig {
    /// Virtual camera shutter angle in `[0.0, 360.0]` degrees.
    pub shutter_angle_deg: f64,
    /// Sequence frame rate in frames per second (`> 0.0`).
    pub fps: f64,
    /// Reference pixel displacement per frame at `1.0x` speed.
    pub base_motion_px_per_frame: f64,
    /// Maximum blur radius clamp in pixels.
    pub max_blur_radius_px: f64,
}

impl Default for ShutterBlurConfig {
    fn default() -> Self {
        Self {
            shutter_angle_deg: DEFAULT_SHUTTER_ANGLE_DEG,
            fps: 30.0,
            base_motion_px_per_frame: 8.0,
            max_blur_radius_px: MAX_BLUR_RADIUS_PX,
        }
    }
}

/// Evaluated sample at a single output timeline point.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpeedRampSample {
    /// Exact output timeline timestamp.
    pub output_time: RationalTime,
    /// Exact remapped source media timestamp.
    pub source_time: RationalTime,
    /// Clamped instantaneous velocity (`0.25..=4.0`).
    pub instantaneous_speed: f64,
    /// Shutter-coupled motion-blur radius in pixels.
    pub blur_radius_px: f32,
    /// `true` on the reverse leg of a `Boomerang` curve.
    pub is_reverse: bool,
}

/// Complete speed-ramp engine holding validated knots, exact duration, and shutter config.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpeedRampEngine {
    /// Active preset identifier.
    pub preset: SpeedRampPreset,
    /// Exact clip duration preserved across the ramp.
    pub duration: RationalTime,
    /// Validated Hermite velocity knots spanning `0.0..=1.0`.
    pub knots: Vec<HermiteKnot>,
    /// When `true`, normalizes integral area to preserve exact clip duration.
    pub preserve_duration: bool,
    /// Shutter-blur velocity coupling settings.
    pub shutter: ShutterBlurConfig,
}

const MONTAGE_KNOTS: &[HermiteKnot] = &[
    HermiteKnot { u: 0.0, speed: 3.5, tangent: -2.0 },
    HermiteKnot { u: 0.5, speed: 0.5, tangent: 0.0 },
    HermiteKnot { u: 1.0, speed: 3.5, tangent: 2.0 },
];
const HERO_TIME_KNOTS: &[HermiteKnot] = &[
    HermiteKnot { u: 0.0, speed: 1.0, tangent: -1.5 },
    HermiteKnot { u: 0.5, speed: 0.25, tangent: 0.0 },
    HermiteKnot { u: 1.0, speed: 1.0, tangent: 1.5 },
];
const BULLET_KNOTS: &[HermiteKnot] = &[
    HermiteKnot { u: 0.0, speed: 2.0, tangent: -3.0 },
    HermiteKnot { u: 0.3, speed: 0.25, tangent: 0.0 },
    HermiteKnot { u: 0.7, speed: 0.25, tangent: 0.0 },
    HermiteKnot { u: 1.0, speed: 2.0, tangent: 3.0 },
];
const JUMP_CUT_KNOTS: &[HermiteKnot] = &[
    HermiteKnot { u: 0.0, speed: 1.0, tangent: 2.0 },
    HermiteKnot { u: 0.5, speed: 4.0, tangent: 0.0 },
    HermiteKnot { u: 1.0, speed: 1.0, tangent: -2.0 },
];
const FLASH_IN_KNOTS: &[HermiteKnot] = &[
    HermiteKnot { u: 0.0, speed: 4.0, tangent: -4.0 },
    HermiteKnot { u: 0.45, speed: 1.0, tangent: 0.0 },
    HermiteKnot { u: 1.0, speed: 1.0, tangent: 0.0 },
];
const FLASH_OUT_KNOTS: &[HermiteKnot] = &[
    HermiteKnot { u: 0.0, speed: 1.0, tangent: 0.0 },
    HermiteKnot { u: 0.55, speed: 1.0, tangent: 0.0 },
    HermiteKnot { u: 1.0, speed: 4.0, tangent: 4.0 },
];
const S_CURVE_KNOTS: &[HermiteKnot] = &[
    HermiteKnot { u: 0.0, speed: 0.25, tangent: 0.0 },
    HermiteKnot { u: 0.5, speed: 2.125, tangent: 5.0 },
    HermiteKnot { u: 1.0, speed: 4.0, tangent: 0.0 },
];
const BOOMERANG_KNOTS: &[HermiteKnot] = &[
    HermiteKnot { u: 0.0, speed: 1.5, tangent: 1.0 },
    HermiteKnot { u: 0.5, speed: 0.5, tangent: 0.0 },
    HermiteKnot { u: 1.0, speed: 1.5, tangent: -1.0 },
];

impl SpeedRampPreset {
    /// Returns all 8 built-in presets.
    #[must_use]
    pub const fn all() -> [Self; 8] {
        [
            Self::Montage,
            Self::HeroTime,
            Self::Bullet,
            Self::JumpCut,
            Self::FlashIn,
            Self::FlashOut,
            Self::SCurve,
            Self::Boomerang,
        ]
    }

    /// Returns the snake_case preset identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Montage => "montage",
            Self::HeroTime => "hero_time",
            Self::Bullet => "bullet",
            Self::JumpCut => "jump_cut",
            Self::FlashIn => "flash_in",
            Self::FlashOut => "flash_out",
            Self::SCurve => "s_curve",
            Self::Boomerang => "boomerang",
        }
    }

    /// Parses a preset name case-insensitively.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "montage" => Some(Self::Montage),
            "hero_time" => Some(Self::HeroTime),
            "bullet" => Some(Self::Bullet),
            "jump_cut" => Some(Self::JumpCut),
            "flash_in" => Some(Self::FlashIn),
            "flash_out" => Some(Self::FlashOut),
            "s_curve" => Some(Self::SCurve),
            "boomerang" => Some(Self::Boomerang),
            _ => None,
        }
    }

    /// Returns the canonical Hermite velocity knots for this preset.
    #[must_use]
    pub const fn normalized_knots(self) -> &'static [HermiteKnot] {
        match self {
            Self::Montage => MONTAGE_KNOTS,
            Self::HeroTime => HERO_TIME_KNOTS,
            Self::Bullet => BULLET_KNOTS,
            Self::JumpCut => JUMP_CUT_KNOTS,
            Self::FlashIn => FLASH_IN_KNOTS,
            Self::FlashOut => FLASH_OUT_KNOTS,
            Self::SCurve => S_CURVE_KNOTS,
            Self::Boomerang => BOOMERANG_KNOTS,
        }
    }
}

impl SpeedRampEngine {
    /// Constructs a validated speed-ramp engine from a built-in preset.
    pub fn from_preset(
        preset: SpeedRampPreset,
        duration: RationalTime,
        shutter: ShutterBlurConfig,
    ) -> ApiResult<Self> {
        let engine = Self {
            preset,
            duration,
            knots: preset.normalized_knots().to_vec(),
            preserve_duration: true,
            shutter,
        };
        engine.validate()?;
        Ok(engine)
    }

    /// Validates duration, knot ordering/finiteness, and shutter configuration.
    pub fn validate(&self) -> ApiResult<()> {
        if self.duration.num() <= 0 || self.duration.den() <= 0 {
            return Err(ApiError::InvariantViolation(
                "speed ramp duration must be positive".to_string(),
            ));
        }
        if self.knots.len() < 2 {
            return Err(ApiError::InvariantViolation(
                "speed ramp requires at least 2 knots".to_string(),
            ));
        }
        for (i, k) in self.knots.iter().enumerate() {
            if !k.u.is_finite() || !k.speed.is_finite() || !k.tangent.is_finite() {
                return Err(ApiError::InvariantViolation("knot values must be finite".to_string()));
            }
            if !(0.0..=1.0).contains(&k.u) {
                return Err(ApiError::InvariantViolation("knot u must be in 0..=1".to_string()));
            }
            if !(MIN_RAMP_SPEED..=MAX_RAMP_SPEED).contains(&k.speed) {
                return Err(ApiError::InvariantViolation(
                    "knot speed must be in 0.25..=4.0".to_string(),
                ));
            }
            if i > 0 && k.u <= self.knots[i - 1].u {
                return Err(ApiError::InvariantViolation(
                    "knots must be strictly ascending".to_string(),
                ));
            }
        }
        let s = &self.shutter;
        if !s.shutter_angle_deg.is_finite()
            || !(MIN_SHUTTER_ANGLE_DEG..=MAX_SHUTTER_ANGLE_DEG).contains(&s.shutter_angle_deg)
            || !s.fps.is_finite()
            || s.fps <= 0.0
            || !s.base_motion_px_per_frame.is_finite()
            || s.base_motion_px_per_frame < 0.0
            || !s.max_blur_radius_px.is_finite()
            || s.max_blur_radius_px < 0.0
        {
            return Err(ApiError::InvariantViolation(
                "invalid shutter blur configuration".to_string(),
            ));
        }
        Ok(())
    }

    /// Evaluates the clamped cubic Hermite velocity `v(u)` in `[0.25, 4.0]`.
    #[must_use]
    pub fn velocity_at(&self, u: f64) -> f64 {
        let u = u.clamp(0.0, 1.0);
        let Some(first) = self.knots.first() else {
            return 1.0;
        };
        let Some(last) = self.knots.last() else {
            return 1.0;
        };
        if u <= first.u {
            return first.speed.clamp(MIN_RAMP_SPEED, MAX_RAMP_SPEED);
        }
        if u >= last.u {
            return last.speed.clamp(MIN_RAMP_SPEED, MAX_RAMP_SPEED);
        }
        for pair in self.knots.windows(2) {
            let (k0, k1) = (pair[0], pair[1]);
            if u <= k1.u {
                let h = k1.u - k0.u;
                if h <= 1e-12 {
                    return k0.speed.clamp(MIN_RAMP_SPEED, MAX_RAMP_SPEED);
                }
                let s = (u - k0.u) / h;
                let s2 = s * s;
                let s3 = s2 * s;
                let h00 = 2.0 * s3 - 3.0 * s2 + 1.0;
                let h10 = s3 - 2.0 * s2 + s;
                let h01 = -2.0 * s3 + 3.0 * s2;
                let h11 = s3 - s2;
                let v = h00 * k0.speed + h10 * h * k0.tangent + h01 * k1.speed + h11 * h * k1.tangent;
                return v.clamp(MIN_RAMP_SPEED, MAX_RAMP_SPEED);
            }
        }
        last.speed.clamp(MIN_RAMP_SPEED, MAX_RAMP_SPEED)
    }

    /// Integrates velocity over `[a, b]` via composite 4-point Gauss-Legendre quadrature.
    fn integrate_velocity(&self, a: f64, b: f64) -> f64 {
        if b <= a {
            return 0.0;
        }
        const SUBS: usize = 8;
        let step = (b - a) / SUBS as f64;
        let mut total = 0.0;
        for i in 0..SUBS {
            let x0 = a + i as f64 * step;
            let mid = x0 + 0.5 * step;
            let half = 0.5 * step;
            let mut sub = 0.0;
            for (&node, &weight) in GL_NODES.iter().zip(GL_WEIGHTS.iter()) {
                sub += weight * self.velocity_at(mid + half * node);
            }
            total += half * sub;
        }
        total
    }

    /// Computes shutter-coupled blur radius in pixels for a given instantaneous speed.
    #[must_use]
    pub fn shutter_blur_radius_px(&self, speed: f64) -> f32 {
        let shutter_fraction = (self.shutter.shutter_angle_deg / 360.0).clamp(0.0, 1.0);
        let raw = speed.abs() * shutter_fraction * self.shutter.base_motion_px_per_frame;
        raw.clamp(0.0, self.shutter.max_blur_radius_px.min(MAX_BLUR_RADIUS_PX)) as f32
    }

    /// Samples the speed-ramp curve across `sample_count` evenly spaced output points.
    pub fn sample_curve(&self, sample_count: usize) -> ApiResult<Vec<SpeedRampSample>> {
        self.validate()?;
        if !(2..=4096).contains(&sample_count) {
            return Err(ApiError::InvariantViolation(
                "sample_count must be in 2..=4096".to_string(),
            ));
        }
        let total_area = self.integrate_velocity(0.0, 1.0).max(1e-9);
        let half_area = self.integrate_velocity(0.0, 0.5).max(1e-9);
        let dur_num = i128::from(self.duration.num());
        let den = self.duration.den();
        let mut out = Vec::with_capacity(sample_count);

        for i in 0..sample_count {
            let u = i as f64 / (sample_count - 1) as f64;
            let out_num = ((dur_num as f64) * u).round() as i64;
            let output_time = RationalTime::new(
                if i + 1 == sample_count { self.duration.num() } else { out_num },
                den,
            )?;

            let (norm_src, is_reverse, vel_u) = if self.preset == SpeedRampPreset::Boomerang {
                if u <= 0.5 {
                    let area = self.integrate_velocity(0.0, u);
                    ((area / half_area).clamp(0.0, 1.0), false, u)
                } else {
                    let mirror_u = (1.0 - u).clamp(0.0, 0.5);
                    let area = self.integrate_velocity(0.0, mirror_u);
                    ((area / half_area).clamp(0.0, 1.0), true, mirror_u)
                }
            } else {
                let area = self.integrate_velocity(0.0, u);
                let norm = if self.preserve_duration {
                    (area / total_area).clamp(0.0, 1.0)
                } else {
                    area.clamp(0.0, 1.0)
                };
                (norm, false, u)
            };

            let src_ticks = if i == 0
                || (i + 1 == sample_count && self.preset == SpeedRampPreset::Boomerang)
            {
                0
            } else if i + 1 == sample_count && self.preserve_duration {
                self.duration.num()
            } else {
                ((dur_num as f64) * norm_src).round().clamp(0.0, dur_num as f64) as i64
            };
            let source_time = RationalTime::new(src_ticks, den)?;
            let speed = self.velocity_at(vel_u);
            let blur_radius_px = self.shutter_blur_radius_px(speed);

            out.push(SpeedRampSample {
                output_time,
                source_time,
                instantaneous_speed: speed,
                blur_radius_px,
                is_reverse,
            });
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_forward_presets_preserve_exact_rational_duration_and_bounds() {
        let dur = RationalTime::new(9000, 30).unwrap_or(RationalTime::ZERO);
        for preset in SpeedRampPreset::all() {
            let engine = SpeedRampEngine::from_preset(preset, dur, ShutterBlurConfig::default());
            assert!(engine.is_ok());
            if let Ok(eng) = engine {
                let samples = eng.sample_curve(33);
                assert!(samples.is_ok());
                if let Ok(list) = samples {
                    assert_eq!(list[0].source_time.num(), 0);
                    for s in &list {
                        assert!((MIN_RAMP_SPEED..=MAX_RAMP_SPEED).contains(&s.instantaneous_speed));
                        assert!(s.blur_radius_px >= 0.0);
                    }
                    if preset != SpeedRampPreset::Boomerang {
                        assert_eq!(list[list.len() - 1].source_time.num(), dur.num());
                        for w in list.windows(2) {
                            assert!(w[1].source_time.num() >= w[0].source_time.num());
                        }
                    } else {
                        assert_eq!(list[16].source_time.num(), dur.num());
                        assert_eq!(list[32].source_time.num(), 0);
                        assert!(!list[8].is_reverse);
                        assert!(list[24].is_reverse);
                        assert!((list[8].source_time.num() - list[24].source_time.num()).abs() <= 1);
                    }
                }
            }
        }
    }

    #[test]
    fn shutter_blur_couples_monotonically_with_speed_and_angle() {
        let dur = RationalTime::new(300, 30).unwrap_or(RationalTime::ZERO);
        let zero = ShutterBlurConfig { shutter_angle_deg: 0.0, ..Default::default() };
        let half = ShutterBlurConfig { shutter_angle_deg: 180.0, ..Default::default() };
        let full = ShutterBlurConfig { shutter_angle_deg: 360.0, ..Default::default() };
        if let (Ok(e0), Ok(e1), Ok(e2)) = (
            SpeedRampEngine::from_preset(SpeedRampPreset::SCurve, dur, zero),
            SpeedRampEngine::from_preset(SpeedRampPreset::SCurve, dur, half),
            SpeedRampEngine::from_preset(SpeedRampPreset::SCurve, dur, full),
        ) {
            assert_eq!(e0.shutter_blur_radius_px(2.0), 0.0);
            assert!(e1.shutter_blur_radius_px(2.0) > e1.shutter_blur_radius_px(1.0));
            assert!(e2.shutter_blur_radius_px(1.0) > e1.shutter_blur_radius_px(1.0));
        }
    }

    #[test]
    fn invalid_speed_ramp_inputs_fail_closed() {
        let bad_dur = RationalTime::ZERO;
        assert!(SpeedRampEngine::from_preset(SpeedRampPreset::Montage, bad_dur, ShutterBlurConfig::default()).is_err());
        let bad_shutter = ShutterBlurConfig { shutter_angle_deg: 400.0, ..Default::default() };
        assert!(SpeedRampEngine::from_preset(SpeedRampPreset::Montage, RationalTime::new(60, 30).unwrap_or(RationalTime::ZERO), bad_shutter).is_err());
    }
}
