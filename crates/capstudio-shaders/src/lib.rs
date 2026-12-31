// SPDX-License-Identifier: Apache-2.0

//! CapStudio WGSL shader registry, single-pass chroma key + despill + light-wrap,
//! Oklab MKL color match, 2.5D virtual relighting, linear-light GPU transitions,
//! zero-dependency Adobe `.cube` 1.0 3D LUT color grading passes, HDR-to-SDR
//! tone-mapping (PQ ST 2084 / HLG BT.2100 -> AgX / Extended Reinhard / Hable),
//! and periodic `C^2` cubic spline Hue/Sat/Lum secondary grading curves.

#![deny(clippy::all)]
#![deny(missing_docs)]

pub mod aces2_dv_trim;
pub mod asc_cdl_rgc;
pub mod bloom_motion_blur;
pub mod bloom_motion_blur_math;
pub mod camera_idt_lut;
pub mod chroma_key;
pub mod color_match;
pub mod color_wheels_grade;
pub mod color_wheels_math;
pub mod cube_lut;
pub mod deflicker_pip;
pub mod depth_compositor;
pub mod error;
pub mod film_emulation;
pub mod film_halation_optics;
pub mod gaussian_splat_3d;
pub mod gaussian_splat_camera;
pub mod gaussian_splat_sort;
pub mod hdr_bt2446_sdr;
pub mod hdr_tonemap;
pub mod hsl_power_window;
mod hsl_power_window_math;
pub mod hue_curves_grade;
mod hue_curves_spline;
pub mod lens_distortion;
mod lens_distortion_math;
pub mod lut_cube_cie;
mod lut_cube_cie_colorimetry;
pub mod optical_flow;
mod optical_flow_solver;
pub mod registry;
pub mod temporal_denoise;
pub mod tetrahedral_lut;
mod tetrahedral_lut_parse;
pub mod transitions;
pub mod uniforms;
pub mod viral_fx_pack;
pub mod viral_fx_types;

pub use gaussian_splat_3d::{
    GAUSSIAN_SPLAT_3D_WGSL, GaussianSplat3D, GaussianSplatCamera, GaussianSplatConfig,
    GaussianSplatModelKind, GaussianSplatRenderReport, MAX_GAUSSIAN_SPLAT_DIM,
    MAX_GAUSSIAN_SPLATS, MOBILE_3DGS_VRAM_CAP_BYTES, estimate_gaussian_splat_vram_bytes,
    render_gaussian_splats_rgba8, sort_splats_by_camera_depth, validate_gaussian_splat_license,
    validate_gaussian_splat_wgsl,
};
pub use gaussian_splat_sort::{
    BitonicSortPass, GAUSSIAN_SORT_WORKGROUP_SIZE, GAUSSIAN_SPLAT_SORT_WGSL,
    GaussianSplatSortPlan, GaussianSplatSortReport, MAX_SORT_SPLATS, PADDING_DEPTH_KEY,
    PADDING_SPLAT_INDEX, SORT_KEY_STRIDE_BYTES, SplatSortKey, encode_descending_depth_key,
    plan_bitonic_sort_passes, run_bitonic_depth_sort_cpu_oracle,
    validate_gaussian_splat_sort_wgsl,
};
pub use gaussian_splat_camera::{
    CameraKeyframe3D, FlythroughConfig, FlythroughFrameMetrics, FlythroughReport,
    MAX_FLYTHROUGH_FRAMES, MAX_FLYTHROUGH_KEYFRAMES, TARGET_100FPS_FRAME_BUDGET_MS,
    evaluate_catmull_rom_camera, evaluate_gaussian_splat_flythrough,
};
pub use temporal_denoise::{
    MAX_TEMPORAL_DENOISE_DIM, MOBILE_TEMPORAL_VRAM_CAP_BYTES, TEMPORAL_DENOISE_WGSL,
    TemporalDenoiseConfig, TemporalDenoiseReport, apply_temporal_denoise_rgba8,
    temporal_denoise_vram_bytes, validate_temporal_denoise_wgsl,
};
pub use tetrahedral_lut::{
    MAX_CLF_PROCESS_NODES, MAX_CLF_XML_DEPTH, MAX_CUBE_LINE_BYTES,
    MAX_LUT_FILE_BYTES, MAX_SHAPER_1D_SIZE, TETRAHEDRAL_LUT_WGSL, TetrahedralLut3D,
    TetrahedralLutConfig, apply_tetrahedral_lut_rgba8, oklab_highlight_rolloff,
    validate_tetrahedral_lut_wgsl,
};
pub use aces2_dv_trim::{
    ACES2_OUTPUT_WGSL, ALLOWED_DOVI_L0_TIDS, Aces2OutputConfig, DolbyVisionTrimMetadata,
    DolbyVisionValidationReport, apply_aces2_output_rgba8, validate_aces2_output_wgsl,
    validate_dolby_vision_trim,
};
pub use asc_cdl_rgc::{
    ASC_CDL_RGC_WGSL, AcesRgcParams, AscCdlParams, AscCdlRgcConfig, AscCdlRgcReport,
    MAX_ASC_CDL_RGC_DIM, RgcDirection, apply_aces_rgc_rgb_f32, apply_asc_cdl_rgb_f32,
    apply_asc_cdl_rgc_rgba8, validate_asc_cdl_rgc_wgsl,
};
pub use bloom_motion_blur::{
    BLOOM_MOTION_BLUR_WGSL, BloomMotionBlurConfig, BloomMotionBlurReport,
    BloomMotionBlurUniforms, MAX_ANAMORPHIC_RATIO, MAX_BLOOM_BLUR_DIM, MAX_BLOOM_INTENSITY,
    MAX_BLOOM_RADIUS_PX, MAX_KNEE, MAX_SHUTTER_LENGTH_PX, MAX_SHUTTER_SAMPLES, MAX_THRESHOLD,
    MAX_TINT_COMPONENT, MIN_ANAMORPHIC_RATIO, MIN_BLOOM_INTENSITY, MIN_KNEE, MIN_SHUTTER_SAMPLES,
    MIN_THRESHOLD, apply_bloom_motion_blur_rgba8, validate_bloom_motion_blur_wgsl,
};
pub use chroma_key::{
    CHROMA_KEY_WGSL, ChromaKeyUniforms, MAX_DESPILL_STRENGTH, MAX_EDGE_GAMMA,
    MAX_LIGHT_WRAP_STRENGTH, MAX_SIMILARITY, MAX_SMOOTHNESS, MIN_DESPILL_STRENGTH, MIN_EDGE_GAMMA,
    MIN_LIGHT_WRAP_STRENGTH, MIN_SIMILARITY, MIN_SMOOTHNESS, apply_chroma_key_rgba8,
    validate_chroma_key_wgsl,
};
pub use color_match::{
    COLOR_MATCH_OKLAB_WGSL, ContinuityColorMatchConfig, ContinuityColorMatchReport,
    ContinuityColorMatchUniforms, MAX_LUMA_WEIGHT, MAX_MATCH_STRENGTH, MAX_SCALE_CLAMP,
    MAX_SKIN_HUE_TOLERANCE, MAX_SKIN_PROTECTION, MIN_LUMA_WEIGHT, MIN_MATCH_STRENGTH,
    MIN_SCALE_CLAMP, MIN_SKIN_HUE_TOLERANCE, MIN_SKIN_PROTECTION, OKLAB_SKIN_I_LINE_RAD,
    OklabMomentStats, apply_continuity_color_match_rgba8, compute_continuity_uniforms,
    compute_oklab_stats_rgba8, evaluate_skin_i_line_mask, validate_color_match_oklab_wgsl,
};
pub use color_wheels_grade::{
    COLOR_WHEELS_GRADE_WGSL, ColorWheelTriplet, ColorWheelsConfig, ColorWheelsReport,
    ColorWheelsUniforms, ContrastMode, MAX_COLOR_WHEELS_DIM, MAX_KELVIN, MAX_PIVOT, MAX_TINT_DUV,
    MIN_KELVIN, MIN_LOG_RANGE_GAP, MIN_PIVOT, MIN_TINT_DUV, WhiteBalanceConfig,
    apply_color_wheels_rgba8, validate_color_wheels_wgsl,
};
pub use color_wheels_math::{
    AdaptationMethod, D65_KELVIN, D65_XY, acescct_to_linear_f32, apply_color_wheels_pixel_f32,
    apply_tint_duv_f64, cct_to_xy_f64, chromatic_adaptation_xyz_f64,
    compute_white_balance_matrix_f64, cone_matrix_f64, linear_to_acescct_f32, linear_to_srgb_f32,
    log_zone_weights, srgb_to_linear_f32,
};
pub use cube_lut::{
    CUBE_LUT_3D_WGSL, CubeLut3D, CubeLutUniforms, MAX_LUT_3D_SIZE, MIN_LUT_3D_SIZE,
    MOBILE_33_VRAM_BUDGET_BYTES, RGBA16F_BYTES_PER_TEXEL, validate_cube_lut_wgsl,
    vram_bytes_rgba16f,
};
pub use deflicker_pip::{
    DEFLICKER_PIP_WGSL, DeflickerPipConfig, DeflickerPipReport, MAX_DEFLICKER_PIP_DIM,
    PipShadowUniforms, apply_deflicker_pip_rgba8, approx_erf, compute_deflicker_gains,
    sd_rounded_box, validate_deflicker_pip_wgsl,
};
pub use depth_compositor::{
    DEPTH_BEHIND_SUBJECT_WGSL, DepthCompositeUniforms, composite_depth_behind_subject_rgba8,
    validate_depth_compositor_wgsl,
};
pub use error::{ShaderError, ShaderResult};
pub use film_emulation::{
    FILM_EMULATION_WGSL, FilmEmulationUniforms, MAX_CHROMATIC_ABERRATION_PX, MAX_GRAIN_AMOUNT,
    MAX_GRAIN_SIZE, MAX_HALATION_INTENSITY, MAX_HALATION_RADIUS_PX, MAX_HALATION_THRESHOLD,
    MAX_VIGNETTE_FEATHER, MAX_VIGNETTE_ROUNDNESS, MAX_VIGNETTE_STRENGTH,
    MIN_CHROMATIC_ABERRATION_PX, MIN_GRAIN_AMOUNT, MIN_GRAIN_SIZE, MIN_HALATION_INTENSITY,
    MIN_HALATION_RADIUS_PX, MIN_HALATION_THRESHOLD, MIN_VIGNETTE_FEATHER, MIN_VIGNETTE_ROUNDNESS,
    MIN_VIGNETTE_STRENGTH, apply_film_emulation_rgba8, validate_film_emulation_wgsl,
};
pub use film_halation_optics::{
    FILM_HALATION_OPTICS_WGSL, FilmHalationOpticsConfig, apply_film_halation_optics_rgba8,
    check_brown_conrady_monotonic, validate_film_halation_optics_wgsl,
};
pub use hdr_tonemap::{
    HDR_TONEMAP_WGSL, HdrToneMapUniforms, HdrTransferFunction, MAX_EXPOSURE_EV, MAX_PEAK_NITS,
    MAX_SATURATION, MAX_TARGET_SDR_NITS, MIN_EXPOSURE_EV, MIN_PEAK_NITS, MIN_SATURATION,
    MIN_TARGET_SDR_NITS, ToneMapOperator, bt2020_to_bt709, hlg_eotf, pq_eotf,
    tonemap_hdr_to_sdr_rgba8, validate_hdr_tonemap_wgsl,
};
pub use hsl_power_window::{
    HSL_POWER_WINDOW_WGSL, HslPowerWindowGrade, HslQualifierUniforms, HslWindowReport,
    MAX_HSL_WINDOW_DIM, PowerWindowShape, PowerWindowUniforms, apply_hsl_power_window_rgba8,
    validate_hsl_power_window_wgsl,
};
pub use hue_curves_grade::{
    ACHROMATIC_SAT_EPS, CurveKnot, HUE_CURVES_GRADE_WGSL, HUE_CURVES_LUT_SIZE,
    HUE_CURVES_LUT_VEC4_COUNT, HueCurvesGradeConfig, HueCurvesGradeReport, HueCurvesLutTable,
    HueCurvesWgslUniforms, MAX_CURVE_KNOTS, MAX_HUE_CURVES_HEIGHT, MAX_HUE_CURVES_WIDTH,
    MAX_HUE_SHIFT_TURNS, MAX_LUM_OFFSET, MAX_SAT_MULTIPLIER, MIN_CURVE_KNOTS, MIN_HUE_SHIFT_TURNS,
    MIN_LUM_OFFSET, MIN_SAT_MULTIPLIER, PeriodicWrapContinuity, apply_hue_curves_grade_lut_rgba8,
    apply_hue_curves_grade_rgba8, hsl_to_rgb, measure_periodic_wrap_continuity, rgb_to_hsl,
    validate_hue_curves_grade_wgsl,
};
pub use lens_distortion::{
    LENS_DISTORTION_WGSL, LensBorderMode, LensDistortionMode, LensDistortionParams,
    LensDistortionReport, LensDistortionWgslUniforms, MAX_FOCAL_SCALE, MAX_LENS_DISTORTION_DIM,
    MAX_LENS_ZOOM, MAX_PRINCIPAL_POINT, MAX_RADIAL_COEFF, MAX_TANGENTIAL_COEFF,
    MAX_UNDISTORT_ITERATIONS, MIN_FOCAL_SCALE, MIN_LENS_ZOOM, MIN_PRINCIPAL_POINT,
    UNDISTORT_CONVERGENCE_TOL, apply_lens_distortion_rgba8,
    apply_lens_distortion_wgsl_parity_rgba8, brown_conrady_distort_norm,
    brown_conrady_undistort_norm, solve_auto_crop_zoom, validate_lens_distortion_wgsl,
};
pub use lut_cube_cie::{
    CIE_HIST_DIM, CieHistogramReport, CubeLutDocument, CubeLutKind, GamutSpace,
    LUT_TETRAHEDRAL_CIE_WGSL, LutCubeCieReport, LutCubeCieRequest, MAX_LUT_1D_SIZE,
    MAX_LUT_3D_SIZE_EXT, MIN_LUT_1D_SIZE, MIN_LUT_3D_SIZE_EXT, compute_cie_histogram,
    is_xyz_out_of_gamut, linear_rec709_to_xyz, lut_cube_cie_report_to_json, run_lut_cube_cie,
    srgb_to_linear_ch, validate_lut_tetrahedral_cie_wgsl, xyz_to_cie_uv_prime, xyz_to_cie_xy,
    xyz_to_linear_gamut,
};
pub use optical_flow::{
    MAX_FLOW_MAGNITUDE_PX, MAX_OPTICAL_FLOW_ALPHA, MAX_OPTICAL_FLOW_DIM,
    MAX_OPTICAL_FLOW_FFI_DIM, MAX_OPTICAL_FLOW_ITERATIONS, MAX_PYRAMID_LEVELS,
    MIN_OPTICAL_FLOW_ALPHA, MIN_OPTICAL_FLOW_ITERATIONS, MIN_PYRAMID_LEVELS, OPTICAL_FLOW_WGSL,
    OpticalFlowConfig, OpticalFlowMode, OpticalFlowOutput, OpticalFlowReport,
    estimate_optical_flow_rgba8, interpolate_optical_flow_rgba8, validate_optical_flow_wgsl,
    warp_bidirectional_rgba8,
};
pub use registry::{ShaderDescriptor, ShaderId, ShaderRegistry, validate_wgsl_source};
pub use transitions::{
    TransitionKind, TransitionUniforms, eval_transition_rgba8, validate_all_transition_wgsl,
};
pub use viral_fx_pack::{
    MAX_KALEIDOSCOPE_SECTORS, MAX_PIXELATE_BLOCK_PX, MAX_POSTERIZE_LEVELS,
    MAX_RGB_SPLIT_PX, MAX_VIRAL_FX_DIM, VIRAL_FX_PACK_WGSL, ViralFxPackConfig,
    ViralFxPackReport, ViralFxPreset, apply_viral_fx_pack_rgba8, validate_viral_fx_pack_wgsl,
};
pub use uniforms::{
    OklabColorMatchUniforms, VirtualRelightingUniforms, compute_oklab_mkl_uniforms,
    linear_srgb_to_oklab, oklab_to_linear_srgb,
};

/// Milestone 31.1 — Background Color Decontamination, Light-Wrap & Depth Bokeh WGSL.
pub mod background_depth_fx;
pub use background_depth_fx::{
    BACKGROUND_DEPTH_FX_WGSL, BgDepthFxReport, BgDepthFxUniforms, MAX_BG_DEPTH_FX_DIM,
    apply_background_depth_fx_rgba8, validate_background_depth_fx_wgsl,
};

/// Milestone 30.1 — 8 Pro Linear-Light GPU Transitions.
pub mod pro_transitions;
pub use pro_transitions::{ProTransitionKind, ProTransitionUniforms, eval_pro_transition_rgba8, validate_pro_transitions_wgsl};

/// Milestone 38.2 — Audio-Reactive Shader Graph WGSL (`0-LSB` bypass parity).
pub mod reactive_graph;
pub use hdr_bt2446_sdr::{
    BT2408_HDR_REF_WHITE_NITS, BT2408_SDR_PEAK_NITS, HDR_BT2446_SDR_WGSL, HdrBt2446Report,
    HdrBt2446Uniforms, apply_hdr_bt2446_sdr_rgba8, bt2446_compress_luma, map_hdr_bt2446_rgb,
    pq_eotf_nits, validate_hdr_bt2446_wgsl,
};
pub use reactive_graph::{
    REACTIVE_GRAPH_WGSL, ReactiveGraphReport, ReactiveGraphUniforms,
    apply_reactive_graph_rgba8, validate_reactive_graph_wgsl,
};

/// Milestone 32.1 — Dual-Kawase Blur, Angled Split-Screen A/B Wipe & Exposure Assist WGSL.
pub mod split_wipe_kawase;
pub use split_wipe_kawase::{
    ExposureOverlayMode, MAX_KAWASE_OFFSET_PX, MAX_KAWASE_PASSES, MAX_SPLIT_WIPE_DIM,
    SPLIT_WIPE_KAWASE_WGSL, SplitWipeKawaseConfig, SplitWipeKawaseReport,
    apply_split_wipe_kawase_rgba8, validate_split_wipe_kawase_wgsl,
};

/// Temporally-stabilized physical CoC rack-focus bokeh and Sobel depth-normal relighting.
pub mod cine_focus;
mod cine_focus_math;
pub use cine_focus::{
    CINE_FOCUS_WGSL, CineFocusConfig, CineFocusReport, CineFocusSpecularModel, CineFocusState,
    CineFocusUniforms, MAX_CINE_FOCUS_DIM, MOBILE_CINE_FOCUS_VRAM_CAP_BYTES,
    apply_cine_focus_rgba8, cine_focus_vram_bytes, validate_cine_focus_wgsl,
};
/// Keyframed CineFocus rack-focus pull and depth-normal virtual relighting trajectory.
pub mod cine_focus_rack;
pub use cine_focus_rack::{
    CineFocusRackConfig, CineFocusRackKeyframe, CineFocusRackReport, CineFocusRackSample,
    DEFAULT_CINE_FOCUS_MODEL_ID, MAX_CINE_FOCUS_RACK_FRAMES, MAX_CINE_FOCUS_RACK_KEYFRAMES,
    evaluate_cine_focus_rack, validate_cine_focus_depth_license,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_wgsl_shaders_parse_and_validate_cleanly_in_naga() {
        let registry = ShaderRegistry::build_and_validate().expect("validate built-in shaders");
        assert_eq!(registry.all().len(), 4);

        for id in [
            ShaderId::ChromaKeyDespill,
            ShaderId::OklabColorMatch,
            ShaderId::VirtualRelighting25d,
            ShaderId::FilmEmulation,
        ] {
            let desc = registry.get(id).expect("shader present");
            assert_eq!(desc.entry_point, "main");
            assert_eq!(desc.workgroup_size, [8, 8, 1]);
            assert!(!desc.wgsl_source.is_empty());
        }

        let by_name = registry
            .get_by_name("oklab_color_match")
            .expect("lookup by name");
        assert_eq!(by_name.id, ShaderId::OklabColorMatch);
    }

    #[test]
    fn oklab_round_trip_and_mkl_color_match_math_are_accurate() {
        let samples = [
            [0.85_f32, 0.25, 0.15],
            [0.12, 0.68, 0.34],
            [0.20, 0.35, 0.90],
        ];
        for rgb in samples {
            let lab = linear_srgb_to_oklab(rgb);
            let roundtrip = oklab_to_linear_srgb(lab);
            for c in 0..3 {
                assert!((rgb[c] - roundtrip[c]).abs() < 1e-4);
            }
        }

        let src = [[0.2, 0.2, 0.2], [0.4, 0.4, 0.4]];
        let dst = [[0.3, 0.3, 0.3], [0.7, 0.7, 0.7]];
        let mkl = compute_oklab_mkl_uniforms(&src, &dst, 1.0).expect("compute mkl");
        assert!(mkl.dst_mean[0] > mkl.src_mean[0]);
        assert!(mkl.mkl_row0[0] > 1.0);
    }

    #[test]
    fn uniform_defaults_validate_and_invalid_inputs_are_rejected() {
        ChromaKeyUniforms::default()
            .validate()
            .expect("default chroma key");
        OklabColorMatchUniforms::default()
            .validate()
            .expect("default oklab");
        VirtualRelightingUniforms::default()
            .validate()
            .expect("default relighting");

        let bad_chroma = ChromaKeyUniforms {
            similarity: 1.5,
            ..ChromaKeyUniforms::default()
        };
        assert!(matches!(
            bad_chroma.validate(),
            Err(ShaderError::InvalidUniform {
                field: "similarity",
                ..
            })
        ));

        let bad_relight = VirtualRelightingUniforms {
            light_dir: [0.0, 0.0, 0.0, 0.0],
            ..VirtualRelightingUniforms::default()
        };
        assert!(matches!(
            bad_relight.validate(),
            Err(ShaderError::InvalidUniform {
                field: "light_dir",
                ..
            })
        ));

        assert!(matches!(
            validate_wgsl_source("broken", "@compute fn main( { broken }"),
            Err(ShaderError::WgslParse { .. })
        ));
    }
}
