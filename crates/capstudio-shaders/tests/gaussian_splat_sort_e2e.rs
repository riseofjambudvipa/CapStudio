// SPDX-License-Identifier: Apache-2.0

use capstudio_shaders::{
    GaussianSplat3D, GaussianSplatCamera, MAX_SORT_SPLATS, MOBILE_3DGS_VRAM_CAP_BYTES,
    encode_descending_depth_key, plan_bitonic_sort_passes, run_bitonic_depth_sort_cpu_oracle,
    sort_splats_by_camera_depth, validate_gaussian_splat_sort_wgsl,
};

fn make_splat(z: f32, vz: f32) -> GaussianSplat3D {
    GaussianSplat3D {
        position: [0.0, 0.0, z],
        velocity_4d: [0.0, 0.0, vz],
        scale: [0.25, 0.25, 0.25],
        rotation_quat: [0.0, 0.0, 0.0, 1.0],
        opacity: 0.9,
        color_rgb: [0.8, 0.4, 0.2],
    }
}

#[test]
fn wgsl_bitonic_sort_validates_and_matches_back_to_front_oracle() {
    assert!(validate_gaussian_splat_sort_wgsl().is_ok());

    let cam = GaussianSplatCamera::default();
    let splats = vec![
        make_splat(2.0, 0.0),
        make_splat(15.5, 0.0),
        make_splat(4.25, 0.0),
        make_splat(9.0, 0.0),
        make_splat(0.05, 0.0), // culled behind near_plane=0.1
        make_splat(15.5, 0.0), // tie-break deterministic by index
    ];

    let (gpu_order, report) =
        run_bitonic_depth_sort_cpu_oracle(&splats, &cam, 0.0).expect("bitonic oracle");
    let ref_order: Vec<usize> = sort_splats_by_camera_depth(&splats, &cam, 0.0)
        .into_iter()
        .filter(|&i| splats[i].position[2] > cam.near_plane)
        .collect();

    assert_eq!(report.input_splats, 6);
    assert_eq!(report.visible_splats, 5);
    assert_eq!(report.padded_count, 8);
    assert!(report.vram_bytes <= MOBILE_3DGS_VRAM_CAP_BYTES);
    assert_eq!(gpu_order, ref_order);
    assert_eq!(gpu_order, vec![1, 5, 3, 2, 0]);
}

#[test]
fn four_d_velocity_reorders_splats_over_time() {
    let cam = GaussianSplatCamera::default();
    let splats = vec![make_splat(5.0, 6.0), make_splat(8.0, -2.0)];

    let (t0, _) = run_bitonic_depth_sort_cpu_oracle(&splats, &cam, 0.0).expect("t=0");
    assert_eq!(t0, vec![1, 0]);

    let (t1, _) = run_bitonic_depth_sort_cpu_oracle(&splats, &cam, 1.0).expect("t=1");
    // At t=1.0: splat 0 is at z=11.0 (farther), splat 1 is at z=6.0 (closer).
    assert_eq!(t1, vec![0, 1]);
}

#[test]
fn rejects_non_finite_depths_invalid_camera_and_excessive_splat_counts() {
    assert!(encode_descending_depth_key(f32::NAN).is_err());
    assert!(encode_descending_depth_key(f32::INFINITY).is_err());
    assert!(plan_bitonic_sort_passes(MAX_SORT_SPLATS + 1).is_err());

    let bad_cam = GaussianSplatCamera {
        near_plane: 10.0,
        far_plane: 5.0,
        ..GaussianSplatCamera::default()
    };
    assert!(run_bitonic_depth_sort_cpu_oracle(&[make_splat(2.0, 0.0)], &bad_cam, 0.0).is_err());

    let nan_splat = vec![make_splat(f32::NAN, 0.0)];
    assert!(
        run_bitonic_depth_sort_cpu_oracle(&nan_splat, &GaussianSplatCamera::default(), 0.0)
            .is_err()
    );

    let (empty, report) =
        run_bitonic_depth_sort_cpu_oracle(&[], &GaussianSplatCamera::default(), 0.0).expect("empty");
    assert!(empty.is_empty());
    assert_eq!(report.pass_count, 0);
}
