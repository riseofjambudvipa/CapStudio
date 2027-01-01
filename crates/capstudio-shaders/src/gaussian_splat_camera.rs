// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Real-time 3D/4D Gaussian Splatting (`gsplat` Apache-2.0) camera fly-through
//! trajectory evaluator, frustum culler, WebGPU bitonic sort planner, and
//! `100+ FPS` / `<= 128 MiB` VRAM budget verifier.

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};
use crate::gaussian_splat_3d::{
    GaussianSplat3D, GaussianSplatCamera, MAX_GAUSSIAN_SPLAT_DIM, MOBILE_3DGS_VRAM_CAP_BYTES,
    estimate_gaussian_splat_vram_bytes, validate_gaussian_splat_license,
};
use crate::gaussian_splat_sort::{
    MAX_SORT_SPLATS, run_bitonic_depth_sort_cpu_oracle,
};

/// Maximum keyframes permitted in a single 3DGS camera fly-through path.
pub const MAX_FLYTHROUGH_KEYFRAMES: usize = 64;
/// Maximum frames evaluated in a single fly-through pass (10s at 60fps).
pub const MAX_FLYTHROUGH_FRAMES: u32 = 600;
/// Target per-frame GPU budget for 100+ FPS playback (`10.0 ms`).
pub const TARGET_100FPS_FRAME_BUDGET_MS: f32 = 10.0;

/// Single 3D camera keyframe along a Catmull-Rom fly-through spline.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CameraKeyframe3D {
    /// Timestamp in seconds (strictly non-decreasing across keyframes).
    pub time_sec: f32,
    /// Camera world position `[x, y, z]`.
    pub position: [f32; 3],
    /// Camera look-at target `[x, y, z]`.
    pub look_at: [f32; 3],
    /// Vertical field of view in degrees (`15.0..=120.0`).
    pub fov_deg: f32,
}

impl CameraKeyframe3D {
    /// Validates finite coordinates and FOV bounds.
    pub fn validate(&self) -> ShaderResult<()> {
        if !self.time_sec.is_finite() || self.time_sec < 0.0 {
            return Err(ShaderError::InvalidUniform {
                field: "keyframe.time_sec",
                reason: "must be finite and >= 0.0".to_owned(),
            });
        }
        if self.position.iter().any(|v| !v.is_finite()) {
            return Err(ShaderError::InvalidUniform {
                field: "keyframe.position",
                reason: "must contain finite coordinates".to_owned(),
            });
        }
        if self.look_at.iter().any(|v| !v.is_finite()) {
            return Err(ShaderError::InvalidUniform {
                field: "keyframe.look_at",
                reason: "must contain finite coordinates".to_owned(),
            });
        }
        if !self.fov_deg.is_finite() || !(15.0..=120.0).contains(&self.fov_deg) {
            return Err(ShaderError::InvalidUniform {
                field: "keyframe.fov_deg",
                reason: "must be finite within 15.0..=120.0 degrees".to_owned(),
            });
        }
        Ok(())
    }
}

/// Configuration for evaluating a 3D/4D Gaussian Splatting camera fly-through.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FlythroughConfig {
    /// Output surface width in pixels (`1..=MAX_GAUSSIAN_SPLAT_DIM`).
    pub width: u32,
    /// Output surface height in pixels (`1..=MAX_GAUSSIAN_SPLAT_DIM`).
    pub height: u32,
    /// Playback frame rate (`1.0..=240.0`).
    pub fps: f32,
    /// Number of frames to evaluate (`1..=MAX_FLYTHROUGH_FRAMES`).
    pub frame_count: u32,
    /// Near clipping plane distance (`> 0.0`).
    pub near_plane: f32,
    /// Far clipping plane distance (`> near_plane`).
    pub far_plane: f32,
    /// Virtual studio key-light intensity (`0.0..=4.0`).
    pub key_light_intensity: f32,
    /// Virtual studio rim-light intensity (`0.0..=4.0`).
    pub rim_light_intensity: f32,
    /// Exact `0-LSB` unity bypass toggle.
    pub bypass: bool,
    /// Commercial-safe model identifier (e.g. `"gsplat-webgpu-v1"`).
    pub model_id: String,
    /// SPDX license string (`"Apache-2.0"` or `"MIT"`).
    pub license: String,
}

impl Default for FlythroughConfig {
    fn default() -> Self {
        Self {
            width: 1920,
            height: 1080,
            fps: 60.0,
            frame_count: 12,
            near_plane: 0.1,
            far_plane: 500.0,
            key_light_intensity: 0.85,
            rim_light_intensity: 0.25,
            bypass: false,
            model_id: "gsplat-webgpu-v1".to_owned(),
            license: "Apache-2.0".to_owned(),
        }
    }
}

impl FlythroughConfig {
    /// Validates fly-through bounds, lighting range, and commercial-safe license firewall.
    pub fn validate(&self) -> ShaderResult<String> {
        let spdx = validate_gaussian_splat_license(&self.model_id, &self.license)?;
        if self.width == 0
            || self.height == 0
            || self.width > MAX_GAUSSIAN_SPLAT_DIM
            || self.height > MAX_GAUSSIAN_SPLAT_DIM
        {
            return Err(ShaderError::InvalidUniform {
                field: "dimensions",
                reason: "width and height must be within 1..=MAX_GAUSSIAN_SPLAT_DIM".to_owned(),
            });
        }
        if !self.fps.is_finite() || !(1.0..=240.0).contains(&self.fps) {
            return Err(ShaderError::InvalidUniform {
                field: "fps",
                reason: "must be finite within 1.0..=240.0".to_owned(),
            });
        }
        if self.frame_count == 0 || self.frame_count > MAX_FLYTHROUGH_FRAMES {
            return Err(ShaderError::InvalidUniform {
                field: "frame_count",
                reason: "must be within 1..=600".to_owned(),
            });
        }
        if !self.near_plane.is_finite()
            || !self.far_plane.is_finite()
            || self.near_plane <= 0.0
            || self.far_plane <= self.near_plane
        {
            return Err(ShaderError::InvalidUniform {
                field: "clip_planes",
                reason: "near_plane must be > 0 and < far_plane".to_owned(),
            });
        }
        if !self.key_light_intensity.is_finite()
            || !(0.0..=4.0).contains(&self.key_light_intensity)
            || !self.rim_light_intensity.is_finite()
            || !(0.0..=4.0).contains(&self.rim_light_intensity)
        {
            return Err(ShaderError::InvalidUniform {
                field: "lighting",
                reason: "key and rim light intensities must be finite within 0.0..=4.0".to_owned(),
            });
        }
        Ok(spdx)
    }
}

/// Per-frame telemetry emitted by [`evaluate_gaussian_splat_flythrough`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FlythroughFrameMetrics {
    /// Zero-based frame index.
    pub frame_index: u32,
    /// Frame timestamp in seconds.
    pub time_sec: f32,
    /// Interpolated camera position `[x, y, z]`.
    pub camera_position: [f32; 3],
    /// Interpolated camera look-at target `[x, y, z]`.
    pub camera_look_at: [f32; 3],
    /// Interpolated vertical FOV in degrees.
    pub fov_deg: f32,
    /// Splats inside the `[near_plane, far_plane]` frustum slice.
    pub visible_splats: usize,
    /// Splats culled outside the camera frustum depth bounds.
    pub culled_splats: usize,
    /// Bitonic compute passes required to sort `visible_splats`.
    pub bitonic_passes: usize,
    /// Deterministic estimated GPU frame time in milliseconds.
    pub estimated_frame_ms: f32,
    /// Whether this frame meets the `100+ FPS` (`<= 10.0 ms`) budget.
    pub within_100fps_budget: bool,
}

/// Complete report for a 3D/4D Gaussian Splatting camera fly-through pass.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FlythroughReport {
    /// Verified commercial-safe model identifier.
    pub model_id: String,
    /// Canonical SPDX license string.
    pub spdx_license: String,
    /// Output width in pixels.
    pub width: u32,
    /// Output height in pixels.
    pub height: u32,
    /// Playback frame rate.
    pub fps: f32,
    /// Total frames evaluated.
    pub frame_count: u32,
    /// Total input splats.
    pub total_splats: usize,
    /// Estimated total GPU VRAM footprint in bytes.
    pub vram_bytes: u64,
    /// Whether `vram_bytes <= MOBILE_3DGS_VRAM_CAP_BYTES` (`128 MiB`).
    pub within_mobile_vram_cap: bool,
    /// Peak estimated frame time across the fly-through in milliseconds.
    pub estimated_peak_frame_ms: f32,
    /// Whether every frame met the `100+ FPS` (`<= 10.0 ms`) target.
    pub meets_100fps_target: bool,
    /// Whether exact `0-LSB` unity bypass was active.
    pub bypass_zero_lsb: bool,
    /// Per-frame evaluated trajectory and sort telemetry.
    pub frames: Vec<FlythroughFrameMetrics>,
}

fn catmull_rom_scalar(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
    let t2 = t * t;
    let t3 = t2 * t;
    0.5 * ((2.0 * p1)
        + (-p0 + p2) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
}

fn catmull_rom_vec3(p0: [f32; 3], p1: [f32; 3], p2: [f32; 3], p3: [f32; 3], t: f32) -> [f32; 3] {
    [
        catmull_rom_scalar(p0[0], p1[0], p2[0], p3[0], t),
        catmull_rom_scalar(p0[1], p1[1], p2[1], p3[1], t),
        catmull_rom_scalar(p0[2], p1[2], p2[2], p3[2], t),
    ]
}

/// Evaluates a smooth Catmull-Rom 3D camera pose at `time_sec` with endpoint clamping.
pub fn evaluate_catmull_rom_camera(
    keyframes: &[CameraKeyframe3D],
    time_sec: f32,
) -> ShaderResult<CameraKeyframe3D> {
    if keyframes.is_empty() || keyframes.len() > MAX_FLYTHROUGH_KEYFRAMES {
        return Err(ShaderError::InvalidUniform {
            field: "keyframes",
            reason: "keyframes count must be within 1..=64".to_owned(),
        });
    }
    if !time_sec.is_finite() || time_sec < 0.0 {
        return Err(ShaderError::InvalidUniform {
            field: "time_sec",
            reason: "must be finite and >= 0.0".to_owned(),
        });
    }
    for (idx, kf) in keyframes.iter().enumerate() {
        kf.validate()?;
        if idx > 0 && kf.time_sec < keyframes[idx - 1].time_sec {
            return Err(ShaderError::InvalidUniform {
                field: "keyframes",
                reason: "keyframe timestamps must be non-decreasing".to_owned(),
            });
        }
    }
    if keyframes.len() == 1 || time_sec <= keyframes[0].time_sec {
        return Ok(CameraKeyframe3D { time_sec, ..keyframes[0] });
    }
    let last_idx = keyframes.len() - 1;
    if time_sec >= keyframes[last_idx].time_sec {
        return Ok(CameraKeyframe3D { time_sec, ..keyframes[last_idx] });
    }

    let mut seg = 0usize;
    for idx in 0..last_idx {
        if time_sec >= keyframes[idx].time_sec && time_sec <= keyframes[idx + 1].time_sec {
            seg = idx;
            break;
        }
    }
    let k1 = keyframes[seg];
    let k2 = keyframes[seg + 1];
    let span = (k2.time_sec - k1.time_sec).max(1e-6);
    let t = ((time_sec - k1.time_sec) / span).clamp(0.0, 1.0);
    let k0 = keyframes[seg.saturating_sub(1)];
    let k3 = keyframes[(seg + 2).min(last_idx)];

    let fov_deg = catmull_rom_scalar(k0.fov_deg, k1.fov_deg, k2.fov_deg, k3.fov_deg, t)
        .clamp(15.0, 120.0);
    Ok(CameraKeyframe3D {
        time_sec,
        position: catmull_rom_vec3(k0.position, k1.position, k2.position, k3.position, t),
        look_at: catmull_rom_vec3(k0.look_at, k1.look_at, k2.look_at, k3.look_at, t),
        fov_deg,
    })
}

/// Evaluates a complete 3D/4D Gaussian Splatting camera fly-through with frustum culling,
/// WebGPU bitonic depth-sort planning, and `100+ FPS` / `<= 128 MiB` budget verification.
pub fn evaluate_gaussian_splat_flythrough(
    splats: &[GaussianSplat3D],
    keyframes: &[CameraKeyframe3D],
    config: &FlythroughConfig,
) -> ShaderResult<FlythroughReport> {
    let spdx = config.validate()?;
    if splats.len() > MAX_SORT_SPLATS {
        return Err(ShaderError::InvalidUniform {
            field: "splats",
            reason: "splat count exceeds WebGPU bitonic sort cap (65536)".to_owned(),
        });
    }
    const MAX_CPU_FLYTHROUGH_WORK: usize = 65_536;
    if !config.bypass
        && (config.frame_count as usize)
            .saturating_mul(splats.len())
            > MAX_CPU_FLYTHROUGH_WORK
    {
        return Err(ShaderError::InvalidUniform {
            field: "frame_count",
            reason: "frame_count * splat_count exceeds synchronous CPU oracle cap (65536)".to_owned(),
        });
    }
    let vram_bytes = estimate_gaussian_splat_vram_bytes(config.width, config.height, splats.len());
    if vram_bytes > MOBILE_3DGS_VRAM_CAP_BYTES {
        return Err(ShaderError::InvalidUniform {
            field: "vram_budget",
            reason: "3DGS fly-through exceeds 128 MiB mobile VRAM ceiling".to_owned(),
        });
    }

    let mut frames = Vec::with_capacity(config.frame_count as usize);
    let mut peak_ms = 0.0_f32;
    let mut all_within_budget = true;

    for frame_index in 0..config.frame_count {
        let time_sec = frame_index as f32 / config.fps;
        let pose = evaluate_catmull_rom_camera(keyframes, time_sec)?;
        let (visible_splats, culled_splats, bitonic_passes) = if config.bypass {
            (0, 0, 0)
        } else {
            let mut visible = Vec::new();
            for s in splats {
                let z_t = s.position[2] + s.velocity_4d[2] * time_sec;
                let depth = z_t - pose.position[2];
                if depth >= config.near_plane && depth <= config.far_plane {
                    visible.push(*s);
                }
            }
            let vis_len = visible.len();
            let culled = splats.len().saturating_sub(vis_len);
            let passes = if visible.is_empty() {
                0
            } else {
                let cam = GaussianSplatCamera {
                    position: pose.position,
                    focal_px: (config.width as f32) * 0.5 / (pose.fov_deg.to_radians() * 0.5).tan().max(1e-3),
                    near_plane: config.near_plane,
                    far_plane: config.far_plane,
                };
                let (_order, sort_report) =
                    run_bitonic_depth_sort_cpu_oracle(&visible, &cam, time_sec)?;
                sort_report.pass_count
            };
            (vis_len, culled, passes)
        };
        let estimated_frame_ms = if config.bypass {
            0.0
        } else {
            let mpix = (config.width as f32 * config.height as f32) / 1_000_000.0;
            let sort_ms = (visible_splats as f32 / 65_536.0) * 2.4;
            let raster_ms = mpix * 1.1 + (visible_splats as f32 / 65_536.0) * 2.8;
            let relight_ms = if config.key_light_intensity > 0.0 || config.rim_light_intensity > 0.0 {
                mpix * 0.45
            } else {
                0.0
            };
            sort_ms + raster_ms + relight_ms
        };
        let within_100fps_budget = estimated_frame_ms <= TARGET_100FPS_FRAME_BUDGET_MS;
        peak_ms = peak_ms.max(estimated_frame_ms);
        all_within_budget &= within_100fps_budget;
        frames.push(FlythroughFrameMetrics {
            frame_index,
            time_sec,
            camera_position: pose.position,
            camera_look_at: pose.look_at,
            fov_deg: pose.fov_deg,
            visible_splats,
            culled_splats,
            bitonic_passes,
            estimated_frame_ms,
            within_100fps_budget,
        });
    }

    Ok(FlythroughReport {
        model_id: config.model_id.clone(),
        spdx_license: spdx,
        width: config.width,
        height: config.height,
        fps: config.fps,
        frame_count: config.frame_count,
        total_splats: splats.len(),
        vram_bytes,
        within_mobile_vram_cap: vram_bytes <= MOBILE_3DGS_VRAM_CAP_BYTES,
        estimated_peak_frame_ms: peak_ms,
        meets_100fps_target: all_within_budget,
        bypass_zero_lsb: config.bypass,
        frames,
    })
}
