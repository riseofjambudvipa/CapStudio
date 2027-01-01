// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_shaders::cine_focus_rack::validate_cine_focus_depth_license;
use capstudio_shaders::gaussian_splat_3d::GaussianSplat3D;
use capstudio_shaders::gaussian_splat_camera::{
    CameraKeyframe3D, FlythroughConfig, evaluate_gaussian_splat_flythrough,
};

#[test]
fn cine_focus_firewall_blocks_nc_and_unapproved_tiny_models() {
    assert!(validate_cine_focus_depth_license("video-depth-anything-small-int8", "Apache-2.0").is_ok());
    assert!(validate_cine_focus_depth_license("depth-anything-v2-small-nc", "Apache-2.0").is_err());
    assert!(validate_cine_focus_depth_license("unapproved-proprietary-tiny", "Apache-2.0").is_err());
}

#[test]
fn splat_flythrough_bypass_skips_culling_work() {
    let splats = vec![
        GaussianSplat3D {
            position: [0.0, 0.0, 3.0],
            scale: [0.1, 0.1, 0.1],
            rotation_quat: [0.0, 0.0, 0.0, 1.0],
            color_rgb: [1.0, 0.5, 0.2],
            opacity: 0.9,
            velocity_4d: [0.0, 0.0, 0.0],
        };
        256
    ];
    let keyframes = vec![
        CameraKeyframe3D { time_sec: 0.0, position: [0.0, 0.0, 0.0], look_at: [0.0, 0.0, 3.0], fov_deg: 60.0 },
        CameraKeyframe3D { time_sec: 1.0, position: [0.0, 0.0, 0.5], look_at: [0.0, 0.0, 3.0], fov_deg: 60.0 },
    ];
    let cfg = FlythroughConfig {
        frame_count: 10,
        bypass: true,
        ..Default::default()
    };
    let rep = evaluate_gaussian_splat_flythrough(&splats, &keyframes, &cfg).expect("bypass should succeed");
    assert!(rep.frames.iter().all(|f| f.visible_splats == 0 && f.bitonic_passes == 0));
}
