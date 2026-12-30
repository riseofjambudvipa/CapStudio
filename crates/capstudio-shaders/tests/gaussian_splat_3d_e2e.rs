// SPDX-License-Identifier: Apache-2.0

use capstudio_shaders::{
    GaussianSplat3D, GaussianSplatCamera, GaussianSplatConfig, GaussianSplatModelKind,
    render_gaussian_splats_rgba8, sort_splats_by_camera_depth, validate_gaussian_splat_license,
    validate_gaussian_splat_wgsl,
};

fn sample_splat(z: f32, color: [f32; 3]) -> GaussianSplat3D {
    GaussianSplat3D {
        position: [0.0, 0.0, z],
        velocity_4d: [0.5, 0.0, 0.0],
        scale: [0.6, 0.6, 0.6],
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        opacity: 0.9,
        color_rgb: color,
    }
}

#[test]
fn gaussian_splat_wgsl_validates_with_naga_and_renders_4d_relighting() {
    validate_gaussian_splat_wgsl().expect("3D/4D Gaussian splat WGSL must pass naga validation");

    let config = GaussianSplatConfig {
        width: 32,
        height: 32,
        time_sec: 0.0,
        opacity_scale: 1.0,
        ..GaussianSplatConfig::default()
    };
    let camera = GaussianSplatCamera::default();
    let bg = vec![16u8; 32 * 32 * 4];
    let splats = vec![
        sample_splat(6.0, [0.1, 0.2, 0.95]), // far blue
        sample_splat(3.0, [0.95, 0.2, 0.1]), // near red
    ];

    let order = sort_splats_by_camera_depth(&splats, &camera, 0.0);
    assert_eq!(order, vec![0, 1], "far splat must sort before near splat");

    let report = render_gaussian_splats_rgba8(&bg, &splats, &camera, &config)
        .expect("3DGS render must succeed");
    assert!(!report.bypassed_zero_lsb);
    assert_eq!(report.visible_splats, 2);
    assert_ne!(report.rgba, bg, "rendered splats must modify center pixels");

    // Near red splat must dominate over far blue splat at the center pixel.
    let center = (16 * 32 + 16) * 4;
    assert!(
        report.rgba[center] > report.rgba[center + 2],
        "front-most red splat must occlude back blue splat"
    );
}

#[test]
fn gaussian_splat_enforces_zero_lsb_bypass_and_license_firewall() {
    let bg = vec![42u8; 16 * 16 * 4];
    let camera = GaussianSplatCamera::default();
    let bypass_cfg = GaussianSplatConfig {
        width: 16,
        height: 16,
        opacity_scale: 0.0,
        ..GaussianSplatConfig::default()
    };
    let report = render_gaussian_splats_rgba8(&bg, &[sample_splat(4.0, [1.0, 1.0, 1.0])], &camera, &bypass_cfg)
        .expect("bypass must succeed");
    assert!(report.bypassed_zero_lsb);
    assert_eq!(report.rgba, bg, "0-LSB bypass must preserve every byte");

    assert!(validate_gaussian_splat_license("gsplat-v1", "Apache-2.0").is_ok());
    assert!(validate_gaussian_splat_license("3dgs_inria_v1", "Apache-2.0").is_err());
    assert!(validate_gaussian_splat_license("gsplat-v1", "GPL-3.0-only").is_err());
    assert!(validate_gaussian_splat_license("gsplat-v1", "CC-BY-NC-4.0").is_err());

    let mut bad_cfg = GaussianSplatConfig {
        width: 16,
        height: 16,
        model_kind: GaussianSplatModelKind::GsplatApache2,
        license: "CC_BY_NC_4.0".to_owned(),
        ..GaussianSplatConfig::default()
    };
    assert!(render_gaussian_splats_rgba8(&bg, &[], &camera, &bad_cfg).is_err());

    bad_cfg.license = "Apache-2.0".to_owned();
    bad_cfg.time_sec = f32::NAN;
    assert!(render_gaussian_splats_rgba8(&bg, &[], &camera, &bad_cfg).is_err());
}
