// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_shaders::{
    CameraKeyframe3D, FlythroughConfig, GaussianSplat3D, evaluate_catmull_rom_camera,
    evaluate_gaussian_splat_flythrough,
};

fn sample_splats() -> Vec<GaussianSplat3D> {
    (0..16)
        .map(|i| GaussianSplat3D {
            position: [i as f32 * 0.25, 0.0, 2.0 + i as f32 * 0.8],
            velocity_4d: [0.0, 0.0, 0.2],
            scale: [0.2, 0.2, 0.2],
            rotation_quat: [0.0, 0.0, 0.0, 1.0],
            opacity: 0.9,
            color_rgb: [0.7, 0.8, 0.9],
        })
        .collect()
}

fn sample_keyframes() -> Vec<CameraKeyframe3D> {
    vec![
        CameraKeyframe3D { time_sec: 0.0, position: [0.0, 0.0, 0.0], look_at: [0.0, 0.0, 5.0], fov_deg: 50.0 },
        CameraKeyframe3D { time_sec: 0.5, position: [1.0, 0.4, 3.0], look_at: [0.0, 0.0, 8.0], fov_deg: 45.0 },
        CameraKeyframe3D { time_sec: 1.0, position: [0.0, 0.0, 6.0], look_at: [0.0, 0.0, 12.0], fov_deg: 55.0 },
    ]
}

#[test]
fn flythrough_interpolates_camera_culls_frustum_and_meets_100fps_budget() {
    let splats = sample_splats();
    let kfs = sample_keyframes();
    let mid = evaluate_catmull_rom_camera(&kfs, 0.5).expect("midpoint pose");
    assert!((mid.position[2] - 3.0).abs() < 1e-4);
    assert!((mid.fov_deg - 45.0).abs() < 1e-4);

    let cfg = FlythroughConfig {
        width: 1920,
        height: 1080,
        fps: 60.0,
        frame_count: 10,
        ..FlythroughConfig::default()
    };
    let report = evaluate_gaussian_splat_flythrough(&splats, &kfs, &cfg).expect("flythrough ok");
    assert_eq!(report.spdx_license, "Apache-2.0");
    assert_eq!(report.frames.len(), 10);
    assert!(report.within_mobile_vram_cap);
    assert!(report.meets_100fps_target);
    assert!(!report.bypass_zero_lsb);
    assert!(report.frames[0].visible_splats > 0);
    assert!(report.frames[0].bitonic_passes > 0);
}

#[test]
fn flythrough_supports_zero_lsb_bypass_and_rejects_noncommercial_and_invalid_inputs() {
    let splats = sample_splats();
    let kfs = sample_keyframes();

    let bypass_cfg = FlythroughConfig { bypass: true, frame_count: 4, ..FlythroughConfig::default() };
    let bypass_rep = evaluate_gaussian_splat_flythrough(&splats, &kfs, &bypass_cfg).expect("bypass ok");
    assert!(bypass_rep.bypass_zero_lsb);
    assert_eq!(bypass_rep.estimated_peak_frame_ms, 0.0);
    assert!(bypass_rep.frames.iter().all(|f| f.bitonic_passes == 0));

    let blocked_inria = FlythroughConfig {
        model_id: "inria-3dgs-research".to_owned(),
        license: "Apache-2.0".to_owned(),
        ..FlythroughConfig::default()
    };
    assert!(evaluate_gaussian_splat_flythrough(&splats, &kfs, &blocked_inria).is_err());

    let unsorted_kfs = vec![
        CameraKeyframe3D { time_sec: 1.0, position: [0.0; 3], look_at: [0.0, 0.0, 5.0], fov_deg: 50.0 },
        CameraKeyframe3D { time_sec: 0.2, position: [0.0; 3], look_at: [0.0, 0.0, 5.0], fov_deg: 50.0 },
    ];
    assert!(evaluate_gaussian_splat_flythrough(&splats, &unsorted_kfs, &FlythroughConfig::default()).is_err());
    assert!(evaluate_gaussian_splat_flythrough(&splats, &[], &FlythroughConfig::default()).is_err());
}
