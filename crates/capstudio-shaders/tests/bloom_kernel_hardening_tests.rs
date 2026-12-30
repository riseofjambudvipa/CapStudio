// SPDX-License-Identifier: Apache-2.0

use capstudio_shaders::bloom_motion_blur_math::{
    MAX_GAUSSIAN_RADIUS_PX, build_gaussian_kernel_1d,
};

#[test]
fn gaussian_kernel_unit_energy_and_clamped_against_overflow() {
    let normal = build_gaussian_kernel_1d(4);
    assert_eq!(normal.len(), 9);
    let sum: f32 = normal.iter().sum();
    assert!((sum - 1.0).abs() < 1e-4);

    let max_kernel = build_gaussian_kernel_1d(u32::MAX);
    assert_eq!(max_kernel.len(), (MAX_GAUSSIAN_RADIUS_PX as usize) * 2 + 1);
    assert!(max_kernel.iter().all(|w| w.is_finite() && *w >= 0.0));

    let wrapped_kernel = build_gaussian_kernel_1d((i32::MAX as u32).saturating_add(5));
    assert_eq!(wrapped_kernel.len(), (MAX_GAUSSIAN_RADIUS_PX as usize) * 2 + 1);
}
