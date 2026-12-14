// SPDX-License-Identifier: Apache-2.0

//! CapStudio 1:1 GPU Preview = Export render graph contract, `wgpu` `MemoryHints::MemoryUsage`
//! VRAM resource budgeter, and deterministic CPU reference compositor oracle.

#![deny(clippy::all)]
#![deny(missing_docs)]

pub mod budget;
pub mod error;
pub mod graph;
pub mod oracle;

pub use budget::{GpuBudgetPolicy, RenderSurfaceTier, bytes_per_pixel};
pub use error::{RenderError, RenderResult};
pub use graph::{BlendMode, PixelRect, RenderGraphPlan, RenderLayerSpec, RenderMode};
pub use oracle::{ParityReport, Rgba8Frame, render_cpu_reference_frame, verify_preview_export_parity};

#[cfg(test)]
mod tests {
    use wgpu_types::MemoryHints;

    use super::*;

    fn sample_layers() -> Vec<RenderLayerSpec> {
        vec![
            RenderLayerSpec {
                layer_id: "fg_badge".to_string(),
                z_index: 2,
                opacity: 0.5,
                blend_mode: BlendMode::Additive,
                fill_rgba: [0.2, 0.4, 0.8, 1.0],
                bounds: PixelRect {
                    x: 4,
                    y: 4,
                    width: 8,
                    height: 8,
                },
                visible: true,
            },
            RenderLayerSpec {
                layer_id: "bg_card".to_string(),
                z_index: 1,
                opacity: 1.0,
                blend_mode: BlendMode::Normal,
                fill_rgba: [0.5, 0.25, 0.1, 1.0],
                bounds: PixelRect {
                    x: 0,
                    y: 0,
                    width: 16,
                    height: 16,
                },
                visible: true,
            },
        ]
    }

    #[test]
    fn preview_and_export_render_graphs_achieve_bit_exact_zero_delta_parity() {
        let preview_plan = RenderGraphPlan {
            width: 16,
            height: 16,
            mode: RenderMode::Preview,
            background_rgba: [0.0, 0.0, 0.0, 1.0],
            layers: sample_layers(),
        };
        let export_plan = RenderGraphPlan {
            mode: RenderMode::Export,
            ..preview_plan.clone()
        };

        let preview_frame = render_cpu_reference_frame(&preview_plan).expect("render preview");
        let export_frame = render_cpu_reference_frame(&export_plan).expect("render export");

        let report =
            verify_preview_export_parity(&preview_frame, &export_frame, 0).expect("zero delta");
        assert_eq!(report.pixel_count, 256);
        assert_eq!(report.max_channel_delta, 0);
        assert_eq!(report.rmse, 0.0);

        // Verify additive layer composited on top of bg_card at (6, 6).
        let center = preview_frame.get_pixel(6, 6).expect("center pixel");
        assert!(center[2] > center[1]);
    }

    #[test]
    fn gpu_budget_policy_enforces_memory_usage_hints_and_rejects_oversized_frames() {
        let mobile = GpuBudgetPolicy::for_tier(RenderSurfaceTier::MobileLowRam);
        assert_eq!(mobile.memory_hints, MemoryHints::MemoryUsage);
        assert!(mobile.validate_frame_allocation(1_920, 1_080, 4).is_ok());

        // 4K exceeds MobileLowRam max texture dimension (2048).
        assert!(matches!(
            mobile.validate_frame_allocation(3_840, 2_160, 2),
            Err(RenderError::InvalidDimensions { .. })
        ));

        // Excessive render targets exceed MobileLowRam VRAM ceiling (128 MiB).
        assert!(matches!(
            mobile.validate_frame_allocation(1_920, 1_080, 32),
            Err(RenderError::BudgetExceeded { .. })
        ));

        let workstation = GpuBudgetPolicy::for_tier(RenderSurfaceTier::Workstation4k);
        assert_eq!(workstation.memory_hints, MemoryHints::MemoryUsage);
        assert!(workstation.validate_frame_allocation(3_840, 2_160, 6).is_ok());
    }

    #[test]
    fn parity_mismatch_and_invalid_layers_are_rejected() {
        let plan = RenderGraphPlan {
            width: 8,
            height: 8,
            mode: RenderMode::Preview,
            background_rgba: [0.1, 0.2, 0.3, 1.0],
            layers: Vec::new(),
        };
        let frame_a = render_cpu_reference_frame(&plan).expect("render a");
        let mut frame_b = frame_a.clone();
        frame_b.pixels[0] = frame_b.pixels[0].saturating_add(12);

        assert!(matches!(
            verify_preview_export_parity(&frame_a, &frame_b, 2),
            Err(RenderError::ParityMismatch {
                actual_delta: 12,
                max_delta: 2,
            })
        ));

        let bad_layer = RenderLayerSpec {
            layer_id: "invalid_opacity".to_string(),
            z_index: 0,
            opacity: 1.5,
            blend_mode: BlendMode::Normal,
            fill_rgba: [1.0, 1.0, 1.0, 1.0],
            bounds: PixelRect {
                x: 0,
                y: 0,
                width: 4,
                height: 4,
            },
            visible: true,
        };
        assert!(matches!(
            bad_layer.validate(),
            Err(RenderError::InvalidLayer { .. })
        ));
    }
}
