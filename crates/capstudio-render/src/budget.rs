// SPDX-License-Identifier: Apache-2.0

//! `wgpu` GPU VRAM budget planner anchored on `MemoryHints::MemoryUsage`.

use serde::{Deserialize, Serialize};
use wgpu_types::{MemoryHints, TextureFormat};

use crate::error::{RenderError, RenderResult};

/// Hardware class used to derive conservative GPU memory & texture limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RenderSurfaceTier {
    /// Entry-level Android/iOS devices with tight unified memory budgets.
    MobileLowRam,
    /// Browser WebGPU / WASM runtime with bounded heap & GPU memory.
    WebWasm,
    /// Standard laptop / desktop GPU (1080p–4K editing).
    DesktopStandard,
    /// High-VRAM workstation GPU (4K–8K multi-layer mastering).
    Workstation4k,
}

/// GPU resource budget policy passed into `wgpu` device creation & frame allocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GpuBudgetPolicy {
    /// Device tier that generated this policy.
    pub tier: RenderSurfaceTier,
    /// `wgpu` memory hint — CapStudio defaults to [`MemoryHints::MemoryUsage`] to prevent OOM.
    pub memory_hints: MemoryHints,
    /// Maximum VRAM footprint permitted for intermediate render targets in bytes.
    pub max_vram_bytes: u64,
    /// Maximum 2D texture edge length supported on this tier.
    pub max_texture_dimension_2d: u32,
    /// Primary offscreen render target pixel format.
    pub render_target_format: TextureFormat,
}

impl GpuBudgetPolicy {
    /// Constructs the recommended [`GpuBudgetPolicy`] for `tier` with [`MemoryHints::MemoryUsage`].
    #[must_use]
    pub fn for_tier(tier: RenderSurfaceTier) -> Self {
        match tier {
            RenderSurfaceTier::MobileLowRam => Self {
                tier,
                memory_hints: MemoryHints::MemoryUsage,
                max_vram_bytes: 128 * 1024 * 1024,
                max_texture_dimension_2d: 2_048,
                render_target_format: TextureFormat::Rgba8Unorm,
            },
            RenderSurfaceTier::WebWasm => Self {
                tier,
                memory_hints: MemoryHints::MemoryUsage,
                max_vram_bytes: 256 * 1024 * 1024,
                max_texture_dimension_2d: 4_096,
                render_target_format: TextureFormat::Rgba8Unorm,
            },
            RenderSurfaceTier::DesktopStandard => Self {
                tier,
                memory_hints: MemoryHints::MemoryUsage,
                max_vram_bytes: 1_024 * 1024 * 1024,
                max_texture_dimension_2d: 8_192,
                render_target_format: TextureFormat::Rgba16Float,
            },
            RenderSurfaceTier::Workstation4k => Self {
                tier,
                memory_hints: MemoryHints::MemoryUsage,
                max_vram_bytes: 3_072 * 1024 * 1024,
                max_texture_dimension_2d: 16_384,
                render_target_format: TextureFormat::Rgba16Float,
            },
        }
    }

    /// Validates that allocating `render_target_count` surfaces of `width x height` fits in budget.
    pub fn validate_frame_allocation(
        &self,
        width: u32,
        height: u32,
        render_target_count: u32,
    ) -> RenderResult<u64> {
        if width == 0 || height == 0 {
            return Err(RenderError::InvalidDimensions {
                width,
                height,
                reason: "width and height must be greater than zero".to_string(),
            });
        }
        if render_target_count == 0 {
            return Err(RenderError::InvalidArgument(
                "render_target_count must be greater than zero".to_string(),
            ));
        }
        if width > self.max_texture_dimension_2d || height > self.max_texture_dimension_2d {
            return Err(RenderError::InvalidDimensions {
                width,
                height,
                reason: format!(
                    "exceeds tier max_texture_dimension_2d ({})",
                    self.max_texture_dimension_2d
                ),
            });
        }

        let bpp = bytes_per_pixel(self.render_target_format);
        let single_surface = u64::from(width)
            .saturating_mul(u64::from(height))
            .saturating_mul(bpp);
        let required_bytes = single_surface.saturating_mul(u64::from(render_target_count));

        if required_bytes > self.max_vram_bytes {
            return Err(RenderError::BudgetExceeded {
                required_bytes,
                limit_bytes: self.max_vram_bytes,
            });
        }
        Ok(required_bytes)
    }
}

/// Returns uncompressed bytes-per-pixel for standard CapStudio render target formats.
#[must_use]
pub const fn bytes_per_pixel(format: TextureFormat) -> u64 {
    match format {
        TextureFormat::Rgba16Float => 8,
        TextureFormat::Rgba32Float => 16,
        _ => 4,
    }
}
