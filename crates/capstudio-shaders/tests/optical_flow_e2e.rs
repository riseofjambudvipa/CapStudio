// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for Milestone 21.1 Horn-Schunck Optical Flow & Frame-Blended
//! Slow-Motion WGSL + CPU Oracle (`capstudio-shaders::optical_flow`).

use capstudio_shaders::{
    MAX_OPTICAL_FLOW_DIM, OpticalFlowConfig, OpticalFlowMode, ShaderError,
    interpolate_optical_flow_rgba8, validate_optical_flow_wgsl, warp_bidirectional_rgba8,
};

fn render_gaussian_blob(width: u32, height: u32, cx: f32, cy: f32, sigma: f32) -> Vec<u8> {
    let mut out = vec![0_u8; (width * height * 4) as usize];
    let two_s2 = 2.0 * sigma * sigma;
    for y in 0..height {
        for x in 0..width {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let intensity = (-(dx * dx + dy * dy) / two_s2).exp();
            let v = (intensity * 255.0).round() as u8;
            let idx = ((y * width + x) * 4) as usize;
            out[idx] = v;
            out[idx + 1] = v;
            out[idx + 2] = v;
            out[idx + 3] = 255;
        }
    }
    out
}

fn solid_rgba8(width: u32, height: u32, rgba: [u8; 4]) -> Vec<u8> {
    let mut out = vec![0_u8; (width * height * 4) as usize];
    for px in out.as_chunks_mut::<4>().0 {
        px.copy_from_slice(&rgba);
    }
    out
}

fn mean_abs_error_rgb(a: &[u8], b: &[u8]) -> f32 {
    assert_eq!(a.len(), b.len());
    let mut sum = 0.0_f32;
    let mut count = 0usize;
    for (pa, pb) in a.as_chunks::<4>().0.iter().zip(b.as_chunks::<4>().0.iter()) {
        for c in 0..3 {
            sum += (pa[c] as f32 - pb[c] as f32).abs();
            count += 1;
        }
    }
    sum / count.max(1) as f32
}

#[test]
fn wgsl_optical_flow_validates_in_naga() {
    validate_optical_flow_wgsl().expect("optical_flow.wgsl must validate cleanly in naga");
}

#[test]
fn static_frames_produce_zero_flow_and_exact_identity_output() {
    let (w, h) = (32, 32);
    let frame = render_gaussian_blob(w, h, 16.0, 16.0, 5.0);
    let out = interpolate_optical_flow_rgba8(&frame, &frame, w, h, OpticalFlowConfig::default())
        .expect("static frames succeed");

    assert!(out.report.wgsl_validated);
    assert!(!out.report.scene_cut_fallback);
    assert_eq!(out.report.effective_mode, OpticalFlowMode::OpticalFlow);
    assert!(out.report.max_flow_px < 1e-4, "max_flow={}", out.report.max_flow_px);
    assert_eq!(out.rgba8, frame);
}

#[test]
fn translating_blob_recovers_horizontal_flow_and_beats_frame_blend_at_midpoint() {
    let (w, h) = (48, 32);
    let frame_a = render_gaussian_blob(w, h, 18.0, 16.0, 5.5);
    let frame_b = render_gaussian_blob(w, h, 22.0, 16.0, 5.5);
    let truth_mid = render_gaussian_blob(w, h, 20.0, 16.0, 5.5);

    let flow_cfg = OpticalFlowConfig {
        mode: OpticalFlowMode::OpticalFlow,
        alpha: 8.0,
        iterations: 32,
        pyramid_levels: 3,
        blend_t: 0.5,
        ..OpticalFlowConfig::default()
    };
    let flow_out =
        interpolate_optical_flow_rgba8(&frame_a, &frame_b, w, h, flow_cfg).expect("flow warp");

    let blend_cfg = OpticalFlowConfig {
        mode: OpticalFlowMode::FrameBlend,
        ..flow_cfg
    };
    let blend_out =
        interpolate_optical_flow_rgba8(&frame_a, &frame_b, w, h, blend_cfg).expect("frame blend");

    assert!(
        flow_out.report.mean_u_px > 0.1,
        "expected positive horizontal flow u, got {}",
        flow_out.report.mean_u_px
    );
    assert!(
        flow_out.report.mean_v_px.abs() < flow_out.report.mean_u_px.abs(),
        "expected dominant horizontal motion: u={}, v={}",
        flow_out.report.mean_u_px,
        flow_out.report.mean_v_px
    );

    let flow_mae = mean_abs_error_rgb(&flow_out.rgba8, &truth_mid);
    let blend_mae = mean_abs_error_rgb(&blend_out.rgba8, &truth_mid);
    assert!(
        flow_mae < blend_mae,
        "optical flow MAE ({flow_mae:.3}) must improve over naive FrameBlend MAE ({blend_mae:.3})"
    );
}

#[test]
fn hard_scene_cut_triggers_frame_blend_fallback_within_one_lsb() {
    let (w, h) = (16, 16);
    let black = solid_rgba8(w, h, [10, 10, 10, 255]);
    let white = solid_rgba8(w, h, [240, 240, 240, 255]);
    let cfg = OpticalFlowConfig {
        blend_t: 0.5,
        ..OpticalFlowConfig::default()
    };

    let out = interpolate_optical_flow_rgba8(&black, &white, w, h, cfg).expect("scene cut");
    assert!(out.report.scene_cut_fallback);
    assert_eq!(out.report.effective_mode, OpticalFlowMode::FrameBlend);
    for px in out.rgba8.as_chunks::<4>().0 {
        assert!((px[0] as i16 - 125).abs() <= 1);
        assert!((px[1] as i16 - 125).abs() <= 1);
        assert!((px[2] as i16 - 125).abs() <= 1);
        assert_eq!(px[3], 255);
    }
}

#[test]
fn bidirectional_warp_endpoints_and_occlusion_fallback_work() {
    let (w, h) = (16, 16);
    let frame_a = render_gaussian_blob(w, h, 6.0, 8.0, 3.0);
    let frame_b = render_gaussian_blob(w, h, 10.0, 8.0, 3.0);

    let out_0 = interpolate_optical_flow_rgba8(
        &frame_a,
        &frame_b,
        w,
        h,
        OpticalFlowConfig {
            blend_t: 0.0,
            ..OpticalFlowConfig::default()
        },
    )
    .expect("t=0");
    assert!(mean_abs_error_rgb(&out_0.rgba8, &frame_a) < 1.0);

    let out_1 = interpolate_optical_flow_rgba8(
        &frame_a,
        &frame_b,
        w,
        h,
        OpticalFlowConfig {
            blend_t: 1.0,
            ..OpticalFlowConfig::default()
        },
    )
    .expect("t=1");
    assert!(mean_abs_error_rgb(&out_1.rgba8, &frame_b) < 1.0);

    // Explicit mismatched flow triggers photometric occlusion fallback to linear blend.
    let bad_flow = vec![[12.0_f32, 0.0_f32]; (w * h) as usize];
    let (warped, occ_ratio) = warp_bidirectional_rgba8(
        &frame_a,
        &frame_b,
        &bad_flow,
        w,
        h,
        OpticalFlowConfig {
            occlusion_threshold: 0.10,
            ..OpticalFlowConfig::default()
        },
        false,
    )
    .expect("occlusion warp");
    assert!(occ_ratio > 0.0, "expected occluded pixels to trigger fallback");
    assert_eq!(warped.len(), (w * h * 4) as usize);
}

#[test]
fn fail_closed_rejects_invalid_dims_buffers_and_non_finite_config() {
    let valid = solid_rgba8(8, 8, [128, 128, 128, 255]);
    assert!(matches!(
        interpolate_optical_flow_rgba8(&valid, &valid, 0, 8, OpticalFlowConfig::default()),
        Err(ShaderError::InvalidBuffer { .. })
    ));
    assert!(matches!(
        interpolate_optical_flow_rgba8(
            &valid,
            &valid,
            MAX_OPTICAL_FLOW_DIM + 1,
            8,
            OpticalFlowConfig::default()
        ),
        Err(ShaderError::InvalidBuffer { .. })
    ));
    assert!(matches!(
        interpolate_optical_flow_rgba8(&valid[..12], &valid, 8, 8, OpticalFlowConfig::default()),
        Err(ShaderError::InvalidBuffer { .. })
    ));

    for bad_cfg in [
        OpticalFlowConfig {
            alpha: f32::NAN,
            ..OpticalFlowConfig::default()
        },
        OpticalFlowConfig {
            alpha: 0.5,
            ..OpticalFlowConfig::default()
        },
        OpticalFlowConfig {
            iterations: 0,
            ..OpticalFlowConfig::default()
        },
        OpticalFlowConfig {
            iterations: 65,
            ..OpticalFlowConfig::default()
        },
        OpticalFlowConfig {
            pyramid_levels: 4,
            ..OpticalFlowConfig::default()
        },
        OpticalFlowConfig {
            blend_t: 1.5,
            ..OpticalFlowConfig::default()
        },
    ] {
        assert!(matches!(
            interpolate_optical_flow_rgba8(&valid, &valid, 8, 8, bad_cfg),
            Err(ShaderError::InvalidUniform { .. })
        ));
    }
}
