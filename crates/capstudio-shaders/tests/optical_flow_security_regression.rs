// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_shaders::optical_flow::{
    OpticalFlowConfig, OpticalFlowMode, warp_bidirectional_rgba8,
};

#[test]
fn warp_bidirectional_accepts_finite_flow_vectors() {
    let frame_a = vec![120_u8; 4 * 4 * 4];
    let frame_b = vec![140_u8; 4 * 4 * 4];
    let flow = vec![[0.5_f32, -0.25_f32]; 16];
    let cfg = OpticalFlowConfig {
        mode: OpticalFlowMode::OpticalFlow,
        blend_t: 0.5,
        ..OpticalFlowConfig::default()
    };
    let (out, occluded_ratio) =
        warp_bidirectional_rgba8(&frame_a, &frame_b, &flow, 4, 4, cfg, false)
            .expect("finite flow must succeed");
    assert_eq!(out.len(), 64);
    assert!((0.0..=1.0).contains(&occluded_ratio));
}

#[test]
fn warp_bidirectional_rejects_nan_and_inf_flow_vectors() {
    let frame_a = vec![120_u8; 4 * 4 * 4];
    let frame_b = vec![140_u8; 4 * 4 * 4];
    let cfg = OpticalFlowConfig {
        mode: OpticalFlowMode::OpticalFlow,
        blend_t: 0.5,
        ..OpticalFlowConfig::default()
    };

    let mut nan_flow = vec![[0.0_f32, 0.0_f32]; 16];
    nan_flow[5] = [f32::NAN, 0.0];
    let err_nan = warp_bidirectional_rgba8(&frame_a, &frame_b, &nan_flow, 4, 4, cfg, false)
        .expect_err("NaN flow must be rejected");
    assert!(err_nan.to_string().contains("non-finite"));

    let mut inf_flow = vec![[0.0_f32, 0.0_f32]; 16];
    inf_flow[3] = [0.0, f32::INFINITY];
    let err_inf = warp_bidirectional_rgba8(&frame_a, &frame_b, &inf_flow, 4, 4, cfg, false)
        .expect_err("Inf flow must be rejected");
    assert!(err_inf.to_string().contains("non-finite"));
}
