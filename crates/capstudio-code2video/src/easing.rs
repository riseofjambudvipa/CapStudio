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
    /// Critically/under-damped spring evaluated analytically for 100% deterministic playback.
    DampedSpring {
        stiffness: f32,
        damping: f32,
    },
}

impl MotionCurve {
    /// Validates curve parameters.
    pub fn validate(self) -> Code2VideoResult<()> {
        if let Self::DampedSpring { stiffness, damping } = self
            && (!stiffness.is_finite()
                || !damping.is_finite()
                || stiffness <= 0.0
                || damping <= 0.0)
        {
            return Err(Code2VideoError::InvalidMotionCurve {
                reason: "spring stiffness and damping must be finite and strictly positive",
            });
        }
        Ok(())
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
            Self::EaseOutCubic => {
                let inv = 1.0 - u;
                1.0 - inv * inv * inv
            }
            Self::EaseInOutQuart => {
                if u < 0.5 {
                    8.0 * u * u * u * u
                } else {
                    let inv = -2.0 * u + 2.0;
                    1.0 - (inv * inv * inv * inv) * 0.5
                }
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
        };
        Ok(value)
    }
}
