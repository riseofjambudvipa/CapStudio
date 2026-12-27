// SPDX-License-Identifier: Apache-2.0

//! Deterministic procedural motion curves and analytical damped spring evaluation.

use serde::{Deserialize, Serialize};

use crate::error::{Code2VideoError, Code2VideoResult};

/// Procedural animation curve used to interpolate properties across element lifetime.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum MotionCurve {
    Linear,
    EaseOutCubic,
    EaseInOutQuart,
    EaseInOutCubic,
    EaseOutExpo,
    /// Smooth cubic ease-out with configurable overshoot amount.
    EaseOutBack { overshoot: f32 },
    /// Deterministic cubic Bezier curve (8-iteration Newton-Raphson + bisection fallback).
    CubicBezier { x1: f32, y1: f32, x2: f32, y2: f32 },
    /// Critically/under-damped spring evaluated analytically for 100% deterministic playback.
    DampedSpring { stiffness: f32, damping: f32 },
    /// Exact closed-form 3-regime damped harmonic oscillator (underdamped, critical, overdamped).
    AnalyticalSpring { stiffness: f64, damping: f64, mass: f64 },
}

impl MotionCurve {
    /// Validates curve parameters.
    pub fn validate(self) -> Code2VideoResult<()> {
        let err = |reason| Err(Code2VideoError::InvalidMotionCurve { reason });
        match self {
            Self::DampedSpring { stiffness, damping }
                if !stiffness.is_finite() || !damping.is_finite() || stiffness <= 0.0 || damping <= 0.0 =>
            {
                err("spring stiffness and damping must be finite and strictly positive")
            }
            Self::AnalyticalSpring { stiffness, damping, mass }
                if !stiffness.is_finite()
                    || !damping.is_finite()
                    || !mass.is_finite()
                    || stiffness <= 0.0
                    || damping <= 0.0
                    || mass <= 0.0 =>
            {
                err("analytical spring stiffness, damping, and mass must be finite and > 0")
            }
            Self::EaseOutBack { overshoot } if !overshoot.is_finite() => {
                err("ease-out-back overshoot must be finite")
            }
            Self::CubicBezier { x1, y1, x2, y2 }
                if !x1.is_finite() || !y1.is_finite() || !x2.is_finite() || !y2.is_finite() =>
            {
                err("cubic bezier control points must be finite")
            }
            _ => Ok(()),
        }
    }

    /// Evaluates the curve at normalized time `t` clamped to `[0.0, 1.0]`.
    pub fn evaluate(self, t: f32) -> Code2VideoResult<f32> {
        self.validate()?;
        if !t.is_finite() {
            return Err(Code2VideoError::InvalidMotionCurve {
                reason: "normalized time t must be finite",
            });
        }
        let u = t.clamp(0.0, 1.0);
        let value = match self {
            Self::Linear => u,
            Self::EaseOutCubic => 1.0 - (1.0 - u).powi(3),
            Self::EaseInOutQuart => {
                if u < 0.5 { 8.0 * u.powi(4) } else { 1.0 - (-2.0 * u + 2.0).powi(4) * 0.5 }
            }
            Self::EaseInOutCubic => {
                if u < 0.5 { 4.0 * u.powi(3) } else { 1.0 - (-2.0 * u + 2.0).powi(3) * 0.5 }
            }
            Self::EaseOutExpo => {
                if u <= 0.0 { 0.0 } else if u >= 1.0 { 1.0 } else { 1.0 - 2.0_f32.powf(-10.0 * u) }
            }
            Self::EaseOutBack { overshoot: c1 } => {
                let inv = u - 1.0;
                1.0 + (c1 + 1.0) * inv.powi(3) + c1 * inv.powi(2)
            }
            Self::CubicBezier { x1, y1, x2, y2 } => {
                eval_cubic_bezier(u, x1.clamp(0.0, 1.0), y1, x2.clamp(0.0, 1.0), y2)
            }
            Self::DampedSpring { stiffness, damping } => {
                if u <= 0.0 {
                    0.0
                } else if u >= 1.0 {
                    1.0
                } else {
                    let omega = stiffness.sqrt();
                    let zeta = damping / (2.0 * omega);
                    let decay = (-zeta * omega * u).exp();
                    let osc = (omega * u * (1.0 - zeta * zeta).abs().sqrt().max(0.1)).cos();
                    (1.0 - decay * osc).clamp(0.0, 1.35)
                }
            }
            Self::AnalyticalSpring { stiffness, damping, mass } => {
                eval_analytical_spring(f64::from(u), stiffness, damping, mass) as f32
            }
        };
        Ok(value)
    }

    /// Mixes the curve discriminant and parameters into a deterministic hash callback.
    pub fn mix_into_hash(self, mix: &mut impl FnMut(&[u8])) {
        match self {
            Self::Linear => mix(&[0]),
            Self::EaseOutCubic => mix(&[1]),
            Self::EaseInOutQuart => mix(&[2]),
            Self::EaseInOutCubic => mix(&[3]),
            Self::EaseOutExpo => mix(&[4]),
            Self::EaseOutBack { overshoot } => {
                mix(&[5]);
                mix(&overshoot.to_bits().to_le_bytes());
            }
            Self::CubicBezier { x1, y1, x2, y2 } => {
                mix(&[6]);
                for v in [x1, y1, x2, y2] {
                    mix(&v.to_bits().to_le_bytes());
                }
            }
            Self::DampedSpring { stiffness, damping } => {
                mix(&[7]);
                mix(&stiffness.to_bits().to_le_bytes());
                mix(&damping.to_bits().to_le_bytes());
            }
            Self::AnalyticalSpring { stiffness, damping, mass } => {
                mix(&[8]);
                for v in [stiffness, damping, mass] {
                    mix(&v.to_bits().to_le_bytes());
                }
            }
        }
    }
}

fn eval_cubic_bezier(u: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    if u <= 0.0 || u >= 1.0 {
        return u.clamp(0.0, 1.0);
    }
    let bez = |s: f32, p1: f32, p2: f32| {
        let inv = 1.0 - s;
        3.0 * inv * inv * s * p1 + 3.0 * inv * s * s * p2 + s * s * s
    };
    let dbez = |s: f32, p1: f32, p2: f32| {
        let inv = 1.0 - s;
        3.0 * inv * inv * p1 + 6.0 * inv * s * (p2 - p1) + 3.0 * s * s * (1.0 - p2)
    };
    let (mut s, mut lo, mut hi) = (u, 0.0_f32, 1.0_f32);
    for _ in 0..8 {
        let err = bez(s, x1, x2) - u;
        if err.abs() < 1e-5 {
            break;
        }
        if err < 0.0 { lo = s; } else { hi = s; }
        let dx = dbez(s, x1, x2);
        let next = if dx.abs() > 1e-6 { s - err / dx } else { 0.5 * (lo + hi) };
        s = if next > lo && next < hi { next } else { 0.5 * (lo + hi) };
    }
    bez(s.clamp(0.0, 1.0), y1, y2)
}

#[inline]
fn guarded_exp(arg: f64) -> f64 {
    if arg < -709.0 { 0.0 } else { arg.exp() }
}

fn eval_analytical_spring(t: f64, stiffness: f64, damping: f64, mass: f64) -> f64 {
    if t <= 0.0 {
        return 0.0;
    }
    let omega0 = (stiffness / mass).sqrt();
    let zeta = damping / (2.0 * (stiffness * mass).sqrt());
    if zeta < 1.0 - 1e-6 {
        let omega_d = omega0 * (1.0 - zeta * zeta).sqrt();
        let decay = guarded_exp(-zeta * omega0 * t);
        1.0 - decay * ((omega_d * t).cos() + (zeta * omega0 / omega_d) * (omega_d * t).sin())
    } else if (zeta - 1.0).abs() <= 1e-6 {
        1.0 - guarded_exp(-omega0 * t) * (1.0 + omega0 * t)
    } else {
        let root = (zeta * zeta - 1.0).sqrt();
        let r1 = -omega0 * (zeta - root);
        let r2 = -omega0 * (zeta + root);
        1.0 - (r2 * guarded_exp(r1 * t) - r1 * guarded_exp(r2 * t)) / (r2 - r1)
    }
}
