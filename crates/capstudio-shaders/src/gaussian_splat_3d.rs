// SPDX-License-Identifier: Apache-2.0

//! Real-Time 3D/4D Gaussian Splatting & Virtual Studio Relighting (`gsplat` Apache-2.0)
//! with WebGPU WGSL validation, back-to-front depth sorting, `0-LSB` bypass, `< 128 MiB`
//! mobile VRAM budget, and a strict Zero-GPL / commercial-safe license firewall.

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};
use crate::registry::validate_wgsl_source;

/// WebGPU compute shader source for 3D/4D Gaussian Splatting and studio relighting.
pub const GAUSSIAN_SPLAT_3D_WGSL: &str = include_str!("wgsl/gaussian_splat_3d.wgsl");

/// Maximum supported width or height in pixels for 3DGS CPU/GPU passes.
pub const MAX_GAUSSIAN_SPLAT_DIM: u32 = 4096;

/// Maximum supported splat primitives per frame within the mobile VRAM cap.
pub const MAX_GAUSSIAN_SPLATS: usize = 65_536;

/// Hard mobile VRAM ceiling (`128 MiB`) enforced across splat buffers and frame surfaces.
pub const MOBILE_3DGS_VRAM_CAP_BYTES: u64 = 128 * 1024 * 1024;

/// Commercial-safe 3D/4D Gaussian Splatting backend kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GaussianSplatModelKind {
    /// `gsplat` (Apache-2.0) rasterization backend.
    GsplatApache2,
    /// `brush` (Apache-2.0) WebGPU splat engine.
    BrushApache2,
    /// `nerfstudio` (Apache-2.0) splat exporter/loader.
    NerfstudioApache2,
    /// Deterministic pure-Rust CPU reference oracle.
    PureRustCpuOracle,
}

/// Single 3D/4D anisotropic Gaussian splat primitive.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GaussianSplat3D {
    /// World-space center `(x, y, z)` at `t = 0`.
    pub position: [f32; 3],
    /// Optional 4D temporal velocity `(vx, vy, vz)` in world units per second.
    pub velocity_4d: [f32; 3],
    /// Positive anisotropic radii `(sx, sy, sz)` in world units.
    pub scale: [f32; 3],
    /// Unit quaternion rotation `(x, y, z, w)`.
    pub rotation_quat: [f32; 4],
    /// Base opacity in `[0.0, 1.0]`.
    pub opacity: f32,
    /// Linear sRGB base albedo `(r, g, b)` in `[0.0, 1.0]`.
    pub color_rgb: [f32; 3],
}

/// Pinhole camera model for 3D/4D Gaussian splat projection.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GaussianSplatCamera {
    /// World-space camera origin `(x, y, z)`.
    pub position: [f32; 3],
    /// Focal length in pixels (`> 0.0`).
    pub focal_px: f32,
    /// Near clipping plane (`> 0.0`).
    pub near_plane: f32,
    /// Far clipping plane (`> near_plane`).
    pub far_plane: f32,
}

impl Default for GaussianSplatCamera {
    fn default() -> Self {
        Self {
            position: [0.0, 0.0, 0.0],
            focal_px: 512.0,
            near_plane: 0.1,
            far_plane: 500.0,
        }
    }
}

/// Configuration for a 3D/4D Gaussian Splatting render and relighting pass.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GaussianSplatConfig {
    /// Output width in pixels (`1..=4096`).
    pub width: u32,
    /// Output height in pixels (`1..=4096`).
    pub height: u32,
    /// 4D evaluation timestamp in seconds.
    pub time_sec: f32,
    /// Global splat opacity multiplier (`[0.0, 1.0]`; `0.0` triggers `0-LSB` bypass).
    pub opacity_scale: f32,
    /// Directional studio key-light vector `(x, y, z)`.
    pub key_light_dir: [f32; 3],
    /// Key-light diffuse intensity (`[0.0, 2.0]`).
    pub key_light_intensity: f32,
    /// Rim-light intensity (`[0.0, 2.0]`).
    pub rim_light_intensity: f32,
    /// Commercial-safe backend kind.
    pub model_kind: GaussianSplatModelKind,
    /// Declared model identifier verified by the license firewall.
    pub model_id: String,
    /// Declared SPDX license verified by the Zero-GPL firewall.
    pub license: String,
}

impl Default for GaussianSplatConfig {
    fn default() -> Self {
        Self {
            width: 64,
            height: 64,
            time_sec: 0.0,
            opacity_scale: 1.0,
            key_light_dir: [0.4, 0.6, 0.7],
            key_light_intensity: 0.85,
            rim_light_intensity: 0.25,
            model_kind: GaussianSplatModelKind::GsplatApache2,
            model_id: "gsplat-webgpu-v1".to_owned(),
            license: "Apache-2.0".to_owned(),
        }
    }
}

/// Telemetry and output buffer returned by [`render_gaussian_splats_rgba8`].
#[derive(Debug, Clone, PartialEq)]
pub struct GaussianSplatRenderReport {
    /// Rendered RGBA8 frame buffer (`width * height * 4` bytes).
    pub rgba: Vec<u8>,
    /// Number of input splats evaluated.
    pub total_splats: usize,
    /// Number of splats visible inside the camera frustum.
    pub visible_splats: usize,
    /// Estimated GPU buffer + surface VRAM footprint in bytes.
    pub estimated_vram_bytes: u64,
    /// `true` when exact `0-LSB` bypass was taken.
    pub bypassed_zero_lsb: bool,
    /// Normalized license string approved by the Zero-GPL firewall.
    pub verified_license: String,
}

/// Parses and validates [`GAUSSIAN_SPLAT_3D_WGSL`] with `naga` against WebGPU baseline rules.
pub fn validate_gaussian_splat_wgsl() -> ShaderResult<()> {
    validate_wgsl_source("gaussian_splat_3d", GAUSSIAN_SPLAT_3D_WGSL)
}

/// Enforces CapStudio's separator-resistant Zero-GPL & commercial-safe firewall for 3DGS models.
pub fn validate_gaussian_splat_license(model_id: &str, license: &str) -> ShaderResult<String> {
    if !model_id.is_ascii() || !license.is_ascii() {
        return Err(ShaderError::InvalidUniform { field: "model_id", reason: "model_id and license must be ASCII".to_owned() });
    }
    let norm_id = normalize_token(model_id);
    let norm_lic = normalize_token(license);
    if norm_id.is_empty() || norm_lic.is_empty() {
        return Err(ShaderError::InvalidUniform {
            field: "license",
            reason: "model_id and license must be non-empty".to_owned(),
        });
    }

    const BLOCKED_MODELS: &[&str] = &["inria", "3dgsinria", "gaussiansplattinginria"];
    if BLOCKED_MODELS.iter().any(|b| norm_id.contains(b)) {
        return Err(ShaderError::InvalidUniform {
            field: "model_id",
            reason: format!(
                "model `{model_id}` is blocked by CapStudio commercial-safe 3DGS firewall"
            ),
        });
    }

    const BLOCKED_LICENSES: &[&str] = &[
        "gpl",
        "agpl",
        "lgpl",
        "ccbync",
        "noncommercial",
        "researchonly",
        "inria",
    ];
    let has_nc_seg = model_id.to_ascii_lowercase().split(|c: char| !c.is_ascii_alphanumeric()).any(|t| t == "nc");
    if has_nc_seg || BLOCKED_LICENSES.iter().any(|b| norm_lic.contains(b) || norm_id.contains(b)) {
        return Err(ShaderError::InvalidUniform {
            field: "license",
            reason: format!("license `{license}` is blocked by CapStudio Zero-GPL policy"),
        });
    }
    const ALLOWED_MODEL_PREFIXES: &[&str] = &["gsplat", "brush", "nerfstudio", "capstudio"];
    if !ALLOWED_MODEL_PREFIXES.iter().any(|p| norm_id.starts_with(p)) {
        return Err(ShaderError::InvalidUniform {
            field: "model_id",
            reason: format!("model `{model_id}` is not in the commercial-safe 3DGS allowlist"),
        });
    }

    const ALLOWED_LICENSES: &[&str] = &["apache20", "mit", "bsd3clause", "bsd2clause", "cc010"];
    if !ALLOWED_LICENSES.iter().any(|a| norm_lic == *a) {
        return Err(ShaderError::InvalidUniform {
            field: "license",
            reason: format!("license `{license}` is not in the permissive 3DGS allowlist"),
        });
    }

    Ok(license.trim().to_owned())
}

/// Estimates the VRAM footprint (bytes) for `splat_count` splats and a `width x height` RGBA8 target.
#[must_use]
pub fn estimate_gaussian_splat_vram_bytes(width: u32, height: u32, splat_count: usize) -> u64 {
    let surface_bytes = u64::from(width)
        .saturating_mul(u64::from(height))
        .saturating_mul(8); // bg + out RGBA8 textures
    let splat_bytes = (splat_count as u64).saturating_mul(64); // 4 x vec4<f32> per SplatGpu
    surface_bytes.saturating_add(splat_bytes)
}

/// Returns splat indices sorted deterministically back-to-front by camera-space depth at `time_sec`.
#[must_use]
pub fn sort_splats_by_camera_depth(
    splats: &[GaussianSplat3D],
    camera: &GaussianSplatCamera,
    time_sec: f32,
) -> Vec<usize> {
    let mut indexed: Vec<(usize, f32)> = splats
        .iter()
        .enumerate()
        .map(|(idx, s)| {
            let wz = s.position[2] + s.velocity_4d[2] * time_sec;
            (idx, wz - camera.position[2])
        })
        .collect();
    indexed.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    indexed.into_iter().map(|(idx, _)| idx).collect()
}

/// Renders 3D/4D Gaussian splats over `background_rgba` with virtual-studio relighting and `0-LSB` bypass.
pub fn render_gaussian_splats_rgba8(
    background_rgba: &[u8],
    splats: &[GaussianSplat3D],
    camera: &GaussianSplatCamera,
    config: &GaussianSplatConfig,
) -> ShaderResult<GaussianSplatRenderReport> {
    let verified_license = validate_gaussian_splat_license(&config.model_id, &config.license)?;
    validate_config_and_camera(config, camera)?;

    if splats.len() > MAX_GAUSSIAN_SPLATS {
        return Err(ShaderError::InvalidUniform {
            field: "splats",
            reason: format!("splat count {} exceeds {MAX_GAUSSIAN_SPLATS}", splats.len()),
        });
    }

    let pixel_count = usize::try_from(config.width)
        .ok()
        .and_then(|w| usize::try_from(config.height).ok().and_then(|h| w.checked_mul(h)))
        .and_then(|px| px.checked_mul(4))
        .ok_or_else(|| ShaderError::InvalidUniform {
            field: "dimensions",
            reason: "RGBA8 buffer size overflow".to_owned(),
        })?;
    if background_rgba.len() != pixel_count {
        return Err(ShaderError::InvalidUniform {
            field: "background_rgba",
            reason: format!(
                "expected {pixel_count} RGBA8 bytes, got {}",
                background_rgba.len()
            ),
        });
    }

    let estimated_vram_bytes =
        estimate_gaussian_splat_vram_bytes(config.width, config.height, splats.len());
    let estimated_cpu_peak_bytes = u64::from(config.width)
        .saturating_mul(u64::from(config.height))
        .saturating_mul(20)
        .saturating_add((splats.len() as u64).saturating_mul(64));
    if estimated_vram_bytes > MOBILE_3DGS_VRAM_CAP_BYTES
        || estimated_cpu_peak_bytes > MOBILE_3DGS_VRAM_CAP_BYTES
    {
        return Err(ShaderError::InvalidUniform {
            field: "vram_budget",
            reason: format!(
                "estimated memory (VRAM {estimated_vram_bytes} / CPU {estimated_cpu_peak_bytes}) exceeds {MOBILE_3DGS_VRAM_CAP_BYTES} cap"
            ),
        });
    }

    for splat in splats {
        validate_splat(splat)?;
    }

    // Exact 0-LSB bypass when no splats or opacity_scale == 0.0.
    if splats.is_empty() || config.opacity_scale == 0.0 {
        return Ok(GaussianSplatRenderReport {
            rgba: background_rgba.to_vec(),
            total_splats: splats.len(),
            visible_splats: 0,
            estimated_vram_bytes,
            bypassed_zero_lsb: true,
            verified_license,
        });
    }

    let key_dir = normalize3(config.key_light_dir)?;
    let sorted = sort_splats_by_camera_depth(splats, camera, config.time_sec);
    let mut accum: Vec<[f32; 4]> = background_rgba
        .as_chunks::<4>().0.iter()
        .map(|px| {
            [
                f32::from(px[0]) / 255.0,
                f32::from(px[1]) / 255.0,
                f32::from(px[2]) / 255.0,
                f32::from(px[3]) / 255.0,
            ]
        })
        .collect();

    let w_usize = config.width as usize;
    let h_usize = config.height as usize;
    let cx = config.width as f32 * 0.5;
    let cy = config.height as f32 * 0.5;
    let mut visible_splats = 0usize;

    for idx in sorted {
        let s = &splats[idx];
        let wx = s.position[0] + s.velocity_4d[0] * config.time_sec;
        let wy = s.position[1] + s.velocity_4d[1] * config.time_sec;
        let wz = s.position[2] + s.velocity_4d[2] * config.time_sec;
        let rz = wz - camera.position[2];
        if !wx.is_finite()
            || !wy.is_finite()
            || !wz.is_finite()
            || !rz.is_finite()
            || rz <= camera.near_plane
            || rz >= camera.far_plane
        {
            continue;
        }

        let inv_z = camera.focal_px / rz;
        let sx = cx + (wx - camera.position[0]) * inv_z;
        let sy = cy - (wy - camera.position[1]) * inv_z;
        let rx = (s.scale[0] * inv_z).max(1.0);
        let ry = (s.scale[1] * inv_z).max(1.0);
        if !inv_z.is_finite()
            || !sx.is_finite()
            || !sy.is_finite()
            || !rx.is_finite()
            || !ry.is_finite()
        {
            continue;
        }
        visible_splats += 1;

        let min_x = ((sx - 3.0 * rx).floor() as isize).max(0) as usize;
        let max_x = ((sx + 3.0 * rx).ceil() as isize).min(w_usize as isize - 1);
        let min_y = ((sy - 3.0 * ry).floor() as isize).max(0) as usize;
        let max_y = ((sy + 3.0 * ry).ceil() as isize).min(h_usize as isize - 1);
        if max_x < min_x as isize || max_y < min_y as isize {
            continue;
        }

        for py in min_y..=(max_y as usize) {
            let dy = (py as f32 + 0.5 - sy) / ry;
            let dy2 = dy * dy;
            for px in min_x..=(max_x as usize) {
                let dx = (px as f32 + 0.5 - sx) / rx;
                let d2 = dx * dx + dy2;
                if d2 > 9.0 {
                    continue;
                }
                let gauss = (-0.5 * d2).exp();
                let alpha = (s.opacity * config.opacity_scale * gauss).clamp(0.0, 1.0);
                if alpha <= 0.0 {
                    continue;
                }
                let nz = (1.0 - (d2 * 0.11).min(1.0)).max(0.05).sqrt();
                let inv_n = 1.0 / (dx * dx + dy * dy + nz * nz).sqrt();
                let n = [dx * inv_n, -dy * inv_n, nz * inv_n];
                let ndotl = (n[0] * key_dir[0] + n[1] * key_dir[1] + n[2] * key_dir[2]).max(0.0);
                let rim = (1.0 - n[2]).max(0.0).powi(2) * config.rim_light_intensity;
                let gain = 0.35 + config.key_light_intensity * ndotl + rim;

                let cell = &mut accum[py * w_usize + px];
                for c in 0..3 {
                    let lit = (s.color_rgb[c] * gain).clamp(0.0, 1.0);
                    cell[c] = lit * alpha + cell[c] * (1.0 - alpha);
                }
            }
        }
    }

    let mut rgba = Vec::with_capacity(pixel_count);
    for px in accum {
        for ch in px {
            rgba.push((ch.clamp(0.0, 1.0) * 255.0).round() as u8);
        }
    }

    Ok(GaussianSplatRenderReport {
        rgba,
        total_splats: splats.len(),
        visible_splats,
        estimated_vram_bytes,
        bypassed_zero_lsb: false,
        verified_license,
    })
}

fn validate_config_and_camera(
    config: &GaussianSplatConfig,
    camera: &GaussianSplatCamera,
) -> ShaderResult<()> {
    if config.width == 0
        || config.height == 0
        || config.width > MAX_GAUSSIAN_SPLAT_DIM
        || config.height > MAX_GAUSSIAN_SPLAT_DIM
    {
        return Err(ShaderError::InvalidUniform {
            field: "dimensions",
            reason: format!("width/height must be in 1..={MAX_GAUSSIAN_SPLAT_DIM}"),
        });
    }
    if !config.time_sec.is_finite()
        || !config.opacity_scale.is_finite()
        || !(0.0..=1.0).contains(&config.opacity_scale)
        || !config.key_light_intensity.is_finite()
        || !(0.0..=2.0).contains(&config.key_light_intensity)
        || !config.rim_light_intensity.is_finite()
        || !(0.0..=2.0).contains(&config.rim_light_intensity)
    {
        return Err(ShaderError::InvalidUniform {
            field: "config",
            reason: "config floats must be finite and within valid ranges".to_owned(),
        });
    }
    if !camera.position.iter().all(|v| v.is_finite())
        || !camera.focal_px.is_finite()
        || camera.focal_px <= 0.0
        || !camera.near_plane.is_finite()
        || camera.near_plane <= 0.0
        || !camera.far_plane.is_finite()
        || camera.far_plane <= camera.near_plane
    {
        return Err(ShaderError::InvalidUniform {
            field: "camera",
            reason: "camera parameters must be finite with 0 < near < far and focal_px > 0"
                .to_owned(),
        });
    }
    Ok(())
}

fn validate_splat(s: &GaussianSplat3D) -> ShaderResult<()> {
    let finite = s.position.iter().all(|v| v.is_finite())
        && s.velocity_4d.iter().all(|v| v.is_finite())
        && s.scale.iter().all(|v| v.is_finite() && *v > 0.0)
        && s.rotation_quat.iter().all(|v| v.is_finite())
        && s.opacity.is_finite()
        && (0.0..=1.0).contains(&s.opacity)
        && s.color_rgb.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v));
    if !finite {
        return Err(ShaderError::InvalidUniform {
            field: "splat",
            reason: "splat fields must be finite with positive scale and [0,1] opacity/color"
                .to_owned(),
        });
    }
    Ok(())
}

fn normalize3(v: [f32; 3]) -> ShaderResult<[f32; 3]> {
    if !v.iter().all(|x| x.is_finite()) {
        return Err(ShaderError::InvalidUniform {
            field: "key_light_dir",
            reason: "key_light_dir must be finite".to_owned(),
        });
    }
    let max_abs = v[0].abs().max(v[1].abs()).max(v[2].abs());
    if max_abs <= 1e-6 {
        return Err(ShaderError::InvalidUniform {
            field: "key_light_dir",
            reason: "key_light_dir must be non-zero".to_owned(),
        });
    }
    let sx = v[0] / max_abs;
    let sy = v[1] / max_abs;
    let sz = v[2] / max_abs;
    let len = (sx * sx + sy * sy + sz * sz).sqrt();
    Ok([sx / len, sy / len, sz / len])
}

fn normalize_token(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}
