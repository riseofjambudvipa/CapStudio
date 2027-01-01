// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_render_3d::{
    RENDER_3D_SPLAT_MAX_VRAM_MIB, Render3dError, SplatStudioRelightRequest,
    evaluate_splat_studio_relight, validate_splat_relight_firewall,
};

#[test]
fn positive_3dgs_relight_flythrough_meets_100fps_vram_and_cutaway() {
    let req = SplatStudioRelightRequest {
        splat_count: 1024,
        frame_count: 8,
        cutaway_plane_x: Some(0.0),
        key_kelvin: 3200.0,
        ..SplatStudioRelightRequest::default()
    };
    let report = evaluate_splat_studio_relight(&req).expect("valid 3DGS studio relight");
    assert_eq!(report.frames.len(), 8);
    assert!(report.vram_within_mobile_cap);
    assert!(report.meets_100fps_budget);
    assert!(report.estimated_fps >= 100.0);
    assert!(!report.is_zero_lsb_bypass);
    assert!(report.max_luma_delta > 0.0);
    assert!(report.total_cutaway_clipped > 0);
    // Warm 3200K key light has R > B
    assert!(report.key_tint_rgb[0] > report.key_tint_rgb[2]);
}

#[test]
fn exact_zero_lsb_bypass_when_bypass_flag_or_zero_lights() {
    let by_flag = SplatStudioRelightRequest {
        bypass: true,
        ..SplatStudioRelightRequest::default()
    };
    let r1 = evaluate_splat_studio_relight(&by_flag).expect("bypass by flag");
    assert!(r1.is_zero_lsb_bypass);
    assert_eq!(r1.max_luma_delta, 0.0);

    let by_zero_lights = SplatStudioRelightRequest {
        key_light_intensity: 0.0,
        fill_light_intensity: 0.0,
        rim_light_intensity: 0.0,
        ..SplatStudioRelightRequest::default()
    };
    let r2 = evaluate_splat_studio_relight(&by_zero_lights).expect("bypass by zero lights");
    assert!(r2.is_zero_lsb_bypass);
    assert_eq!(r2.max_luma_delta, 0.0);
}

#[test]
fn negative_firewall_blocks_inria_gpl_ccbync_homoglyphs_and_vram_overflow() {
    assert!(matches!(
        validate_splat_relight_firewall("inria-3dgs-v1", "Apache-2.0", 64),
        Err(Render3dError::LicenseFirewallBlocked { .. })
    ));
    assert!(matches!(
        validate_splat_relight_firewall("graphdeco-splat", "MIT", 64),
        Err(Render3dError::LicenseFirewallBlocked { .. })
    ));
    assert!(matches!(
        validate_splat_relight_firewall("gsplat-webgpu-v1", "GPL-3.0", 64),
        Err(Render3dError::LicenseFirewallBlocked { .. })
    ));
    assert!(matches!(
        validate_splat_relight_firewall("gsplat-webgpu-v1", "CC-BY-NC-4.0", 64),
        Err(Render3dError::LicenseFirewallBlocked { .. })
    ));
    // Cyrillic 'а' homoglyph in model_id
    assert!(matches!(
        validate_splat_relight_firewall("gspl\u{0430}t-webgpu", "Apache-2.0", 64),
        Err(Render3dError::LicenseFirewallBlocked { .. })
    ));
    // Unknown model family outside allowlist
    assert!(matches!(
        validate_splat_relight_firewall("random-splat-v9", "Apache-2.0", 64),
        Err(Render3dError::LicenseFirewallBlocked { .. })
    ));
    // Mobile VRAM ceiling exceeded
    assert!(matches!(
        validate_splat_relight_firewall(
            "gsplat-webgpu-v1",
            "Apache-2.0",
            RENDER_3D_SPLAT_MAX_VRAM_MIB + 1
        ),
        Err(Render3dError::InvalidSplatRelight { .. })
    ));
}

#[test]
fn negative_invalid_lighting_nan_and_bounds_fail_closed() {
    let bad = SplatStudioRelightRequest {
        key_light_intensity: f32::NAN,
        ..SplatStudioRelightRequest::default()
    };
    assert!(matches!(
        evaluate_splat_studio_relight(&bad),
        Err(Render3dError::InvalidSplatRelight { .. })
    ));

    let bad_cut = SplatStudioRelightRequest {
        cutaway_plane_x: Some(f32::INFINITY),
        ..SplatStudioRelightRequest::default()
    };
    assert!(matches!(
        evaluate_splat_studio_relight(&bad_cut),
        Err(Render3dError::InvalidSplatRelight { .. })
    ));
}
