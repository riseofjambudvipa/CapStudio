// SPDX-License-Identifier: Apache-2.0

use capstudio_vfx::{
    detect_scene_cuts_luma_rgba8, SceneCutConfig, SceneCutKind, VfxError,
};

fn solid_rgba8(w: u32, h: u32, r: u8, g: u8, b: u8) -> Vec<u8> {
    let px_count = (w as usize) * (h as usize);
    let mut buf = Vec::with_capacity(px_count * 4);
    for _ in 0..px_count {
        buf.extend_from_slice(&[r, g, b, 255]);
    }
    buf
}

fn vertical_stripe_rgba8(w: u32, h: u32, bg: u8, fg: u8, stripe_x0: u32, stripe_x1: u32) -> Vec<u8> {
    let mut buf = Vec::with_capacity((w as usize) * (h as usize) * 4);
    for _y in 0..h {
        for x in 0..w {
            let v = if x >= stripe_x0 && x < stripe_x1 { fg } else { bg };
            buf.extend_from_slice(&[v, v, v, 255]);
        }
    }
    buf
}

#[test]
fn detects_exact_hard_cuts_across_multi_shot_sequence() {
    let (w, h) = (32, 32);
    let shot_a = vertical_stripe_rgba8(w, h, 20, 40, 4, 10);
    let shot_b = solid_rgba8(w, h, 230, 230, 230);
    let shot_c = vertical_stripe_rgba8(w, h, 15, 220, 18, 28);

    // Frames 0..10: shot_a, 10..25: shot_b, 25..40: shot_c.
    let mut frames: Vec<&[u8]> = Vec::new();
    for _ in 0..10 {
        frames.push(&shot_a);
    }
    for _ in 10..25 {
        frames.push(&shot_b);
    }
    for _ in 25..40 {
        frames.push(&shot_c);
    }

    let cfg = SceneCutConfig {
        min_shot_frames: 8,
        ..SceneCutConfig::default()
    };
    let events = detect_scene_cuts_luma_rgba8(&frames, w, h, &cfg).expect("detection ok");

    let hard_cuts: Vec<u32> = events
        .iter()
        .filter(|e| e.kind == SceneCutKind::HardCut)
        .map(|e| e.frame_index)
        .collect();
    assert_eq!(hard_cuts, vec![10, 25]);
    assert!(events.iter().all(|e| e.confidence > 0.0 && e.confidence <= 1.0));
}

#[test]
fn suppresses_one_frame_white_camera_flash() {
    let (w, h) = (32, 32);
    let shot_a = vertical_stripe_rgba8(w, h, 30, 110, 8, 16);
    let flash = solid_rgba8(w, h, 255, 255, 255);

    let mut frames: Vec<&[u8]> = vec![&shot_a; 16];
    frames[8] = &flash;

    let cfg = SceneCutConfig::default();
    let events = detect_scene_cuts_luma_rgba8(&frames, w, h, &cfg).expect("detection ok");

    let hard_cuts: Vec<_> = events
        .iter()
        .filter(|e| e.kind == SceneCutKind::HardCut)
        .collect();
    assert!(hard_cuts.is_empty(), "flash must not trigger a hard cut: {events:?}");

    let ignored: Vec<_> = events
        .iter()
        .filter(|e| e.kind == SceneCutKind::FlashIgnored)
        .collect();
    assert_eq!(ignored.len(), 1);
    assert_eq!(ignored[0].frame_index, 8);
}

#[test]
fn detects_gradual_fade_without_false_hard_cut() {
    let (w, h) = (32, 32);
    let shot_a: Vec<u8> = (0..(w * h))
        .flat_map(|idx| {
            let x = idx % w;
            let v = ((x * 200) / w) as u8;
            [v, v, v, 255]
        })
        .collect();
    let shot_b: Vec<u8> = (0..(w * h))
        .flat_map(|idx| {
            let x = idx % w;
            let v = (40 + (x * 200) / w).min(255) as u8;
            [v, v, v, 255]
        })
        .collect();

    let owned: Vec<Vec<u8>> = (0..20)
        .map(|i| {
            let t = i as f32 / 19.0;
            shot_a
                .as_chunks::<4>()
                .0
                .iter()
                .zip(shot_b.as_chunks::<4>().0)
                .flat_map(|(a, b)| {
                    let v = ((1.0 - t) * f32::from(a[0]) + t * f32::from(b[0])) as u8;
                    [v, v, v, 255]
                })
                .collect()
        })
        .collect();
    let frames: Vec<&[u8]> = owned.iter().map(Vec::as_slice).collect();

    let cfg = SceneCutConfig {
        histogram_bins: 16,
        chi_square_threshold: 0.45,
        edge_change_threshold: 0.5,
        min_shot_frames: 6,
        flash_suppress_window: 2,
    };
    let events = detect_scene_cuts_luma_rgba8(&frames, w, h, &cfg).expect("detection ok");

    assert!(
        events.iter().all(|e| e.kind != SceneCutKind::HardCut),
        "smooth fade should not emit HardCut: {events:?}"
    );
    assert!(
        events.iter().any(|e| e.kind == SceneCutKind::GradualTransition),
        "expected GradualTransition event during smooth fade"
    );
}

#[test]
fn fails_closed_on_invalid_dimensions_buffers_and_nan_thresholds() {
    let valid_frame = solid_rgba8(8, 8, 100, 100, 100);
    let short_frame = vec![0_u8; 12];
    let cfg = SceneCutConfig::default();

    assert!(matches!(
        detect_scene_cuts_luma_rgba8(&[&valid_frame], 0, 8, &cfg),
        Err(VfxError::InvalidConfig { .. })
    ));
    assert!(matches!(
        detect_scene_cuts_luma_rgba8(&[&valid_frame, &short_frame], 8, 8, &cfg),
        Err(VfxError::InvalidConfig { .. })
    ));
    assert!(matches!(
        detect_scene_cuts_luma_rgba8(
            &[&valid_frame, &valid_frame],
            8,
            8,
            &SceneCutConfig {
                chi_square_threshold: f32::NAN,
                ..cfg
            }
        ),
        Err(VfxError::InvalidConfig { .. })
    ));
    assert!(matches!(
        detect_scene_cuts_luma_rgba8(
            &[&valid_frame, &valid_frame],
            8,
            8,
            &SceneCutConfig {
                edge_change_threshold: f32::INFINITY,
                ..cfg
            }
        ),
        Err(VfxError::InvalidConfig { .. })
    ));
    assert!(matches!(
        detect_scene_cuts_luma_rgba8(
            &[&valid_frame, &valid_frame],
            8,
            8,
            &SceneCutConfig {
                histogram_bins: 2,
                ..cfg
            }
        ),
        Err(VfxError::InvalidConfig { .. })
    ));
}
