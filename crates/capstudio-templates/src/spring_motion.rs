// SPDX-License-Identifier: Apache-2.0

//! Milestone 33.1 — Analytical Spring-Physics Kinetic Motion Graphics Engine.
//!
//! Closed-form damped harmonic oscillator `(stiffness k, damping c, mass m)` across
//! all three regimes (underdamped, critically damped, overdamped) with settling-time
//! epsilon snap, shutter-angle velocity motion blur, and strict 9:16 safe-zone clamping.

use serde::{Deserialize, Serialize};

use crate::engine::NormalizedRect;
use crate::error::{TemplateError, TemplateResult};
use crate::vroll_safe_zone::clamp_rect_to_vroll_safe_zone;

/// Regime classification epsilon around critical damping `zeta == 1.0`.
pub const SPRING_REGIME_EPS: f64 = 1e-6;
/// Maximum shutter blur samples per evaluation.
pub const MAX_SHUTTER_SAMPLES: u32 = 32;

/// Damping regime of the closed-form harmonic oscillator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpringRegime {
    /// Oscillatory decay (`zeta < 1.0 - eps`).
    Underdamped,
    /// Fastest non-oscillatory decay (`|zeta - 1.0| <= eps`).
    CriticallyDamped,
    /// Sluggish monotonic decay (`zeta > 1.0 + eps`).
    Overdamped,
    /// Pure drag or inertial coast (`stiffness == 0.0`).
    Degenerate,
}

/// Physical spring configuration for kinetic motion graphics.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpringConfig {
    /// Spring stiffness `k >= 0.0`.
    pub stiffness: f64,
    /// Viscous damping `c >= 0.0`.
    pub damping: f64,
    /// Mass `m > 0.0`.
    pub mass: f64,
    /// Initial position `x(0)`.
    pub initial_pos: f64,
    /// Initial velocity `v(0)`.
    pub initial_vel: f64,
    /// Target rest position `x_target`.
    pub target: f64,
    /// Position settling tolerance `pos_eps > 0.0`.
    pub pos_eps: f64,
    /// Velocity settling tolerance `vel_eps > 0.0`.
    pub vel_eps: f64,
}

impl Default for SpringConfig {
    fn default() -> Self {
        Self {
            stiffness: 180.0,
            damping: 22.0,
            mass: 1.0,
            initial_pos: 0.0,
            initial_vel: 0.0,
            target: 1.0,
            pos_eps: 1e-3,
            vel_eps: 1e-3,
        }
    }
}

/// Analytical spring state at timestamp `time_sec`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpringState {
    /// Position `x(t)`.
    pub position: f64,
    /// Velocity `v(t)`.
    pub velocity: f64,
    /// Damping ratio `zeta`.
    pub zeta: f64,
    /// Classified oscillator regime.
    pub regime: SpringRegime,
    /// Whether the spring has snapped to rest `(target, 0.0)`.
    pub settled: bool,
}

/// Shutter-angle motion blur sample for a kinetic element.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MotionBlurSample {
    /// Evaluation time in seconds.
    pub time_sec: f64,
    /// Analytical position at `time_sec`.
    pub position: f64,
    /// Linearized velocity offset `v(t_frame) * (t_i - t_frame)`.
    pub velocity_offset: f64,
    /// Equal linear-light blend weight `1 / N`.
    pub weight: f64,
}

/// Kinetic motion-graphic widget family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KineticGraphicKind {
    /// Pop-in callout badge clamped to 9:16 safe zone.
    KineticCallout,
    /// Spring-driven numeric counter (`0 -> target_value`).
    AnimatedCounter,
    /// Radial progress ring (`0.0 -> 1.0`).
    ProgressRing,
    /// Safe-zone lower-third title bar.
    SafeLowerThird,
}

/// Request to evaluate a spring-physics kinetic motion graphic at `time_sec`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KineticMotionRequest {
    /// Graphic kind to evaluate.
    pub kind: KineticGraphicKind,
    /// Spring physics parameters.
    pub spring: SpringConfig,
    /// Frame timestamp in seconds (`>= 0.0`).
    pub time_sec: f64,
    /// Timeline frame rate in frames per second (`> 0.0`).
    pub fps: f64,
    /// Shutter angle in degrees (`0.0..=360.0`; `0.0` bypasses blur).
    pub shutter_angle_deg: f64,
    /// Shutter phase in degrees (`-180.0..=180.0`; centered is `-angle / 2`).
    pub shutter_phase_deg: f64,
    /// Number of stratified motion-blur samples (`1..=32`).
    pub blur_samples: u32,
    /// Optional target counter value for `AnimatedCounter`.
    pub counter_target: f64,
}

/// Evaluated kinetic graphic frame payload.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KineticMotionFrame {
    /// Graphic kind evaluated.
    pub kind: KineticGraphicKind,
    /// Analytical spring state at `time_sec`.
    pub state: SpringState,
    /// Safe-zone-clamped bounding box on the 9:16 canvas.
    pub safe_rect: NormalizedRect,
    /// Resolved counter/progress scalar value.
    pub display_value: f64,
    /// Motion-blur sample list (single sample at `0.0` offset on bypass).
    pub blur_samples: Vec<MotionBlurSample>,
    /// True when shutter blur was bypassed (`shutter_angle == 0` or `samples == 1`).
    pub blur_bypassed: bool,
}

/// Validates spring parameters fail-closed.
pub fn validate_spring_config(cfg: &SpringConfig) -> TemplateResult<()> {
    let all_finite = cfg.stiffness.is_finite()
        && cfg.damping.is_finite()
        && cfg.mass.is_finite()
        && cfg.initial_pos.is_finite()
        && cfg.initial_vel.is_finite()
        && cfg.target.is_finite()
        && cfg.pos_eps.is_finite()
        && cfg.vel_eps.is_finite();
    if !all_finite {
        return Err(TemplateError::InvalidSlotValue { slot: "spring".to_owned(), reason: "spring config contains non-finite value".to_owned() });
    }
    if cfg.mass <= 0.0 {
        return Err(TemplateError::InvalidSlotValue { slot: "spring".to_owned(), reason: "spring mass must be > 0.0".to_owned() });
    }
    if cfg.stiffness < 0.0 || cfg.damping < 0.0 {
        return Err(TemplateError::InvalidSlotValue { slot: "spring".to_owned(), reason: "spring stiffness and damping must be >= 0.0".to_owned() });
    }
    if cfg.pos_eps <= 0.0 || cfg.vel_eps <= 0.0 {
        return Err(TemplateError::InvalidSlotValue { slot: "spring".to_owned(), reason: "spring settling tolerances must be > 0.0".to_owned() });
    }
    Ok(())
}

/// Evaluates the closed-form analytical damped harmonic oscillator at `time_sec`.
pub fn evaluate_spring(cfg: &SpringConfig, time_sec: f64) -> TemplateResult<SpringState> {
    validate_spring_config(cfg)?;
    if !time_sec.is_finite() {
        return Err(TemplateError::InvalidSlotValue { slot: "spring".to_owned(), reason: "time_sec must be finite".to_owned() });
    }
    let u0 = cfg.initial_pos - cfg.target;
    let v0 = cfg.initial_vel;

    if cfg.stiffness == 0.0 {
        if time_sec <= 0.0 {
            return Ok(SpringState {
                position: cfg.initial_pos,
                velocity: v0,
                zeta: 0.0,
                regime: SpringRegime::Degenerate,
                settled: false,
            });
        }
        let (pos, vel) = if cfg.damping == 0.0 {
            (cfg.initial_pos + v0 * time_sec, v0)
        } else {
            let gamma = cfg.damping / cfg.mass;
            let decay = (-gamma * time_sec).exp();
            (cfg.initial_pos + (v0 / gamma) * (1.0 - decay), v0 * decay)
        };
        return Ok(SpringState {
            position: pos,
            velocity: vel,
            zeta: 0.0,
            regime: SpringRegime::Degenerate,
            settled: vel.abs() <= cfg.vel_eps && (pos - cfg.target).abs() <= cfg.pos_eps,
        });
    }

    let omega0 = (cfg.stiffness / cfg.mass).sqrt();
    let zeta = cfg.damping / (2.0 * (cfg.stiffness * cfg.mass).sqrt());
    let regime = if zeta < 1.0 - SPRING_REGIME_EPS {
        SpringRegime::Underdamped
    } else if (zeta - 1.0).abs() <= SPRING_REGIME_EPS {
        SpringRegime::CriticallyDamped
    } else {
        SpringRegime::Overdamped
    };

    // Exact 0-LSB bypass at t <= 0.0.
    if time_sec <= 0.0 {
        return Ok(SpringState {
            position: cfg.initial_pos,
            velocity: v0,
            zeta,
            regime,
            settled: false,
        });
    }

    let (pos, vel) = match regime {
        SpringRegime::Underdamped => {
            let decay_exp = -zeta * omega0 * time_sec;
            if decay_exp < -709.0 {
                (cfg.target, 0.0)
            } else {
                let omega_d = omega0 * (1.0 - zeta * zeta).sqrt();
                let a = u0;
                let b = (v0 + zeta * omega0 * u0) / omega_d;
                let env = decay_exp.exp();
                let cos_t = (omega_d * time_sec).cos();
                let sin_t = (omega_d * time_sec).sin();
                let p = cfg.target + env * (a * cos_t + b * sin_t);
                let v = env
                    * ((-zeta * omega0 * a + omega_d * b) * cos_t
                        + (-zeta * omega0 * b - omega_d * a) * sin_t);
                (p, v)
            }
        }
        SpringRegime::CriticallyDamped => {
            let decay_exp = -omega0 * time_sec;
            if decay_exp < -709.0 {
                (cfg.target, 0.0)
            } else {
                let a = u0;
                let b = v0 + omega0 * u0;
                let env = decay_exp.exp();
                let p = cfg.target + env * (a + b * time_sec);
                let v = env * (b - omega0 * (a + b * time_sec));
                (p, v)
            }
        }
        SpringRegime::Overdamped => {
            let s = (zeta * zeta - 1.0).sqrt();
            let r1 = -omega0 * (zeta - s);
            let r2 = -omega0 * (zeta + s);
            let denom = r1 - r2;
            let c1 = (v0 - r2 * u0) / denom;
            let c2 = (r1 * u0 - v0) / denom;
            let e1 = if r1 * time_sec < -709.0 {
                0.0
            } else {
                (r1 * time_sec).exp()
            };
            let e2 = if r2 * time_sec < -709.0 {
                0.0
            } else {
                (r2 * time_sec).exp()
            };
            let p = cfg.target + c1 * e1 + c2 * e2;
            let v = c1 * r1 * e1 + c2 * r2 * e2;
            (p, v)
        }
        SpringRegime::Degenerate => (cfg.target, 0.0),
    };

    if (pos - cfg.target).abs() <= cfg.pos_eps && vel.abs() <= cfg.vel_eps {
        return Ok(SpringState {
            position: cfg.target,
            velocity: 0.0,
            zeta,
            regime,
            settled: true,
        });
    }

    Ok(SpringState {
        position: pos,
        velocity: vel,
        zeta,
        regime,
        settled: false,
    })
}

/// Evaluates a kinetic motion-graphic frame with shutter-angle motion blur and 9:16 safe-zone clamping.
pub fn evaluate_kinetic_motion(req: &KineticMotionRequest) -> TemplateResult<KineticMotionFrame> {
    if !req.fps.is_finite() || req.fps <= 0.0 {
        return Err(TemplateError::InvalidSlotValue { slot: "spring".to_owned(), reason: "fps must be > 0.0".to_owned() });
    }
    if !req.shutter_angle_deg.is_finite()
        || !(0.0..=360.0).contains(&req.shutter_angle_deg)
        || !req.shutter_phase_deg.is_finite()
        || !(-180.0..=180.0).contains(&req.shutter_phase_deg)
    {
        return Err(TemplateError::InvalidSlotValue { slot: "spring".to_owned(), reason: "shutter angle/phase out of valid bounds".to_owned() });
    }
    if req.blur_samples == 0 || req.blur_samples > MAX_SHUTTER_SAMPLES {
        return Err(TemplateError::InvalidSlotValue { slot: "spring".to_owned(), reason: format!(
            "blur_samples must be in 1..={MAX_SHUTTER_SAMPLES}"
        ) });
    }
    if !req.counter_target.is_finite() {
        return Err(TemplateError::InvalidSlotValue { slot: "spring".to_owned(), reason: "counter_target must be finite".to_owned() });
    }

    let state = evaluate_spring(&req.spring, req.time_sec)?;
    let blur_bypassed = req.shutter_angle_deg == 0.0 || req.blur_samples == 1;
    let mut samples = Vec::with_capacity(if blur_bypassed {
        1
    } else {
        req.blur_samples as usize
    });

    if blur_bypassed {
        samples.push(MotionBlurSample {
            time_sec: req.time_sec,
            position: state.position,
            velocity_offset: 0.0,
            weight: 1.0,
        });
    } else {
        let dt_frame = 1.0 / req.fps;
        let tau = dt_frame * (req.shutter_angle_deg / 360.0);
        let phase_offset = dt_frame * (req.shutter_phase_deg / 360.0);
        let n = f64::from(req.blur_samples);
        let weight = 1.0 / n;
        for i in 0..req.blur_samples {
            let t_i = (req.time_sec + phase_offset + tau * ((f64::from(i) + 0.5) / n)).max(0.0);
            let s_i = evaluate_spring(&req.spring, t_i)?;
            samples.push(MotionBlurSample {
                time_sec: t_i,
                position: s_i.position,
                velocity_offset: state.velocity * (t_i - req.time_sec),
                weight,
            });
        }
    }

    let progress = state.position.clamp(0.0, 1.5);
    let raw_rect = match req.kind {
        KineticGraphicKind::KineticCallout => NormalizedRect {
            x: 0.14 + (1.0 - progress.min(1.0)) as f32 * 0.12,
            y: 0.22,
            w: 0.52,
            h: 0.14,
        },
        KineticGraphicKind::AnimatedCounter => NormalizedRect {
            x: 0.16,
            y: 0.30,
            w: 0.48,
            h: 0.16,
        },
        KineticGraphicKind::ProgressRing => NormalizedRect {
            x: 0.28,
            y: 0.26,
            w: 0.24,
            h: 0.24,
        },
        KineticGraphicKind::SafeLowerThird => NormalizedRect {
            x: 0.12,
            y: 0.50 + (1.0 - progress.min(1.0)) as f32 * 0.10,
            w: 0.58,
            h: 0.12,
        },
    };
    let safe_rect = clamp_rect_to_vroll_safe_zone(raw_rect);
    let display_value = match req.kind {
        KineticGraphicKind::AnimatedCounter => state.position * req.counter_target,
        KineticGraphicKind::ProgressRing => state.position.clamp(0.0, 1.0),
        _ => state.position,
    };

    Ok(KineticMotionFrame {
        kind: req.kind,
        state,
        safe_rect,
        display_value,
        blur_samples: samples,
        blur_bypassed,
    })
}
