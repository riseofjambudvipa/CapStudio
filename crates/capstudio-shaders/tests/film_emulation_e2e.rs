// SPDX-License-Identifier: Apache-2.0

use capstudio_shaders::{
    FILM_EMULATION_WGSL, FilmEmulationUniforms, ShaderError, ShaderId, ShaderRegistry,
    apply_film_emulation_rgba8, validate_film_emulation_wgsl,
};

fn zero_effects() -> FilmEmulationUniforms {
    FilmEmulationUniforms {
        halation_threshold: 0.75,
        halation_intensity: 0.0,
        halation_radius_px: 0.0,
        grain_amount: 0.0,
        grain_size: 1.0,
        grain_seed: 42,
        vignette_strength: 0.0,
        vignette_roundness: 1.0,
        vignette_feather: 0.5,
        chromatic_aberration_px: 0.0,
    }
}

fn solid_rgba8(width: usize, height: usize, r: u8, g: u8, b: u8, a: u8) -> Vec<u8> {
    let mut buf = Vec::with_capacity(width * height * 4);
    for _ in 0..(width * height) {
        buf.extend_from_slice(&[r, g, b, a]);
    }
    buf
}

fn pixel(buf: &[u8], width: usize, x: usize, y: usize) -> [u8; 4] {
    let i = (y * width + x) * 4;
    [buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]
}

#[test]
fn wgsl_validates_in_naga_and_is_registered() {
    validate_film_emulation_wgsl().expect("film_emulation WGSL should validate cleanly in naga");
    assert!(FILM_EMULATION_WGSL.contains("@workgroup_size(8, 8, 1)"));

    let registry = ShaderRegistry::build_and_validate().expect("registry validation");
    let desc = registry
        .get(ShaderId::FilmEmulation)
        .expect("FilmEmulation registered");
    assert_eq!(desc.entry_point, "main");
    assert_eq!(desc.workgroup_size, [8, 8, 1]);
    assert_eq!(desc.wgsl_source, FILM_EMULATION_WGSL);

    let by_name = registry
        .get_by_name("film_emulation")
        .expect("lookup by name");
    assert_eq!(by_name.id, ShaderId::FilmEmulation);
}

#[test]
fn neutral_uniforms_preserve_image_and_alpha() {
    let (w, h) = (16, 12);
    let mut src = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            src.extend_from_slice(&[(x * 15) as u8, (y * 20) as u8, 128, 210]);
        }
    }
    let out = apply_film_emulation_rgba8(w as u32, h as u32, &src, &zero_effects())
        .expect("neutral pass");
    assert_eq!(out, src);
}

#[test]
fn grain_is_deterministic_per_seed_and_varies_across_seeds() {
    let (w, h) = (32, 32);
    let src = solid_rgba8(w, h, 128, 128, 128, 255);
    let u1 = FilmEmulationUniforms {
        grain_amount: 0.15,
        grain_size: 2.0,
        grain_seed: 9001,
        ..zero_effects()
    };
    let u2 = FilmEmulationUniforms {
        grain_seed: 9002,
        ..u1
    };

    let out_a = apply_film_emulation_rgba8(w as u32, h as u32, &src, &u1).expect("run 1");
    let out_b = apply_film_emulation_rgba8(w as u32, h as u32, &src, &u1).expect("run 2");
    let out_c = apply_film_emulation_rgba8(w as u32, h as u32, &src, &u2).expect("run 3");

    assert_eq!(out_a, out_b, "same seed must be bit-for-bit deterministic");
    assert_ne!(out_a, src, "grain must modify midtone pixels");
    assert_ne!(out_a, out_c, "different seeds must produce different grain");

    // 2x2 grain cell size: adjacent pixels inside the same cell share the same value.
    assert_eq!(pixel(&out_a, w, 0, 0), pixel(&out_a, w, 1, 0));
    assert_eq!(pixel(&out_a, w, 0, 0), pixel(&out_a, w, 0, 1));
    assert_eq!(pixel(&out_a, w, 0, 0), pixel(&out_a, w, 1, 1));
}

#[test]
fn halation_adds_red_biased_glow_around_bright_highlights() {
    let (w, h) = (17, 17);
    let mut src = solid_rgba8(w, h, 20, 20, 20, 255);
    // Place a bright white highlight at center (8, 8).
    let c_idx = (8 * w + 8) * 4;
    src[c_idx..c_idx + 4].copy_from_slice(&[255, 255, 255, 255]);

    let uniforms = FilmEmulationUniforms {
        halation_threshold: 0.7,
        halation_intensity: 1.5,
        halation_radius_px: 2.0,
        ..zero_effects()
    };
    let out = apply_film_emulation_rgba8(w as u32, h as u32, &src, &uniforms).expect("halation");

    // Pixel 2px to the right of highlight receives red-biased halation bleed.
    let halo = pixel(&out, w, 10, 8);
    assert!(halo[0] > 20, "expected red boost from halation, got {halo:?}");
    assert!(halo[0] > halo[1], "red should exceed green in halation tint");
    assert!(halo[1] > halo[2], "green should exceed blue in halation tint");

    // Far corner outside radius stays untouched.
    assert_eq!(pixel(&out, w, 0, 0), [20, 20, 20, 255]);
}

#[test]
fn vignette_darkens_corners_while_preserving_center() {
    let (w, h) = (32, 32);
    let src = solid_rgba8(w, h, 200, 200, 200, 255);
    let uniforms = FilmEmulationUniforms {
        vignette_strength: 0.6,
        vignette_roundness: 1.0,
        vignette_feather: 0.5,
        ..zero_effects()
    };
    let out = apply_film_emulation_rgba8(w as u32, h as u32, &src, &uniforms).expect("vignette");

    let center = pixel(&out, w, w / 2, h / 2);
    let corner = pixel(&out, w, 0, 0);
    assert_eq!(center, [200, 200, 200, 255]);
    assert!(
        corner[0] < 100 && corner[1] < 100 && corner[2] < 100,
        "corner should be strongly darkened, got {corner:?}"
    );
    assert_eq!(corner[3], 255, "alpha must remain unchanged");
}

#[test]
fn radial_chromatic_aberration_shifts_red_and_blue_channels_near_edges() {
    let (w, h) = (32, 32);
    // Horizontal ramp in all channels: x-coordinate directly encodes intensity.
    let mut src = Vec::with_capacity(w * h * 4);
    for _y in 0..h {
        for x in 0..w {
            let v = (x * 8).min(255) as u8;
            src.extend_from_slice(&[v, v, v, 255]);
        }
    }
    let uniforms = FilmEmulationUniforms {
        chromatic_aberration_px: 3.0,
        ..zero_effects()
    };
    let out = apply_film_emulation_rgba8(w as u32, h as u32, &src, &uniforms).expect("ca pass");

    // Near right edge (dx > 0): red samples further right (brighter), blue samples further left (darker).
    let right = pixel(&out, w, 26, h / 2);
    assert!(
        right[0] > right[1] && right[1] > right[2],
        "expected R > G > B on positive-dx ramp, got {right:?}"
    );

    // Near left edge (dx < 0): red samples further left (darker), blue samples further right (brighter).
    let left = pixel(&out, w, 5, h / 2);
    assert!(
        left[2] > left[1] && left[1] > left[0],
        "expected B > G > R on negative-dx ramp, got {left:?}"
    );
}

#[test]
fn rejects_nan_out_of_range_zero_dim_and_bad_buffer_lengths() {
    let valid_buf = solid_rgba8(4, 4, 128, 128, 128, 255);

    let nan_uniform = FilmEmulationUniforms {
        halation_threshold: f32::NAN,
        ..zero_effects()
    };
    assert!(matches!(
        apply_film_emulation_rgba8(4, 4, &valid_buf, &nan_uniform),
        Err(ShaderError::InvalidUniform {
            field: "halation_threshold",
            ..
        })
    ));

    let inf_uniform = FilmEmulationUniforms {
        grain_amount: f32::INFINITY,
        ..zero_effects()
    };
    assert!(matches!(
        apply_film_emulation_rgba8(4, 4, &valid_buf, &inf_uniform),
        Err(ShaderError::InvalidUniform {
            field: "grain_amount",
            ..
        })
    ));

    let oor_ca = FilmEmulationUniforms {
        chromatic_aberration_px: 99.0,
        ..zero_effects()
    };
    assert!(matches!(
        apply_film_emulation_rgba8(4, 4, &valid_buf, &oor_ca),
        Err(ShaderError::InvalidUniform {
            field: "chromatic_aberration_px",
            ..
        })
    ));

    assert!(matches!(
        apply_film_emulation_rgba8(0, 4, &[], &zero_effects()),
        Err(ShaderError::InvalidBuffer { .. })
    ));
    assert!(matches!(
        apply_film_emulation_rgba8(4, 0, &[], &zero_effects()),
        Err(ShaderError::InvalidBuffer { .. })
    ));
    assert!(matches!(
        apply_film_emulation_rgba8(4, 4, &valid_buf[..12], &zero_effects()),
        Err(ShaderError::InvalidBuffer { .. })
    ));
}
