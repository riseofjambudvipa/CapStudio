// SPDX-License-Identifier: Apache-2.0

//! End-to-end verification tests for 2.5D parallax camera projection,
//! near-plane culling, CoC blur radius, and WGSL validation.

use capstudio_render::error::RenderError;
use capstudio_render::parallax_25d::{
    ParallaxCamera25D, ParallaxLayerSpec, composite_parallax_25d_rgba8, validate_parallax_25d_wgsl,
};

fn solid_bar_layer(w: u32, h: u32, bar_x: u32, rgba: [u8; 4]) -> Vec<u8> {
    let mut buf = vec![0_u8; (w * h * 4) as usize];
    for y in 0..h {
        let idx = ((y * w + bar_x) * 4) as usize;
        buf[idx..idx + 4].copy_from_slice(&rgba);
    }
    buf
}

fn find_centroid_x(rgba: &[u8], w: u32, h: u32, channel: usize) -> f32 {
    let mut sum_w = 0.0_f32;
    let mut sum_x = 0.0_f32;
    for y in 0..h {
        for x in 0..w {
            let idx = ((y * w + x) * 4) as usize;
            let val = f32::from(rgba[idx + channel]);
            if val > 0.0 {
                sum_w += val;
                sum_x += val * x as f32;
            }
        }
    }
    if sum_w == 0.0 { 0.0 } else { sum_x / sum_w }
}

#[test]
fn wgsl_parallax_25d_camera_validates() {
    validate_parallax_25d_wgsl().expect("parallax_25d_camera.wgsl must validate");
}

#[test]
fn near_layer_shifts_more_than_far_layer_under_camera_pan() {
    let w = 32;
    let h = 16;
    let near_spec = ParallaxLayerSpec {
        layer_id: "near".to_string(),
        z_depth: 1.0,
        opacity: 1.0,
        width: w,
        height: h,
    };
    let far_spec = ParallaxLayerSpec {
        layer_id: "far".to_string(),
        z_depth: 4.0,
        opacity: 1.0,
        width: w,
        height: h,
    };
    let near_px = solid_bar_layer(w, h, 10, [255, 0, 0, 255]);
    let far_px = solid_bar_layer(w, h, 10, [0, 0, 255, 255]);

    let cam = ParallaxCamera25D {
        offset_x: 0.25,
        offset_y: 0.0,
        dolly_z: 0.0,
        focal_length_mm: 50.0,
        focus_distance: 2.0,
        aperture_strength: 0.0,
    };

    let (out, report) =
        composite_parallax_25d_rgba8(&[(&near_spec, &near_px), (&far_spec, &far_px)], w, h, &cam)
            .expect("composite parallax");
    assert_eq!(report.layers_composited, 2);
    assert_eq!(report.max_blur_radius_px, 0.0);

    let near_cx = find_centroid_x(&out, w, h, 0);
    let far_cx = find_centroid_x(&out, w, h, 2);
    assert!(
        (near_cx - 10.0) > (far_cx - 10.0) + 3.0,
        "expected near shift ({near_cx}) >> far shift ({far_cx})"
    );
}

#[test]
fn zero_blur_at_focus_distance_and_nonzero_blur_out_of_focus() {
    let w = 24;
    let h = 24;
    let px = solid_bar_layer(w, h, 12, [255, 255, 255, 255]);
    let in_focus = ParallaxLayerSpec {
        layer_id: "focus".to_string(),
        z_depth: 3.0,
        opacity: 1.0,
        width: w,
        height: h,
    };
    let cam = ParallaxCamera25D {
        focus_distance: 3.0,
        aperture_strength: 6.0,
        ..ParallaxCamera25D::default()
    };
    let (_, report_focus) = composite_parallax_25d_rgba8(&[(&in_focus, &px)], w, h, &cam)
        .expect("in-focus render");
    assert_eq!(report_focus.max_blur_radius_px, 0.0);

    let oof = ParallaxLayerSpec {
        layer_id: "oof".to_string(),
        z_depth: 6.0,
        opacity: 1.0,
        width: w,
        height: h,
    };
    let (oof_out, report_oof) =
        composite_parallax_25d_rgba8(&[(&oof, &px)], w, h, &cam).expect("out-of-focus render");
    assert!(report_oof.max_blur_radius_px >= 2.0);
    assert_ne!(report_focus.pixel_checksum, report_oof.pixel_checksum);
    // Blurring spreads energy into adjacent column x = 13
    assert!(oof_out[(12 * w as usize + 13) * 4] > 0);
}

#[test]
fn culls_layers_behind_or_on_near_plane_and_rejects_invalid_inputs() {
    let w = 8;
    let h = 8;
    let px = vec![255_u8; (w * h * 4) as usize];
    let behind = ParallaxLayerSpec {
        layer_id: "behind".to_string(),
        z_depth: 1.02,
        opacity: 1.0,
        width: w,
        height: h,
    };
    let cam = ParallaxCamera25D {
        dolly_z: 1.0,
        ..ParallaxCamera25D::default()
    };
    let (out, report) =
        composite_parallax_25d_rgba8(&[(&behind, &px)], w, h, &cam).expect("cull near plane");
    assert_eq!(report.layers_composited, 0);
    assert!(out.iter().all(|&b| b == 0));

    // Invalid NaN camera offset
    let bad_cam = ParallaxCamera25D {
        offset_x: f32::NAN,
        ..ParallaxCamera25D::default()
    };
    assert!(matches!(
        composite_parallax_25d_rgba8(&[], w, h, &bad_cam),
        Err(RenderError::InvalidArgument(_))
    ));

    // Invalid dimension > 4096
    assert!(matches!(
        composite_parallax_25d_rgba8(&[], 4097, 8, &ParallaxCamera25D::default()),
        Err(RenderError::InvalidDimensions { .. })
    ));

    // Invalid opacity
    let bad_layer = ParallaxLayerSpec {
        layer_id: "bad_op".to_string(),
        z_depth: 2.0,
        opacity: 1.5,
        width: w,
        height: h,
    };
    assert!(matches!(
        composite_parallax_25d_rgba8(&[(&bad_layer, &px)], w, h, &ParallaxCamera25D::default()),
        Err(RenderError::InvalidLayer { .. })
    ));
}
