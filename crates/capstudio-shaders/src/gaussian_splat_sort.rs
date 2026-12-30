// SPDX-License-Identifier: Apache-2.0

//! WebGPU compute bitonic depth-sorting planner, WGSL validator, and deterministic
//! CPU reference oracle for 3D/4D Gaussian Splatting (`gsplat` Apache-2.0).

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::error::{ShaderError, ShaderResult};
use crate::gaussian_splat_3d::{
    GaussianSplat3D, GaussianSplatCamera, MAX_GAUSSIAN_SPLATS, MOBILE_3DGS_VRAM_CAP_BYTES,
};
use crate::registry::validate_wgsl_source;

/// WebGPU compute shader source for parallel bitonic depth sorting of 3D/4D splats.
pub const GAUSSIAN_SPLAT_SORT_WGSL: &str = include_str!("wgsl/gaussian_splat_sort.wgsl");

/// Workgroup size declared in [`GAUSSIAN_SPLAT_SORT_WGSL`].
pub const GAUSSIAN_SORT_WORKGROUP_SIZE: u32 = 64;

/// Maximum splats accepted by the WebGPU bitonic depth sorter (`65,536`).
pub const MAX_SORT_SPLATS: usize = MAX_GAUSSIAN_SPLATS;

/// Byte size of one GPU `SplatSortKey` (`depth_key: u32`, `splat_index: u32`).
pub const SORT_KEY_STRIDE_BYTES: u64 = 8;

/// Sentinel depth key used for power-of-two padding slots (sorts strictly after valid splats).
pub const PADDING_DEPTH_KEY: u32 = u32::MAX;

/// Sentinel splat index used for power-of-two padding slots.
pub const PADDING_SPLAT_INDEX: u32 = u32::MAX;

static SORT_WGSL_VALIDATED: OnceLock<Result<(), String>> = OnceLock::new();

/// GPU-aligned depth-sort key matching `struct SplatSortKey` in WGSL.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SplatSortKey {
    /// Order-preserving unsigned key where smaller values represent greater camera depth (back-to-front).
    pub depth_key: u32,
    /// Original index into the splat buffer (`PADDING_SPLAT_INDEX` for padding lanes).
    pub splat_index: u32,
}

/// Single WebGPU compute dispatch pass within a bitonic sort network.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BitonicSortPass {
    /// Bitonic merge stage size (`2, 4, 8, ..., padded_count`).
    pub stage_k: u32,
    /// Compare-and-swap stride (`stage_k / 2` down to `1`).
    pub step_j: u32,
    /// Number of 64-lane compute workgroups dispatched for this pass.
    pub workgroups_x: u32,
}

/// Complete WebGPU compute bitonic sort schedule and VRAM budget report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GaussianSplatSortPlan {
    /// Original input splat count.
    pub splat_count: usize,
    /// Next power-of-two padded buffer length (`0` when `splat_count == 0`).
    pub padded_count: usize,
    /// Estimated GPU storage + uniform buffer footprint in bytes.
    pub vram_bytes: u64,
    /// Ordered sequence of bitonic compute passes.
    pub passes: Vec<BitonicSortPass>,
}

/// Telemetry returned by the deterministic CPU bitonic depth-sort oracle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GaussianSplatSortReport {
    /// Number of input splats.
    pub input_splats: usize,
    /// Number of visible splats ahead of `camera.near_plane` and within `camera.far_plane`.
    pub visible_splats: usize,
    /// Power-of-two padded lane count executed by the bitonic network.
    pub padded_count: usize,
    /// Total bitonic compute passes executed.
    pub pass_count: usize,
    /// Total compare-and-swap operations performed by the CPU oracle.
    pub comparisons: u64,
    /// Estimated GPU sort buffer bytes (verified `<= 128 MiB`).
    pub vram_bytes: u64,
}

/// Validates [`GAUSSIAN_SPLAT_SORT_WGSL`] with Naga (cached via `OnceLock`).
pub fn validate_gaussian_splat_sort_wgsl() -> ShaderResult<()> {
    let cached = SORT_WGSL_VALIDATED.get_or_init(|| {
        validate_wgsl_source("gaussian_splat_sort.wgsl", GAUSSIAN_SPLAT_SORT_WGSL)
            .map_err(|e| e.to_string())
    });
    match cached {
        Ok(()) => Ok(()),
        Err(msg) => Err(ShaderError::WgslValidation {
            shader: "gaussian_splat_sort.wgsl".to_string(),
            message: msg.clone(),
        }),
    }
}

/// Encodes a finite `f32` camera depth into a `u32` sort key where **larger depth**
/// produces a **smaller `u32`**, enabling ascending unsigned bitonic sort to output
/// back-to-front (far-to-near) compositing order.
pub fn encode_descending_depth_key(depth: f32) -> ShaderResult<u32> {
    if !depth.is_finite() {
        return Err(ShaderError::InvalidUniform { field: "depth", reason: "splat depth must be finite".to_string() });
    }
    let normalized = if depth == 0.0 { 0.0_f32 } else { depth };
    let bits = normalized.to_bits();
    let ordered_asc = if (bits & 0x8000_0000) != 0 {
        !bits
    } else {
        bits ^ 0x8000_0000
    };
    let descending = !ordered_asc;
    Ok(if descending == PADDING_DEPTH_KEY {
        PADDING_DEPTH_KEY - 1
    } else {
        descending
    })
}

/// Plans all WebGPU compute bitonic sort passes for `splat_count` primitives
/// and enforces [`MAX_SORT_SPLATS`] and [`MOBILE_3DGS_VRAM_CAP_BYTES`].
pub fn plan_bitonic_sort_passes(splat_count: usize) -> ShaderResult<GaussianSplatSortPlan> {
    if splat_count > MAX_SORT_SPLATS {
        return Err(ShaderError::InvalidUniform { field: "splat_count", reason: format!("splat_count {splat_count} exceeds maximum {MAX_SORT_SPLATS}") });
    }
    if splat_count == 0 {
        return Ok(GaussianSplatSortPlan {
            splat_count: 0,
            padded_count: 0,
            vram_bytes: 0,
            passes: Vec::new(),
        });
    }

    let padded = splat_count.next_power_of_two().max(2);
    let padded_u32 = u32::try_from(padded)
        .map_err(|_| ShaderError::InvalidUniform { field: "padded_count", reason: "padded_count exceeds u32".to_string() })?;
    let vram_bytes = (padded as u64)
        .checked_mul(SORT_KEY_STRIDE_BYTES)
        .and_then(|b| b.checked_add(64))
        .ok_or_else(|| ShaderError::InvalidUniform { field: "vram_bytes", reason: "sort VRAM overflow".to_string() })?;
    if vram_bytes > MOBILE_3DGS_VRAM_CAP_BYTES {
        return Err(ShaderError::InvalidUniform { field: "vram_bytes", reason: format!("sort VRAM {vram_bytes} exceeds 128 MiB mobile cap") });
    }

    let workgroups_x = padded_u32.div_ceil(GAUSSIAN_SORT_WORKGROUP_SIZE);
    let mut passes = Vec::new();
    let mut k: u32 = 2;
    while k <= padded_u32 {
        let mut j = k >> 1;
        while j > 0 {
            passes.push(BitonicSortPass {
                stage_k: k,
                step_j: j,
                workgroups_x,
            });
            j >>= 1;
        }
        k = match k.checked_shl(1) {
            Some(next) => next,
            None => break,
        };
    }

    Ok(GaussianSplatSortPlan {
        splat_count,
        padded_count: padded,
        vram_bytes,
        passes,
    })
}

/// Runs the exact WebGPU bitonic compare-and-swap schedule on the CPU as a deterministic
/// reference oracle, returning back-to-front sorted indices of visible splats at `time_sec`.
pub fn run_bitonic_depth_sort_cpu_oracle(
    splats: &[GaussianSplat3D],
    camera: &GaussianSplatCamera,
    time_sec: f32,
) -> ShaderResult<(Vec<usize>, GaussianSplatSortReport)> {
    validate_gaussian_splat_sort_wgsl()?;
    if !time_sec.is_finite()
        || !camera.near_plane.is_finite()
        || !camera.far_plane.is_finite()
        || camera.near_plane <= 0.0
        || camera.far_plane <= camera.near_plane
        || !camera.position.iter().all(|v| v.is_finite())
    {
        return Err(ShaderError::InvalidUniform { field: "camera", reason: "camera planes, position, and time_sec must be finite with 0 < near < far".to_string() });
    }
    if splats.len() > MAX_SORT_SPLATS {
        return Err(ShaderError::InvalidUniform { field: "splats", reason: format!("splats length {} exceeds maximum {MAX_SORT_SPLATS}", splats.len()) });
    }

    let mut visible_keys = Vec::with_capacity(splats.len());
    for (idx, splat) in splats.iter().enumerate() {
        let wz = splat.position[2] + splat.velocity_4d[2] * time_sec;
        if !wz.is_finite() {
            return Err(ShaderError::InvalidUniform { field: "splat.position", reason: format!("splat {idx} has non-finite depth") });
        }
        let rel_z = wz - camera.position[2];
        if rel_z > camera.near_plane && rel_z <= camera.far_plane {
            let idx_u32 = u32::try_from(idx).map_err(|_| {
                ShaderError::InvalidUniform { field: "splat_index", reason: "splat index exceeds u32".to_string() }
            })?;
            visible_keys.push(SplatSortKey {
                depth_key: encode_descending_depth_key(rel_z)?,
                splat_index: idx_u32,
            });
        }
    }

    let visible_count = visible_keys.len();
    let plan = plan_bitonic_sort_passes(visible_count)?;
    if visible_count == 0 {
        return Ok((
            Vec::new(),
            GaussianSplatSortReport {
                input_splats: splats.len(),
                visible_splats: 0,
                padded_count: 0,
                pass_count: 0,
                comparisons: 0,
                vram_bytes: 0,
            },
        ));
    }

    let mut keys = visible_keys;
    keys.resize(
        plan.padded_count,
        SplatSortKey {
            depth_key: PADDING_DEPTH_KEY,
            splat_index: PADDING_SPLAT_INDEX,
        },
    );

    let mut comparisons: u64 = 0;
    for pass in &plan.passes {
        let k = pass.stage_k as usize;
        let j = pass.step_j as usize;
        for i in 0..plan.padded_count {
            let partner = i ^ j;
            if partner <= i || partner >= plan.padded_count {
                continue;
            }
            comparisons = comparisons.saturating_add(1);
            let a = keys[i];
            let b = keys[partner];
            let ascending = (i & k) == 0;
            let a_gt = (a.depth_key > b.depth_key)
                || (a.depth_key == b.depth_key && a.splat_index > b.splat_index);
            let b_gt = (b.depth_key > a.depth_key)
                || (b.depth_key == a.depth_key && b.splat_index > a.splat_index);
            if (ascending && a_gt) || (!ascending && b_gt) {
                keys.swap(i, partner);
            }
        }
    }

    let sorted_indices: Vec<usize> = keys
        .into_iter()
        .take(visible_count)
        .filter(|entry| entry.splat_index != PADDING_SPLAT_INDEX)
        .map(|entry| entry.splat_index as usize)
        .collect();

    Ok((
        sorted_indices,
        GaussianSplatSortReport {
            input_splats: splats.len(),
            visible_splats: visible_count,
            padded_count: plan.padded_count,
            pass_count: plan.passes.len(),
            comparisons,
            vram_bytes: plan.vram_bytes,
        },
    ))
}
