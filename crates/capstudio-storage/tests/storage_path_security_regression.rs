// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_storage::brand_kit_proxy::validate_safe_path;

#[test]
fn storage_path_validator_blocks_percent_traversal_and_control_chars() {
    assert!(validate_safe_path("logo", "assets/logo.png").is_ok());
    assert!(validate_safe_path("logo", "assets/%2e%2e/secret.png").is_err());
    assert!(validate_safe_path("logo", "assets/logo\n.png").is_err());
}
