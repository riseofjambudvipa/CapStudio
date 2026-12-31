// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_vfx::{MagicEraseStroke, rasterize_magic_erase_mask};

#[test]
fn rasterize_magic_erase_mask_rejects_empty_stroke_and_accepts_valid_stroke() {
    // Negative: empty stroke points must return Err instead of panicking on index 0.
    let empty_stroke = MagicEraseStroke {
        points: Vec::new(),
        radius_norm: 0.05,
        is_eraser: false,
    };
    let err = rasterize_magic_erase_mask(32, 32, None, &[empty_stroke], &[]);
    assert!(err.is_err(), "empty stroke must fail validation cleanly");

    // Negative: non-finite coordinates must fail cleanly.
    let nan_stroke = MagicEraseStroke {
        points: vec![[f32::NAN, 0.5]],
        radius_norm: 0.05,
        is_eraser: false,
    };
    assert!(rasterize_magic_erase_mask(32, 32, None, &[nan_stroke], &[]).is_err());

    // Positive: valid stroke rasterizes non-empty alpha mask.
    let valid_stroke = MagicEraseStroke {
        points: vec![[0.25, 0.25], [0.75, 0.75]],
        radius_norm: 0.08,
        is_eraser: false,
    };
    let mask = rasterize_magic_erase_mask(32, 32, None, &[valid_stroke], &[])
        .expect("valid stroke should rasterize");
    assert_eq!(mask.len(), 32 * 32);
    assert!(mask.iter().any(|&v| v > 0.5));
}
