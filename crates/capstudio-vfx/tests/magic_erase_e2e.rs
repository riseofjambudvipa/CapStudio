// SPDX-License-Identifier: Apache-2.0

use capstudio_vfx::{
    run_temporal_magic_erase_rgba8, MagicEraseBox, MagicEraseConfig, MagicEraseStroke,
    TemporalNeighborFrame,
};

fn solid_frame(w: u32, h: u32, rgba: [u8; 4]) -> Vec<u8> {
    let mut buf = Vec::with_capacity((w * h * 4) as usize);
    for _ in 0..(w * h) {
        buf.extend_from_slice(&rgba);
    }
    buf
}

#[test]
fn empty_mask_triggers_zero_lsb_identity_bypass() {
    let frame = solid_frame(32, 32, [40, 120, 200, 255]);
    let res = run_temporal_magic_erase_rgba8(32, 32, &frame, None, &[], &MagicEraseConfig::default())
        .expect("identity bypass");
    assert!(res.metrics.identity_bypass);
    assert_eq!(res.metrics.total_masked_pixels, 0);
    assert_eq!(res.rgba, frame);
}

#[test]
fn temporal_neighbor_propagates_clean_background_with_photometric_match() {
    let (w, h) = (32, 32);
    let mut target = solid_frame(w, h, [80, 140, 200, 255]);
    // Paint a bright red occluder box in the center of the target frame.
    for y in 12..20 {
        for x in 12..20 {
            let off = ((y * w + x) * 4) as usize;
            target[off..off + 4].copy_from_slice(&[250, 10, 10, 255]);
        }
    }
    // Neighbor frame is slightly darker globally (+10 bias to compensate) and has no occluder.
    let nb_rgba = solid_frame(w, h, [70, 130, 190, 255]);
    let nb_mask = vec![0.0_f32; (w * h) as usize];
    let neighbors = [TemporalNeighborFrame {
        frame_delta: -1,
        rgba: &nb_rgba,
        mask_alpha: &nb_mask,
    }];
    let cfg = MagicEraseConfig {
        feather_px: 0,
        boxes: vec![MagicEraseBox {
            x: 12.0 / 32.0,
            y: 12.0 / 32.0,
            width: 8.0 / 32.0,
            height: 8.0 / 32.0,
        }],
        ..MagicEraseConfig::default()
    };

    let res = run_temporal_magic_erase_rgba8(w, h, &target, None, &neighbors, &cfg)
        .expect("temporal magic erase");
    assert!(!res.metrics.identity_bypass);
    assert!(res.metrics.temporal_filled_pixels >= 64);
    assert_eq!(res.metrics.spatial_fallback_pixels, 0);
    assert_eq!(res.metrics.neighbors_used, 1);

    let center_off = ((16 * w + 16) * 4) as usize;
    assert!((res.rgba[center_off] as i32 - 80).abs() <= 2);
    assert!((res.rgba[center_off + 1] as i32 - 140).abs() <= 2);
    assert!((res.rgba[center_off + 2] as i32 - 200).abs() <= 2);
}

#[test]
fn scene_cut_neighbor_is_rejected_and_telea_fallback_fills_hole() {
    let (w, h) = (32, 32);
    let mut target = solid_frame(w, h, [30, 60, 90, 255]);
    for y in 14..18 {
        for x in 14..18 {
            let off = ((y * w + x) * 4) as usize;
            target[off..off + 4].copy_from_slice(&[255, 255, 0, 255]);
        }
    }
    // Completely different bright scene neighbor -> must be rejected by scene-cut MAD gate.
    let nb_rgba = solid_frame(w, h, [245, 240, 235, 255]);
    let nb_mask = vec![0.0_f32; (w * h) as usize];
    let neighbors = [TemporalNeighborFrame {
        frame_delta: 1,
        rgba: &nb_rgba,
        mask_alpha: &nb_mask,
    }];
    let cfg = MagicEraseConfig {
        strokes: vec![MagicEraseStroke {
            points: vec![[0.45, 0.50], [0.55, 0.50]],
            radius_norm: 0.08,
            is_eraser: false,
        }],
        ..MagicEraseConfig::default()
    };

    let res = run_temporal_magic_erase_rgba8(w, h, &target, None, &neighbors, &cfg)
        .expect("scene cut fallback");
    assert_eq!(res.metrics.neighbors_rejected_scene_cut, 1);
    assert_eq!(res.metrics.neighbors_used, 0);
    assert!(res.metrics.spatial_fallback_pixels > 0);
    let center_off = ((16 * w + 16) * 4) as usize;
    assert!((res.rgba[center_off] as i32 - 30).abs() <= 4);
}
