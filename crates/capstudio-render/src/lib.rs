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
pub mod external_texture_types;
pub mod frame_cache;
pub mod frame_cache_types;
pub mod gpu_wgpu;
pub mod graph;
pub mod hdr_pipeline;
pub mod hdr_transfer;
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
mod tests;
