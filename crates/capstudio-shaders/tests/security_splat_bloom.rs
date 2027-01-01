// SPDX-License-Identifier: Apache-2.0
// Positive & negative regression tests for 3DGS license allowlist and bloom math bounds.

use capstudio_shaders::validate_gaussian_splat_license;

#[test]
fn gaussian_splat_license_enforces_positive_allowlist() {
    // Positive: approved gsplat Apache-2.0 family.
    assert!(validate_gaussian_splat_license("gsplat-v1.4", "Apache-2.0").is_ok());
    assert!(validate_gaussian_splat_license("brush-3dgs", "MIT").is_ok());

    // Negative 1: unlisted model claiming Apache-2.0 rejected.
    assert!(validate_gaussian_splat_license("unknown-splat-v9", "Apache-2.0").is_err());
    // Negative 2: non-commercial token in model_id rejected.
    assert!(validate_gaussian_splat_license("gsplat-nc-eval", "Apache-2.0").is_err());
}
