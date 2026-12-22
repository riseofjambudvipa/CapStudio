// SPDX-License-Identifier: Apache-2.0

//! CapStudio 1:1 GPU Preview = Export render graph contract, `wgpu` `MemoryHints::MemoryUsage`
//! VRAM resource budgeter, textured `RGBA8` video layer compositor, and TV-range BT.709 `YUV420p`
//! WGSL compute shader pipeline.

#![deny(clippy::all)]
#![deny(missing_docs)]

pub mod assist_overlays;
pub mod budget;
pub mod caption_vector_pass;
pub mod compositor;
pub mod error;
pub mod external_texture;
pub mod frame_cache;
pub mod frame_cache_types;
pub mod gpu_wgpu;
pub mod graph;
pub mod hdr_pipeline;
pub mod oracle;
pub mod parallax_25d;
pub mod scopes;
pub mod smart_cache_planner;

pub use assist_overlays::{AssistOverlayMode, AssistOverlayStats, FocusPeakingConfig, ZebraConfig, render_assist_overlay_rgba8};
pub use parallax_25d::{PARALLAX_25D_CAMERA_WGSL, ParallaxCamera25D, ParallaxCompositeReport, ParallaxLayerSpec, composite_parallax_25d_rgba8, validate_parallax_25d_wgsl};
pub use smart_cache_planner::{CacheSegmentSpec, SmartCachePlan, plan_smart_render_cache};

pub use budget::{GpuBudgetPolicy, RenderSurfaceTier, bytes_per_pixel};
pub use caption_vector_pass::{CaptionStripInput, CaptionVectorPass};
pub use compositor::{
    CompositedPassOutput, CompositorBackend, CompositorEngine, Yuv420Frame, rgba8_to_yuv420p,
    rgba8_to_yuv420p_bt709_tv, yuv420p_to_rgba8,
};
pub use error::{RenderError, RenderResult};
pub use frame_cache::{
    COMBINED_DUAL_TIER_TARGET_BYTES, CachedGpuFrame, EvictedGpuFrame, FRAME_CACHE_HARD_CAP_BYTES,
    FrameAdmissionRequest, FrameCacheKey, FrameCachePixelFormat, FrameCacheStats, FrameCacheTier,
    Nv12FrameCacheRing, PLAYBACK_4K_MAX_SLOTS, PROXY_540P_NV12_FRAME_BYTES, PlatformDecodeHandle,
    SCRUB_540P_MAX_SLOTS, ScrubDecision, ScrubMode, UHD_4K_NV12_FRAME_BYTES,
    evaluate_scrub_velocity, validate_nv12_dimensions,
};
pub use external_texture::{
    ExternalTextureTarget, HeadlessRgbaTextureTarget, MAX_EXTERNAL_TEXTURE_HEIGHT,
    MAX_EXTERNAL_TEXTURE_WIDTH, NativeTextureHandle, SWAP_RING_SLOTS, SurfacePixelFormat,
    TextureSlot, TextureSlotState, TripleBufferSwapRing,
};
pub use gpu_wgpu::{
    RGBA_TO_YUV420P_BT709_WGSL, RenderShaderMetadata, WgpuHeadlessCompositor,
    bt709_yuv420p_shader_metadata, validate_render_shaders,
};
pub use hdr_pipeline::{
    ColorWorkingSpace, HdrPipelineConfig, HdrPipelineProbeReport, HdrPipelineToneMapper,
    HdrRenderPipeline, P010_BYTES_PER_PIXEL, P010Frame, RGBA16F_BYTES_PER_PIXEL,
    RGBA16F_TO_P010_BT2020_WGSL, aces2_jmh_tonemap_rgb, agx_tonemap_rgb, hlg_oetf,
    pq_oetf, rgba16f_to_p010_bt2020_cpu, validate_hdr_p010_wgsl,
};
pub use graph::{
    BlendMode, CompositeGraphPlan, CompositorLayerSpec, LayerSource, PixelRect, RenderGraphPlan,
    RenderLayerSpec, RenderMode, SampleFilter,
};
pub use oracle::{
    ParityReport, Rgba8Frame, YuvParityReport, render_cpu_reference_frame,
    render_textured_cpu_reference_frame, sample_rgba_texture, verify_preview_export_parity,
    verify_yuv420p_parity,
};
pub use scopes::{
    GamutStats, MAX_HISTOGRAM_BINS, MAX_SCOPE_COLUMNS, MAX_SCOPE_DIMENSION, MAX_VECTORSCOPE_SIZE,
    MIN_HISTOGRAM_BINS, MIN_SCOPE_COLUMNS, MIN_VECTORSCOPE_SIZE, ParadeColumn, RgbParade,
    ScopeColorSpace, ScopeConfig, ScopeHistogram, Vectorscope, VideoScopesReport, WaveformColumn,
    compute_scopes_rgba8, compute_scopes_rgba32f,
};

#[cfg(test)]
mod tests {
    use capstudio_shaders::ShaderId;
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

    fn make_checker_texture_2x2() -> Vec<u8> {
        // 2x2 RGBA8: red (opaque), green (opaque), blue (opaque), white (50% alpha)
        vec![
            255, 0, 0, 255, 0, 255, 0, 255, // row 0
            0, 0, 255, 255, 255, 255, 255, 128, // row 1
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

        let center = preview_frame.get_pixel(6, 6).expect("center pixel");
        assert!(center[2] > center[1]);
    }

    #[test]
    fn gpu_budget_policy_enforces_memory_usage_hints_and_rejects_oversized_frames() {
        let mobile = GpuBudgetPolicy::for_tier(RenderSurfaceTier::MobileLowRam);
        assert_eq!(mobile.memory_hints, MemoryHints::MemoryUsage);
        assert!(mobile.validate_frame_allocation(1_920, 1_080, 4).is_ok());

        assert!(matches!(
            mobile.validate_frame_allocation(3_840, 2_160, 2),
            Err(RenderError::InvalidDimensions { .. })
        ));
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

        let bad_tex_layer = CompositorLayerSpec {
            layer_id: "short_tex".to_string(),
            z_index: 0,
            opacity: 1.0,
            blend_mode: BlendMode::Normal,
            source: LayerSource::RgbaTexture {
                width: 4,
                height: 4,
                pixels: vec![0_u8; 12],
                filter: SampleFilter::Bilinear,
            },
            bounds: PixelRect {
                x: 0,
                y: 0,
                width: 4,
                height: 4,
            },
            visible: true,
        };
        assert!(matches!(
            bad_tex_layer.validate(),
            Err(RenderError::InvalidLayer { .. })
        ));
    }

    #[test]
    fn rgba_texture_layers_composite_with_nearest_bilinear_and_src_over_parity() {
        let tex_pixels = make_checker_texture_2x2();
        let make_plan = |filter: SampleFilter, mode: RenderMode| CompositeGraphPlan {
            width: 16,
            height: 16,
            mode,
            background_rgba: [0.0, 0.0, 0.0, 1.0],
            layers: vec![
                CompositorLayerSpec {
                    layer_id: "base_bg".to_string(),
                    z_index: 1,
                    opacity: 1.0,
                    blend_mode: BlendMode::Normal,
                    source: LayerSource::SolidColor {
                        rgba: [0.2, 0.2, 0.2, 1.0],
                    },
                    bounds: PixelRect {
                        x: 0,
                        y: 0,
                        width: 16,
                        height: 16,
                    },
                    visible: true,
                },
                CompositorLayerSpec {
                    layer_id: "video_clip".to_string(),
                    z_index: 2,
                    opacity: 0.75,
                    blend_mode: BlendMode::Normal,
                    source: LayerSource::RgbaTexture {
                        width: 2,
                        height: 2,
                        pixels: tex_pixels.clone(),
                        filter,
                    },
                    bounds: PixelRect {
                        x: 4,
                        y: 4,
                        width: 8,
                        height: 8,
                    },
                    visible: true,
                },
            ],
        };

        let engine = CompositorEngine::new(RenderSurfaceTier::DesktopStandard, false);
        let nearest_plan = make_plan(SampleFilter::Nearest, RenderMode::Export);
        let bilinear_plan = make_plan(SampleFilter::Bilinear, RenderMode::Export);

        let nearest_out = engine
            .render_textured_pass(&nearest_plan)
            .expect("nearest pass");
        let bilinear_out = engine
            .render_textured_pass(&bilinear_plan)
            .expect("bilinear pass");
        let oracle_bilinear =
            render_textured_cpu_reference_frame(&bilinear_plan).expect("oracle bilinear");

        // Exact 0-delta parity with oracle (<= 1 required).
        let parity = verify_preview_export_parity(&nearest_out.rgba_frame, &render_textured_cpu_reference_frame(&nearest_plan).expect("oracle nearest"), 1)
            .expect("nearest parity <= 1");
        assert_eq!(parity.max_channel_delta, 0);
        let bi_parity = verify_preview_export_parity(&bilinear_out.rgba_frame, &oracle_bilinear, 1)
            .expect("bilinear parity <= 1");
        assert_eq!(bi_parity.max_channel_delta, 0);

        // Top-left quadrant of nearest should be strongly red over 0.2 gray background:
        // R = 1.0 * 0.75 + 0.2 * 0.25 = 0.80 -> 204; G/B = 0.0 * 0.75 + 0.2 * 0.25 = 0.05 -> 13.
        let tl_nearest = nearest_out.rgba_frame.get_pixel(5, 5).expect("tl pixel");
        assert_eq!(tl_nearest[0], 204);
        assert_eq!(tl_nearest[1], 13);
        assert_eq!(tl_nearest[2], 13);

        // Center boundary pixel (7, 7) under bilinear blends neighbors unlike crisp nearest.
        let mid_nearest = nearest_out.rgba_frame.get_pixel(7, 7).expect("mid nearest");
        let mid_bilinear = bilinear_out
            .rgba_frame
            .get_pixel(7, 7)
            .expect("mid bilinear");
        assert_ne!(mid_nearest, mid_bilinear);
        assert!(mid_bilinear[1] > mid_nearest[1]);

        // Outside bounds remains solid background (0.2 -> 51).
        let bg_px = nearest_out.rgba_frame.get_pixel(1, 1).expect("bg pixel");
        assert_eq!(bg_px, [51, 51, 51, 255]);
    }

    #[test]
    fn bt709_yuv420p_enforces_tv_range_bounds_and_cpu_oracle_parity() {
        // Multi-layer textured frame spanning pure black, pure white, and saturated primaries.
        let mut pixels = vec![0_u8; 16 * 16 * 4];
        for y in 0..16_usize {
            for x in 0..16_usize {
                let idx = (y * 16 + x) * 4;
                let (r, g, b) = match (x / 8, y / 8) {
                    (0, 0) => (0, 0, 0),       // pure black -> Y=16, U=128, V=128
                    (1, 0) => (255, 255, 255), // pure white -> Y=235, U=128, V=128
                    (0, 1) => (255, 0, 0),     // saturated red
                    _ => (0, 0, 255),          // saturated blue
                };
                pixels[idx] = r;
                pixels[idx + 1] = g;
                pixels[idx + 2] = b;
                pixels[idx + 3] = 255;
            }
        }
        let plan = CompositeGraphPlan {
            width: 16,
            height: 16,
            mode: RenderMode::Export,
            background_rgba: [0.0, 0.0, 0.0, 1.0],
            layers: vec![CompositorLayerSpec {
                layer_id: "quadrant_test".to_string(),
                z_index: 1,
                opacity: 1.0,
                blend_mode: BlendMode::Normal,
                source: LayerSource::RgbaTexture {
                    width: 16,
                    height: 16,
                    pixels,
                    filter: SampleFilter::Nearest,
                },
                bounds: PixelRect {
                    x: 0,
                    y: 0,
                    width: 16,
                    height: 16,
                },
                visible: true,
            }],
        };

        let engine = CompositorEngine::new(RenderSurfaceTier::DesktopStandard, true);
        let yuv_engine = engine
            .render_pass_yuv420p(&plan)
            .expect("engine yuv420p pass");
        let oracle_rgba = render_textured_cpu_reference_frame(&plan).expect("oracle rgba");
        let yuv_oracle = rgba8_to_yuv420p_bt709_tv(&oracle_rgba).expect("oracle yuv420p");

        // Strict TV-range BT.709 bounds: Y in [16, 235], U/V in [16, 240].
        assert!(yuv_engine.y_plane.iter().all(|&y| (16..=235).contains(&y)));
        assert!(yuv_engine.u_plane.iter().all(|&u| (16..=240).contains(&u)));
        assert!(yuv_engine.v_plane.iter().all(|&v| (16..=240).contains(&v)));

        // Exact endpoints: black -> Y=16, white -> Y=235.
        assert_eq!(yuv_engine.y_plane[0], 16);
        assert_eq!(yuv_engine.y_plane[15], 235);

        // Parity <= 1 per plane against CPU oracle.
        let yuv_parity =
            verify_yuv420p_parity(&yuv_oracle, &yuv_engine, 1).expect("yuv parity <= 1");
        assert!(yuv_parity.max_plane_delta <= 1);
    }

    #[test]
    fn wgsl_shader_validation_and_headless_wgpu_fallback_succeed() {
        let meta = bt709_yuv420p_shader_metadata();
        assert_eq!(meta.name, "rgba_to_yuv420p_bt709");
        assert_eq!(meta.entry_point, "main");
        assert_eq!(meta.workgroup_size, [8, 8, 1]);
        assert!(meta.wgsl_source.contains("rgb_to_bt709_y_tv"));

        // Validates our BT.709 WGSL shader + all capstudio-shaders built-ins with naga.
        let registry = validate_render_shaders().expect("validate WGSL shaders via naga");
        assert!(registry.get(ShaderId::ChromaKeyDespill).is_some());
        assert!(registry.get(ShaderId::OklabColorMatch).is_some());
        assert!(registry.get(ShaderId::VirtualRelighting25d).is_some());

        // Requesting hardware GPU in a CPU-only sandbox must fall back gracefully without panicking.
        let headless = WgpuHeadlessCompositor::new(RenderSurfaceTier::DesktopStandard, true);
        assert_eq!(headless.policy().memory_hints, MemoryHints::MemoryUsage);
        #[cfg(not(feature = "gpu-wgpu"))]
        {
            assert_eq!(headless.backend(), CompositorBackend::HeadlessSoftware);
            assert!(!headless.is_hardware_gpu_active());
            assert!(headless.adapter_name().is_none());
        }
    }

    #[test]
    fn compositor_engine_renders_sequence_with_parity_and_bt709_yuv420p_roundtrip() {
        let engine = CompositorEngine::new(RenderSurfaceTier::DesktopStandard, false);
        assert_eq!(engine.backend(), CompositorBackend::HeadlessSoftware);
        assert_eq!(engine.policy().memory_hints, MemoryHints::MemoryUsage);

        let plans = vec![
            RenderGraphPlan {
                width: 16,
                height: 16,
                mode: RenderMode::Export,
                background_rgba: [0.1, 0.2, 0.4, 1.0],
                layers: sample_layers(),
            },
            RenderGraphPlan {
                width: 16,
                height: 16,
                mode: RenderMode::Export,
                background_rgba: [0.6, 0.3, 0.2, 1.0],
                layers: Vec::new(),
            },
        ];

        let outputs = engine
            .render_sequence(&plans, true)
            .expect("render verified sequence");
        assert_eq!(outputs.len(), 2);
        assert!(outputs[0].estimated_vram_bytes > 0);

        let yuv = rgba8_to_yuv420p(&outputs[1].rgba_frame).expect("convert to yuv420p");
        assert_eq!(yuv.y_plane.len(), 16 * 16);
        assert_eq!(yuv.u_plane.len(), 8 * 8);
        assert_eq!(yuv.v_plane.len(), 8 * 8);
        assert_eq!(yuv.to_contiguous_bytes().len(), 16 * 16 * 3 / 2);

        let roundtrip = yuv420p_to_rgba8(&yuv).expect("convert back to rgba8");
        let orig_px = outputs[1].rgba_frame.get_pixel(4, 4).expect("orig px");
        let rt_px = roundtrip.get_pixel(4, 4).expect("rt px");
        for ch in 0..3 {
            let diff = orig_px[ch].abs_diff(rt_px[ch]);
            assert!(
                diff <= 4,
                "channel {ch} drifted too far: orig={} rt={}",
                orig_px[ch],
                rt_px[ch]
            );
        }
        assert_eq!(rt_px[3], 255);
    }

    #[test]
    fn compositor_rejects_oversized_mobile_pass_and_odd_yuv420p_dimensions() {
        let mobile_engine = CompositorEngine::new(RenderSurfaceTier::MobileLowRam, true);
        let oversized_4k = RenderGraphPlan {
            width: 3_840,
            height: 2_160,
            mode: RenderMode::Export,
            background_rgba: [0.0, 0.0, 0.0, 1.0],
            layers: Vec::new(),
        };
        assert!(matches!(
            mobile_engine.render_pass(&oversized_4k),
            Err(RenderError::InvalidDimensions { .. })
        ));

        let odd_plan = RenderGraphPlan {
            width: 15,
            height: 16,
            mode: RenderMode::Preview,
            background_rgba: [0.0, 0.0, 0.0, 1.0],
            layers: Vec::new(),
        };
        let odd_frame = render_cpu_reference_frame(&odd_plan).expect("render odd frame");
        assert!(matches!(
            rgba8_to_yuv420p(&odd_frame),
            Err(RenderError::InvalidDimensions { .. })
        ));
    }
}
