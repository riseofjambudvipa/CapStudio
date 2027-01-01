// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Real-time 3D/4D Gaussian Splatting (`gsplat` Apache-2.0) virtual studio relighting
//! coupled with `ParabolicFlyToRig` camera fly-throughs and optional `CsgNode` cutaway
//! stencil clipping within the `<= 128 MiB` mobile VRAM ceiling and `100+ FPS` budget.

use serde::{Deserialize, Serialize};

use crate::camera::{CameraPose, ParabolicFlyToRig};
use crate::csg::CsgNode;
use crate::error::{Render3dError, Render3dResult};
use crate::math::Vec3;

/// Mobile VRAM ceiling in MiB for on-device 3D/4D Gaussian Splatting.
pub const RENDER_3D_SPLAT_MAX_VRAM_MIB: u32 = 128;
/// Maximum supported splat count per real-time mobile/desktop studio pass.
pub const RENDER_3D_MAX_SPLATS: u32 = 65_536;
/// Maximum evaluated parabolic fly-through frames per request.
pub const RENDER_3D_MAX_FRAMES: u32 = 240;
/// 100+ FPS frame budget threshold in milliseconds.
pub const RENDER_3D_TARGET_FRAME_MS: f32 = 10.0;

/// Validated request for 3D/4D Gaussian Splatting virtual studio relighting & fly-through.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SplatStudioRelightRequest {
    /// Commercial-safe model identifier (e.g., `gsplat-webgpu-v1`, `open-3dgs-int8`).
    pub model_id: String,
    /// SPDX license identifier (`Apache-2.0`, `MIT`, `BSD-3-Clause`, `BSD-2-Clause`, `CC0-1.0`).
    pub license: String,
    /// Estimated VRAM footprint in MiB (`1..=128`).
    pub estimated_vram_mib: u32,
    /// Number of 3D/4D Gaussian splats (`1..=65536`).
    pub splat_count: u32,
    /// Number of frames sampled along the parabolic fly-through (`1..=240`).
    pub frame_count: u32,
    /// Playback frame rate (`12.0..=240.0`).
    pub fps: f32,
    /// Parabolic elevation lift at midpoint (`0.0..=20.0`).
    pub arc_height: f32,
    /// Key light intensity (`0.0..=2.0`).
    pub key_light_intensity: f32,
    /// Key light azimuth angle in degrees (`-360.0..=360.0`).
    pub key_azimuth_deg: f32,
    /// Key light correlated color temperature in Kelvin (`2000.0..=10000.0`).
    pub key_kelvin: f32,
    /// Fill light intensity (`0.0..=1.5`).
    pub fill_light_intensity: f32,
    /// Rim/edge Fresnel light intensity (`0.0..=2.0`).
    pub rim_light_intensity: f32,
    /// Optional CSG X-axis cutaway plane coordinate (clips splats with `x > cutaway_plane_x`).
    pub cutaway_plane_x: Option<f32>,
    /// Explicit 0-LSB bypass flag (preserves base linear RGB bit-for-bit).
    pub bypass: bool,
}

impl Default for SplatStudioRelightRequest {
    fn default() -> Self {
        Self {
            model_id: "gsplat-webgpu-v1".to_owned(),
            license: "Apache-2.0".to_owned(),
            estimated_vram_mib: 96,
            splat_count: 64,
            frame_count: 12,
            fps: 60.0,
            arc_height: 2.5,
            key_light_intensity: 0.90,
            key_azimuth_deg: 45.0,
            key_kelvin: 5600.0,
            fill_light_intensity: 0.35,
            rim_light_intensity: 0.40,
            cutaway_plane_x: None,
            bypass: false,
        }
    }
}

/// Telemetry for one evaluated fly-through frame.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SplatRelightFrameSummary {
    pub frame_index: u32,
    pub progress_t: f32,
    pub camera_eye: [f32; 3],
    pub visible_splats: u32,
    pub cutaway_clipped_splats: u32,
    pub mean_relight_luma: f32,
}

/// Aggregate evaluation report for 3D/4D Gaussian Splatting virtual studio relighting.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SplatStudioRelightReport {
    pub model_id: String,
    pub license: String,
    pub splat_count: u32,
    pub frame_count: u32,
    pub estimated_vram_mib: u32,
    pub vram_within_mobile_cap: bool,
    pub estimated_frame_ms: f32,
    pub estimated_fps: f32,
    pub meets_100fps_budget: bool,
    pub is_zero_lsb_bypass: bool,
    pub max_luma_delta: f32,
    pub total_cutaway_clipped: u32,
    pub key_tint_rgb: [f32; 3],
    pub frames: Vec<SplatRelightFrameSummary>,
}

fn canonical_ascii_token(raw: &str) -> String {
    raw.bytes()
        .filter(|b| b.is_ascii_alphanumeric())
        .map(|b| (b as char).to_ascii_lowercase())
        .collect()
}

/// Enforces the Zero-GPL commercial-safe license & positive model-family firewall for 3DGS.
pub fn validate_splat_relight_firewall(
    model_id: &str,
    license: &str,
    estimated_vram_mib: u32,
) -> Render3dResult<()> {
    if !model_id.is_ascii() || !license.is_ascii() {
        return Err(Render3dError::LicenseFirewallBlocked {
            reason: "non-ASCII homoglyph characters rejected in model_id or license".to_owned(),
        });
    }
    let model_norm = canonical_ascii_token(model_id);
    let lic_norm = canonical_ascii_token(license);

    const BLOCKED_MODELS: [&str; 7] = [
        "inria",
        "graphdeco",
        "gpl",
        "agpl",
        "ccbync",
        "noncommercial",
        "researchonly",
    ];
    let has_nc_segment = model_id
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|seg| seg.eq_ignore_ascii_case("nc"));
    if has_nc_segment || BLOCKED_MODELS.iter().any(|b| model_norm.contains(b)) {
        return Err(Render3dError::LicenseFirewallBlocked {
            reason: format!("blocked non-commercial/copyleft 3DGS model '{model_id}'"),
        });
    }
    let allowed_family = model_norm.starts_with("gsplat") || model_norm.starts_with("open3dgs");
    if !allowed_family {
        return Err(Render3dError::LicenseFirewallBlocked {
            reason: format!(
                "model_id '{model_id}' is not in the commercial-safe allowlist (gsplat*, open-3dgs*)"
            ),
        });
    }

    const ALLOWED_LICENSES: [&str; 5] = [
        "apache20",
        "mit",
        "bsd3clause",
        "bsd2clause",
        "cc010",
    ];
    if !ALLOWED_LICENSES.contains(&lic_norm.as_str()) {
        return Err(Render3dError::LicenseFirewallBlocked {
            reason: format!("license '{license}' is blocked by Zero-GPL commercial firewall"),
        });
    }

    if estimated_vram_mib == 0 || estimated_vram_mib > RENDER_3D_SPLAT_MAX_VRAM_MIB {
        return Err(Render3dError::InvalidSplatRelight {
            reason: format!(
                "estimated_vram_mib {estimated_vram_mib} must be within 1..={RENDER_3D_SPLAT_MAX_VRAM_MIB}"
            ),
        });
    }
    Ok(())
}

/// Converts correlated color temperature (`2000..=10000 K`) to normalized linear RGB tint.
fn kelvin_to_linear_tint(kelvin: f32) -> [f32; 3] {
    let t = ((kelvin.clamp(2000.0, 10000.0) - 5600.0) / 4400.0).clamp(-1.0, 1.0);
    if t >= 0.0 {
        // Cool studio fill/key (blue shift)
        [(1.0 - 0.18 * t).clamp(0.7, 1.0), (1.0 - 0.06 * t).clamp(0.85, 1.0), 1.0]
    } else {
        // Warm tungsten key (amber shift)
        let w = -t;
        [1.0, (1.0 - 0.14 * w).clamp(0.75, 1.0), (1.0 - 0.34 * w).clamp(0.55, 1.0)]
    }
}

fn validate_request(req: &SplatStudioRelightRequest) -> Render3dResult<()> {
    validate_splat_relight_firewall(&req.model_id, &req.license, req.estimated_vram_mib)?;
    if req.splat_count == 0 || req.splat_count > RENDER_3D_MAX_SPLATS {
        return Err(Render3dError::InvalidSplatRelight {
            reason: format!("splat_count {} must be in 1..={RENDER_3D_MAX_SPLATS}", req.splat_count),
        });
    }
    if req.frame_count == 0 || req.frame_count > RENDER_3D_MAX_FRAMES {
        return Err(Render3dError::InvalidSplatRelight {
            reason: format!("frame_count {} must be in 1..={RENDER_3D_MAX_FRAMES}", req.frame_count),
        });
    }
    if !req.fps.is_finite() || !(12.0..=240.0).contains(&req.fps) {
        return Err(Render3dError::InvalidSplatRelight {
            reason: "fps must be finite and in 12.0..=240.0".to_owned(),
        });
    }
    if !req.arc_height.is_finite() || !(0.0..=20.0).contains(&req.arc_height) {
        return Err(Render3dError::InvalidSplatRelight {
            reason: "arc_height must be finite and in 0.0..=20.0".to_owned(),
        });
    }
    let intensities_ok = req.key_light_intensity.is_finite()
        && (0.0..=2.0).contains(&req.key_light_intensity)
        && req.fill_light_intensity.is_finite()
        && (0.0..=1.5).contains(&req.fill_light_intensity)
        && req.rim_light_intensity.is_finite()
        && (0.0..=2.0).contains(&req.rim_light_intensity)
        && req.key_azimuth_deg.is_finite()
        && (-360.0..=360.0).contains(&req.key_azimuth_deg)
        && req.key_kelvin.is_finite()
        && (2000.0..=10000.0).contains(&req.key_kelvin);
    if !intensities_ok {
        return Err(Render3dError::InvalidSplatRelight {
            reason: "lighting intensities, azimuth, or Kelvin temperature out of bounds".to_owned(),
        });
    }
    if let Some(cut_x) = req.cutaway_plane_x
        && (!cut_x.is_finite() || !(-100.0..=100.0).contains(&cut_x))
    {
        return Err(Render3dError::InvalidSplatRelight {
            reason: "cutaway_plane_x must be finite and in -100.0..=100.0".to_owned(),
        });
    }
    Ok(())
}

/// Evaluates a real-time 3D/4D Gaussian Splatting virtual studio relighting pass along a
/// `ParabolicFlyToRig` camera path with optional `CsgNode` cutaway stencil clipping.
pub fn evaluate_splat_studio_relight(
    req: &SplatStudioRelightRequest,
) -> Render3dResult<SplatStudioRelightReport> {
    validate_request(req)?;

    let rig = ParabolicFlyToRig {
        start: CameraPose {
            eye: Vec3::new(-3.0, 1.5, 6.0),
            target: Vec3::new(0.0, 0.0, 0.0),
            fov_y_deg: 48.0,
        },
        end: CameraPose {
            eye: Vec3::new(3.0, 1.8, 4.5),
            target: Vec3::new(0.0, 0.2, 0.0),
            fov_y_deg: 38.0,
        },
        arc_height: req.arc_height,
        mid_fov_boost_deg: 4.0,
        aspect_ratio: 16.0 / 9.0,
        near_clip: 0.1,
        far_clip: 250.0,
    };
    rig.validate()?;

    let cutaway_node = req.cutaway_plane_x.map(|cut_x| CsgNode::CutawayPlane {
        origin: Vec3::new(cut_x, 0.0, 0.0),
        normal: Vec3::new(1.0, 0.0, 0.0),
    });

    let is_zero_lsb_bypass = req.bypass
        || (req.key_light_intensity == 0.0
            && req.fill_light_intensity == 0.0
            && req.rim_light_intensity == 0.0);

    let key_tint = kelvin_to_linear_tint(req.key_kelvin);
    let az = req.key_azimuth_deg.to_radians();
    let key_dir = Vec3::new(az.cos(), 0.65, az.sin())
        .try_normalize()
        .unwrap_or(Vec3::UP);
    let fill_dir = Vec3::new(-az.cos(), 0.30, -az.sin())
        .try_normalize()
        .unwrap_or(Vec3::UP);

    // Sample up to 256 deterministic representative splats for fast CPU oracle evaluation.
    let probe_count = req.splat_count.min(256);
    let mut frames = Vec::with_capacity(req.frame_count as usize);
    let mut max_luma_delta = 0.0_f32;
    let mut total_cutaway_clipped = 0_u32;

    for idx in 0..req.frame_count {
        let t = if req.frame_count == 1 {
            0.0
        } else {
            idx as f32 / (req.frame_count - 1) as f32
        };
        let cam = rig.evaluate(t)?;
        let time_sec = idx as f32 / req.fps;

        let mut visible = 0_u32;
        let mut clipped = 0_u32;
        let mut luma_sum = 0.0_f32;

        for s in 0..probe_count {
            let phase = s as f32 * 0.618_034;
            let pos = Vec3::new(
                (phase * 1.3 + time_sec * 0.25).sin() * 2.2,
                (phase * 0.9).cos() * 1.2,
                (phase * 1.7 - time_sec * 0.15).cos() * 2.0,
            );

            if let Some(ref cut) = cutaway_node {
                let sample = cut.evaluate_stencil_clip(pos, 0.02)?;
                if sample.clipped {
                    clipped += 1;
                    continue;
                }
            }

            let dist = (pos - cam.pose.eye).length();
            if dist < rig.near_clip || dist > rig.far_clip {
                continue;
            }
            visible += 1;

            let normal = pos.try_normalize().unwrap_or(Vec3::UP);
            let view_dir = (cam.pose.eye - pos).try_normalize().unwrap_or(Vec3::UP);
            let base_rgb = [0.42_f32, 0.46_f32, 0.52_f32];
            let base_luma = 0.2126 * base_rgb[0] + 0.7152 * base_rgb[1] + 0.0722 * base_rgb[2];

            let relit_luma = if is_zero_lsb_bypass {
                base_luma
            } else {
                let n_dot_key = normal.dot(key_dir).max(0.0);
                let n_dot_fill = normal.dot(fill_dir).max(0.0);
                let rim = (1.0 - normal.dot(view_dir).abs()).powi(2);

                let r = (base_rgb[0]
                    * (0.25
                        + n_dot_key * req.key_light_intensity * key_tint[0]
                        + n_dot_fill * req.fill_light_intensity
                        + rim * req.rim_light_intensity))
                    .clamp(0.0, 1.0);
                let g = (base_rgb[1]
                    * (0.25
                        + n_dot_key * req.key_light_intensity * key_tint[1]
                        + n_dot_fill * req.fill_light_intensity
                        + rim * req.rim_light_intensity))
                    .clamp(0.0, 1.0);
                let b = (base_rgb[2]
                    * (0.25
                        + n_dot_key * req.key_light_intensity * key_tint[2]
                        + n_dot_fill * req.fill_light_intensity
                        + rim * req.rim_light_intensity))
                    .clamp(0.0, 1.0);
                0.2126 * r + 0.7152 * g + 0.0722 * b
            };

            let delta = (relit_luma - base_luma).abs();
            if delta > max_luma_delta {
                max_luma_delta = delta;
            }
            luma_sum += relit_luma;
        }

        // Scale representative counts back to full splat_count deterministically.
        let scale = req.splat_count as f32 / probe_count as f32;
        let scaled_visible = ((visible as f32) * scale).round() as u32;
        let scaled_clipped = ((clipped as f32) * scale).round() as u32;
        total_cutaway_clipped = total_cutaway_clipped.saturating_add(scaled_clipped);

        let mean_luma = if visible > 0 {
            luma_sum / visible as f32
        } else {
            0.0
        };

        frames.push(SplatRelightFrameSummary {
            frame_index: idx,
            progress_t: t,
            camera_eye: [cam.pose.eye.x, cam.pose.eye.y, cam.pose.eye.z],
            visible_splats: scaled_visible,
            cutaway_clipped_splats: scaled_clipped,
            mean_relight_luma: mean_luma,
        });
    }

    // Deterministic WebGPU compute sort + 3-point relight frame cost model (ms).
    let splat_k = req.splat_count as f32 / 1024.0;
    let relight_cost = if is_zero_lsb_bypass { 0.15 } else { 0.45 };
    let cutaway_cost = if req.cutaway_plane_x.is_some() { 0.12 } else { 0.0 };
    let estimated_frame_ms = (1.10 + splat_k * 0.085 + relight_cost + cutaway_cost).max(0.5);
    let estimated_fps = 1000.0 / estimated_frame_ms;

    Ok(SplatStudioRelightReport {
        model_id: req.model_id.clone(),
        license: req.license.clone(),
        splat_count: req.splat_count,
        frame_count: req.frame_count,
        estimated_vram_mib: req.estimated_vram_mib,
        vram_within_mobile_cap: req.estimated_vram_mib <= RENDER_3D_SPLAT_MAX_VRAM_MIB,
        estimated_frame_ms,
        estimated_fps,
        meets_100fps_budget: estimated_frame_ms <= RENDER_3D_TARGET_FRAME_MS,
        is_zero_lsb_bypass,
        max_luma_delta,
        total_cutaway_clipped,
        key_tint_rgb: key_tint,
        frames,
    })
}
