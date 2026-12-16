// SPDX-License-Identifier: Apache-2.0

use capstudio_shaders::{
    DepthCompositeUniforms, ShaderError, composite_depth_behind_subject_rgba8,
    validate_depth_compositor_wgsl,
};

#[test]
fn depth_behind_subject_wgsl_validates_cleanly_in_naga() {
    validate_depth_compositor_wgsl().expect("naga must validate 3-layer depth WGSL");
}

#[test]
fn three_layer_compositor_places_giant_captions_behind_subject_matte() {
    // 3 pixels:
    // px0: background only (matte = 0), caption opaque yellow -> output = yellow caption
    // px1: subject foreground (matte = 255), caption opaque yellow -> output = red foreground
    // px2: hair edge (matte = 128), caption opaque yellow -> output = smooth blend between yellow & red
    let bg = vec![
        10, 20, 40, 255, // px0
        10, 20, 40, 255, // px1
        10, 20, 40, 255, // px2
    ];
    let caption = vec![
        250, 220, 20, 255, // px0
        250, 220, 20, 255, // px1
        250, 220, 20, 255, // px2
    ];
    let fg = vec![
        220, 30, 30, 255, // px0
        220, 30, 30, 255, // px1
        220, 30, 30, 255, // px2
    ];
    let matte = vec![0_u8, 255, 128];

    let out = composite_depth_behind_subject_rgba8(
        &bg,
        &caption,
        &fg,
        &matte,
        &DepthCompositeUniforms::default(),
    )
    .expect("composite 3 layers");

    // px0 shows giant caption over background
    assert_eq!(&out[0..4], &[250, 220, 20, 255]);
    // px1 foreground occludes giant caption
    assert_eq!(&out[4..8], &[220, 30, 30, 255]);
    // px2 smoothly blends foreground over caption
    assert!(out[9] > 30 && out[9] < 220);
    assert_eq!(out[11], 255);
}

#[test]
fn depth_compositor_rejects_invalid_uniforms_and_mismatched_buffers() {
    let bad = DepthCompositeUniforms {
        matte_threshold: 1.5,
        ..DepthCompositeUniforms::default()
    };
    assert!(matches!(
        bad.validate(),
        Err(ShaderError::InvalidUniform {
            field: "matte_threshold",
            ..
        })
    ));

    let err_empty = composite_depth_behind_subject_rgba8(
        &[],
        &[],
        &[],
        &[],
        &DepthCompositeUniforms::default(),
    )
    .expect_err("empty matte must fail");
    assert!(matches!(err_empty, ShaderError::InvalidUniform { .. }));

    let err_len = composite_depth_behind_subject_rgba8(
        &[0; 4],
        &[0; 4],
        &[0; 8],
        &[255],
        &DepthCompositeUniforms::default(),
    )
    .expect_err("mismatched RGBA length must fail");
    assert!(matches!(err_len, ShaderError::InvalidUniform { .. }));
}
