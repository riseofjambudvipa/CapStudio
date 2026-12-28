// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for Milestone 39.1 film halation, Brown-Conrady optics, and PCG grain.

use capstudio_shaders::{
    apply_film_halation_optics_rgba8, check_brown_conrady_monotonic,
    validate_film_halation_optics_wgsl, FilmHalationOpticsConfig, FILM_HALATION_OPTICS_WGSL,
};

#[test]
fn wgsl_parses_and_validates_cleanly_in_naga() {
    assert!(!FILM_HALATION_OPTICS_WGSL.is_empty());
    validate_film_halation_optics_wgsl().expect("film_halation_optics WGSL must validate");
}

#[test]
fn bypass_and_noop_return_bit_exact_rgba8() {
    let width = 16_u32;
    let height = 12_u32;
    let src: Vec<u8> = (0..(width * height * 4) as usize)
        .map(|i| ((i * 29 + 7) % 256) as u8)
        .collect();

    let bypass_cfg = FilmHalationOpticsConfig {
        halation_strength: 0.9,
        grain_amp: 0.1,
        k1: 0.12,
        bypass: true,
        ..FilmHalationOpticsConfig::default()
    };
    let out_bypass =
        apply_film_halation_optics_rgba8(&src, width, height, &bypass_cfg).expect("bypass");
    assert_eq!(out_bypass, src, "bypass must be bit-exact 0-LSB");

    let noop_cfg = FilmHalationOpticsConfig::default();
    let out_noop = apply_film_halation_optics_rgba8(&src, width, height, &noop_cfg).expect("noop");
    assert_eq!(out_noop, src, "all-zero config must be bit-exact 0-LSB");
}

#[test]
fn red_channel_halation_dominates_around_bright_impulse() {
    let width = 17_u32;
    let height = 17_u32;
    let mut src = vec![0_u8; (width * height * 4) as usize];
    for i in 0..(width * height) as usize {
        src[i * 4 + 3] = 255;
    }
    // Bright white impulse at center.
    let cx = 8_usize;
    let cy = 8_usize;
    let center = (cy * width as usize + cx) * 4;
    src[center] = 255;
    src[center + 1] = 255;
    src[center + 2] = 255;

    let cfg = FilmHalationOpticsConfig {
        halation_threshold: 0.5,
        halation_strength: 1.5,
        halation_max_excess: 1.0,
        ..FilmHalationOpticsConfig::default()
    };
    let out = apply_film_halation_optics_rgba8(&src, width, height, &cfg).expect("halation");

    // Neighbor pixel offset by 2px receives pure scattered halation (original was 0,0,0).
    let neighbor = (cy * width as usize + (cx + 2)) * 4;
    let r = out[neighbor];
    let g = out[neighbor + 1];
    let b = out[neighbor + 2];
    assert!(
        r > g && g > b && r > 0,
        "expected red-dominant halation scatter, got RGB=({r}, {g}, {b})"
    );
}

#[test]
fn brown_conrady_rejects_non_monotonic_negative_k1() {
    let max_r = std::f32::consts::FRAC_1_SQRT_2;
    assert!(!check_brown_conrady_monotonic(-2.0, 0.0, 0.0, max_r));
    assert!(check_brown_conrady_monotonic(0.1, 0.02, 0.0, max_r));

    let src = vec![128_u8; 8 * 8 * 4];
    let bad_cfg = FilmHalationOpticsConfig {
        k1: -2.0,
        ..FilmHalationOpticsConfig::default()
    };
    let res = apply_film_halation_optics_rgba8(&src, 8, 8, &bad_cfg);
    assert!(res.is_err(), "non-monotonic k1=-2.0 must fail closed");
}

#[test]
fn pcg_grain_is_deterministic_for_same_seed_and_changes_with_seed() {
    let width = 16_u32;
    let height = 16_u32;
    let mut src = vec![0_u8; (width * height * 4) as usize];
    for i in 0..(width * height) as usize {
        src[i * 4] = 128;
        src[i * 4 + 1] = 128;
        src[i * 4 + 2] = 128;
        src[i * 4 + 3] = 255;
    }

    let cfg_a = FilmHalationOpticsConfig {
        grain_amp: 0.05,
        frame_seed: 42,
        ..FilmHalationOpticsConfig::default()
    };
    let out_a1 = apply_film_halation_optics_rgba8(&src, width, height, &cfg_a).expect("grain a1");
    let out_a2 = apply_film_halation_optics_rgba8(&src, width, height, &cfg_a).expect("grain a2");
    assert_eq!(out_a1, out_a2, "PCG grain must be bit-for-bit repeatable");
    assert_ne!(out_a1, src, "non-zero grain must modify pixels");

    let cfg_b = FilmHalationOpticsConfig {
        frame_seed: 43,
        ..cfg_a
    };
    let out_b = apply_film_halation_optics_rgba8(&src, width, height, &cfg_b).expect("grain b");
    assert_ne!(out_a1, out_b, "different seeds must produce distinct grain");
}
