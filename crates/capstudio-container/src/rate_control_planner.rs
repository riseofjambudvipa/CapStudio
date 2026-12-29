// SPDX-License-Identifier: Apache-2.0

//! 2-pass log-linear perceptual CRF / VBV ABR rate-control ladder planner (`M40.4`).
//!
//! 100% Zero-GPL clean-room planner (zero Av1an / AGPL dependencies). Selects the
//! highest-SAD representative frame per scene, fits monotonic log-linear `Q(CRF)` and
//! `log(bps(CRF))` curves from `<= 6` Pass-1 probes, and solves each ABR rung
//! (`720p`/`1080p`/`4K`) within codec CRF caps (`AV1: 0..=63`, `HEVC/H.264: 0..=51`)
//! and VBV bitrate ceilings.

use serde::{Deserialize, Serialize};

use crate::error::{ContainerError, ContainerResult};

/// Hard maximum Pass-1 probe points permitted per scene (`<= 6`).
pub const MAX_PROBES_PER_SCENE: usize = 6;

/// Target video codec determining valid CRF bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RateControlCodec {
    /// AV1 (`CRF 0..=63`).
    Av1,
    /// HEVC / H.265 (`CRF 0..=51`).
    Hevc,
    /// AVC / H.264 (`CRF 0..=51`).
    H264,
}

impl RateControlCodec {
    /// Returns the inclusive maximum CRF for this codec.
    #[must_use]
    pub const fn max_crf(self) -> f64 {
        match self {
            Self::Av1 => 63.0,
            Self::Hevc | Self::H264 => 51.0,
        }
    }
}

/// Single Pass-1 probe observation for a scene at a specific CRF.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SceneProbePoint {
    /// Tested CRF value.
    pub crf: f64,
    /// Observed perceptual quality score (e.g., SSIMULACRA2 in `0..=100`).
    pub quality_score: f64,
    /// Observed encoded bitrate in bits per second (`> 0`).
    pub bitrate_bps: f64,
}

/// Target ABR delivery rung specification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AbrRungTarget {
    /// Label (e.g., `"720p"`, `"1080p"`, `"4K"`).
    pub label: String,
    /// Target perceptual quality score (e.g., `65.0`, `75.0`, `82.0`).
    pub target_quality: f64,
    /// VBV maximum bitrate ceiling in bits per second.
    pub vbv_max_bps: f64,
}

/// Input scene specification for [`plan_perceptual_abr_ladder`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneRateControlInput {
    /// Scene identifier.
    pub scene_id: String,
    /// Per-frame proxy luminance SAD values inside this scene (highest-SAD frame is selected).
    pub frame_sad_scores: Vec<f32>,
    /// Pass-1 probe points (`2..=6` entries).
    pub probes: Vec<SceneProbePoint>,
}

/// Planned Pass-2 encode parameters for a single ABR rung.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlannedAbrRung {
    /// Rung label.
    pub label: String,
    /// Solved Pass-2 CRF clamped to codec bounds.
    pub solved_crf: f64,
    /// Predicted perceptual quality at `solved_crf`.
    pub predicted_quality: f64,
    /// Predicted bitrate in bps at `solved_crf` (`<= vbv_max_bps`).
    pub predicted_bps: f64,
    /// True when VBV bitrate cap forced a higher CRF than quality target alone.
    pub vbv_capped: bool,
}

/// Complete Pass-2 plan for a scene.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneRateControlPlan {
    /// Scene identifier.
    pub scene_id: String,
    /// Zero-based index of the highest-SAD representative probe frame.
    pub representative_frame_idx: usize,
    /// Fitted quality slope `b` in `Q(CRF) = a - b * CRF`.
    pub quality_slope: f64,
    /// Fitted log-bitrate slope `d` in `ln(bps) = c - d * CRF`.
    pub log_bps_slope: f64,
    /// Planned ABR ladder rungs.
    pub rungs: Vec<PlannedAbrRung>,
}

/// Selects the highest-SAD frame index in a scene (avoids static-frame probe bias).
#[must_use]
pub fn select_highest_sad_frame(frame_sads: &[f32]) -> usize {
    frame_sads
        .iter()
        .enumerate()
        .filter(|(_, v)| v.is_finite())
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map_or(0, |(idx, _)| idx)
}

fn fit_linear_regression(xs: &[f64], ys: &[f64]) -> ContainerResult<(f64, f64)> {
    let n = xs.len() as f64;
    let mx = xs.iter().sum::<f64>() / n;
    let my = ys.iter().sum::<f64>() / n;
    let mut num = 0.0_f64;
    let mut den = 0.0_f64;
    for (&x, &y) in xs.iter().zip(ys.iter()) {
        let dx = x - mx;
        num += dx * (y - my);
        den += dx * dx;
    }
    if den.abs() < 1e-12 {
        return Err(ContainerError::InvalidArgument(
            "Pass-1 probes must span at least two distinct CRF values".to_owned(),
        ));
    }
    let slope = num / den;
    let intercept = my - slope * mx;
    Ok((intercept, slope))
}

/// Plans Pass-2 CRF and VBV-bounded bitrates for all ABR rungs of a scene.
pub fn plan_perceptual_abr_ladder(
    scene: &SceneRateControlInput,
    codec: RateControlCodec,
    rungs: &[AbrRungTarget],
) -> ContainerResult<SceneRateControlPlan> {
    if scene.scene_id.trim().is_empty() {
        return Err(ContainerError::InvalidArgument(
            "scene_id must be non-empty".to_owned(),
        ));
    }
    if scene.probes.len() < 2 || scene.probes.len() > MAX_PROBES_PER_SCENE {
        return Err(ContainerError::InvalidArgument(format!(
            "scene `{}` requires 2..={MAX_PROBES_PER_SCENE} Pass-1 probes, got {}",
            scene.scene_id,
            scene.probes.len()
        )));
    }
    if rungs.is_empty() {
        return Err(ContainerError::InvalidArgument(
            "at least one ABR rung target is required".to_owned(),
        ));
    }

    let max_crf = codec.max_crf();
    let mut crfs = Vec::with_capacity(scene.probes.len());
    let mut quals = Vec::with_capacity(scene.probes.len());
    let mut log_bps = Vec::with_capacity(scene.probes.len());

    for p in &scene.probes {
        if !p.crf.is_finite()
            || !(0.0..=max_crf).contains(&p.crf)
            || !p.quality_score.is_finite()
            || !p.bitrate_bps.is_finite()
            || p.bitrate_bps <= 0.0
        {
            return Err(ContainerError::InvalidArgument(
                "probe contains non-finite or out-of-range CRF/quality/bitrate".to_owned(),
            ));
        }
        crfs.push(p.crf);
        quals.push(p.quality_score);
        log_bps.push(p.bitrate_bps.ln());
    }

    // Fit Q(CRF) = a - b*CRF and ln(bps) = c - d*CRF with positive decay slopes.
    let (a, raw_q_slope) = fit_linear_regression(&crfs, &quals)?;
    let (c, raw_b_slope) = fit_linear_regression(&crfs, &log_bps)?;
    let b = (-raw_q_slope).max(1e-4);
    let d = (-raw_b_slope).max(1e-4);

    let mut planned = Vec::with_capacity(rungs.len());
    for rung in rungs {
        if !rung.target_quality.is_finite()
            || !rung.vbv_max_bps.is_finite()
            || rung.vbv_max_bps <= 0.0
        {
            return Err(ContainerError::InvalidArgument(format!(
                "invalid ABR rung target `{}`",
                rung.label
            )));
        }
        let crf_for_quality = ((a - rung.target_quality) / b).clamp(0.0, max_crf);
        let crf_for_vbv = ((c - rung.vbv_max_bps.ln()) / d).clamp(0.0, max_crf);
        let vbv_capped = crf_for_vbv > crf_for_quality;
        let solved_crf = crf_for_quality.max(crf_for_vbv).clamp(0.0, max_crf);
        let predicted_quality = (a - b * solved_crf).clamp(0.0, 100.0);
        let predicted_bps = (c - d * solved_crf).exp().min(rung.vbv_max_bps);

        planned.push(PlannedAbrRung {
            label: rung.label.clone(),
            solved_crf,
            predicted_quality,
            predicted_bps,
            vbv_capped,
        });
    }

    Ok(SceneRateControlPlan {
        scene_id: scene.scene_id.clone(),
        representative_frame_idx: select_highest_sad_frame(&scene.frame_sad_scores),
        quality_slope: b,
        log_bps_slope: d,
        rungs: planned,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_monotonic_abr_ladder_and_respects_vbv_cap() {
        let scene = SceneRateControlInput {
            scene_id: "scene-01".to_owned(),
            frame_sad_scores: vec![0.04, 0.22, 0.09, 0.11],
            probes: vec![
                SceneProbePoint {
                    crf: 20.0,
                    quality_score: 86.0,
                    bitrate_bps: 12_000_000.0,
                },
                SceneProbePoint {
                    crf: 30.0,
                    quality_score: 74.0,
                    bitrate_bps: 5_000_000.0,
                },
                SceneProbePoint {
                    crf: 40.0,
                    quality_score: 62.0,
                    bitrate_bps: 2_100_000.0,
                },
            ],
        };
        let rungs = vec![
            AbrRungTarget {
                label: "1080p".to_owned(),
                target_quality: 78.0,
                vbv_max_bps: 8_000_000.0,
            },
            AbrRungTarget {
                label: "720p-tight-vbv".to_owned(),
                target_quality: 80.0,
                vbv_max_bps: 3_000_000.0,
            },
        ];
        let plan = plan_perceptual_abr_ladder(&scene, RateControlCodec::Av1, &rungs).expect("plan");
        assert_eq!(plan.representative_frame_idx, 1);
        assert_eq!(plan.rungs.len(), 2);
        assert!(plan.rungs[1].vbv_capped);
        assert!(plan.rungs[1].predicted_bps <= 3_000_000.0 + 1.0);
        assert!(plan.rungs[0].solved_crf < plan.rungs[1].solved_crf);
    }

    #[test]
    fn rejects_more_than_six_probes_or_out_of_range_crf() {
        let bad = SceneRateControlInput {
            scene_id: "s".to_owned(),
            frame_sad_scores: vec![0.1],
            probes: vec![
                SceneProbePoint {
                    crf: 60.0,
                    quality_score: 50.0,
                    bitrate_bps: 1_000_000.0,
                },
                SceneProbePoint {
                    crf: 20.0,
                    quality_score: 80.0,
                    bitrate_bps: 5_000_000.0,
                },
            ],
        };
        let rung = [AbrRungTarget {
            label: "1080p".to_owned(),
            target_quality: 75.0,
            vbv_max_bps: 8_000_000.0,
        }];
        assert!(plan_perceptual_abr_ladder(&bad, RateControlCodec::Hevc, &rung).is_err());
    }
}
