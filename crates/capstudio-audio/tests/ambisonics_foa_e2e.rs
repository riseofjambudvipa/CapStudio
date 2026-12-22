// SPDX-License-Identifier: Apache-2.0

use std::f32::consts::TAU;

use capstudio_audio::{
    AudioError, FOA_CHANNEL_COUNT, FoaBuffer, FoaRotationDeg, FoaSourceConfig, MAX_FOA_FRAMES,
    decode_foa_to_stereo_binaural, encode_mono_to_foa_ambix, rotate_foa_so3,
};

fn sine_mono(sample_rate: u32, frames: usize, freq_hz: f32, amp: f32) -> Vec<f32> {
    (0..frames)
        .map(|n| (TAU * freq_hz * n as f32 / sample_rate as f32).sin() * amp)
        .collect()
}

fn rms_f64(samples: &[f32]) -> f64 {
    let sum_sq: f64 = samples.iter().map(|&s| (s as f64) * (s as f64)).sum();
    (sum_sq / samples.len() as f64).sqrt()
}

fn src(azimuth_deg: f32, elevation_deg: f32, distance_m: f32) -> FoaSourceConfig {
    FoaSourceConfig { azimuth_deg, elevation_deg, distance_m, sample_rate: 48_000 }
}

#[test]
fn ambix_acn_sn3d_encoding_gains_match_front_left_right_up() {
    assert_eq!(FOA_CHANNEL_COUNT, 4);
    let mono = [0.5_f32, -0.5, 1.0];

    let front = encode_mono_to_foa_ambix(&mono, &src(0.0, 0.0, 1.0)).expect("encode front");
    assert!((front.w[2] - 1.0).abs() < 1e-6);
    assert!(front.y[2].abs() < 1e-6);
    assert!(front.z[2].abs() < 1e-6);
    assert!((front.x[2] - 1.0).abs() < 1e-6);

    let left = encode_mono_to_foa_ambix(&mono, &src(90.0, 0.0, 1.0)).expect("encode left");
    assert!((left.w[2] - 1.0).abs() < 1e-6);
    assert!((left.y[2] - 1.0).abs() < 1e-6);
    assert!(left.z[2].abs() < 1e-6);
    assert!(left.x[2].abs() < 1e-6);

    let right = encode_mono_to_foa_ambix(&mono, &src(-90.0, 0.0, 1.0)).expect("encode right");
    assert!((right.w[2] - 1.0).abs() < 1e-6);
    assert!((right.y[2] + 1.0).abs() < 1e-6);
    assert!(right.z[2].abs() < 1e-6);
    assert!(right.x[2].abs() < 1e-6);

    let up = encode_mono_to_foa_ambix(&mono, &src(0.0, 90.0, 2.0)).expect("encode up at 2m");
    assert!((up.w[2] - 0.5).abs() < 1e-6);
    assert!(up.y[2].abs() < 1e-6);
    assert!((up.z[2] - 0.5).abs() < 1e-6);
    assert!(up.x[2].abs() < 1e-6);
}

#[test]
fn so3_rotation_preserves_energy_and_w_channel_across_angles() {
    let mono = sine_mono(48_000, 1_024, 440.0, 0.7);
    let encoded = encode_mono_to_foa_ambix(&mono, &src(25.0, 15.0, 1.5)).expect("encode source");
    let e0 = encoded.total_energy();

    let rotations = [
        FoaRotationDeg { yaw_deg: 90.0, pitch_deg: 0.0, roll_deg: 0.0 },
        FoaRotationDeg { yaw_deg: 180.0, pitch_deg: 0.0, roll_deg: 0.0 },
        FoaRotationDeg { yaw_deg: 37.5, pitch_deg: -23.25, roll_deg: 61.75 },
    ];

    for rot in rotations {
        let rotated = rotate_foa_so3(&encoded, &rot).expect("rotate FOA");
        assert_eq!(rotated.w, encoded.w, "W channel must remain invariant");
        let e1 = rotated.total_energy();
        let rel_err = (e1 - e0).abs() / e0.max(1e-12);
        assert!(rel_err < 1e-5, "SO(3) energy drift too large for {rot:?}: rel_err={rel_err}");
    }

    // Front rotated by +90° yaw should map +X to +Y.
    let front = encode_mono_to_foa_ambix(&[1.0_f32], &FoaSourceConfig::default()).expect("front");
    let left_rot = rotate_foa_so3(
        &front,
        &FoaRotationDeg { yaw_deg: 90.0, pitch_deg: 0.0, roll_deg: 0.0 },
    )
    .expect("yaw 90");
    assert!(left_rot.x[0].abs() < 1e-6);
    assert!((left_rot.y[0] - 1.0).abs() < 1e-6);
    assert!(left_rot.z[0].abs() < 1e-6);
}

#[test]
fn binaural_decoder_shows_left_right_dominance_and_stays_clamped() {
    let mono = sine_mono(48_000, 2_048, 1_000.0, 0.8);

    let left_foa = encode_mono_to_foa_ambix(&mono, &src(90.0, 0.0, 1.0)).expect("encode left");
    let left_out = decode_foa_to_stereo_binaural(&left_foa).expect("decode left");
    assert!(rms_f64(&left_out.left) > rms_f64(&left_out.right) * 3.0);
    assert!(left_out.peak_abs <= 1.0);
    assert!(left_out.energy_before > 0.0 && left_out.energy_after > 0.0);

    let right_foa = encode_mono_to_foa_ambix(&mono, &src(-90.0, 0.0, 1.0)).expect("encode right");
    let right_out = decode_foa_to_stereo_binaural(&right_foa).expect("decode right");
    assert!(rms_f64(&right_out.right) > rms_f64(&right_out.left) * 3.0);
    assert!(right_out.peak_abs <= 1.0);

    let hot = encode_mono_to_foa_ambix(&[5.0_f32; 64], &FoaSourceConfig::default()).expect("hot");
    let hot_out = decode_foa_to_stereo_binaural(&hot).expect("decode hot");
    assert!(hot_out.peak_abs <= 1.0);
    assert!(
        hot_out
            .left
            .iter()
            .chain(hot_out.right.iter())
            .all(|s| s.is_finite() && (-1.0..=1.0).contains(s))
    );
}

#[test]
fn fail_closed_validation_rejects_invalid_inputs() {
    assert!(matches!(
        encode_mono_to_foa_ambix(&[], &FoaSourceConfig::default()),
        Err(AudioError::InvalidBufferLayout(_))
    ));
    assert!(matches!(
        encode_mono_to_foa_ambix(&[0.1], &FoaSourceConfig { sample_rate: 4_000, ..FoaSourceConfig::default() }),
        Err(AudioError::InvalidSampleRate(4_000))
    ));
    assert!(matches!(
        encode_mono_to_foa_ambix(&[f32::NAN], &FoaSourceConfig::default()),
        Err(AudioError::InvalidArgument(_))
    ));
    assert!(matches!(
        encode_mono_to_foa_ambix(&[0.1], &src(0.0, 0.0, 0.0)),
        Err(AudioError::InvalidArgument(_))
    ));
    assert!(matches!(
        encode_mono_to_foa_ambix(&[0.1], &src(f32::INFINITY, 0.0, 1.0)),
        Err(AudioError::InvalidArgument(_))
    ));

    let mismatched = FoaBuffer {
        w: vec![0.0; 4],
        y: vec![0.0; 3],
        z: vec![0.0; 4],
        x: vec![0.0; 4],
        sample_rate: 48_000,
    };
    assert!(matches!(decode_foa_to_stereo_binaural(&mismatched), Err(AudioError::InvalidBufferLayout(_))));

    let valid = FoaBuffer {
        w: vec![0.0; 4],
        y: vec![0.0; 4],
        z: vec![0.0; 4],
        x: vec![0.0; 4],
        sample_rate: 48_000,
    };
    assert!(matches!(
        rotate_foa_so3(&valid, &FoaRotationDeg { yaw_deg: f32::NAN, pitch_deg: 0.0, roll_deg: 0.0 }),
        Err(AudioError::InvalidArgument(_))
    ));

    let too_long = vec![0.0_f32; MAX_FOA_FRAMES + 1];
    assert!(matches!(
        encode_mono_to_foa_ambix(&too_long, &FoaSourceConfig::default()),
        Err(AudioError::InvalidBufferLayout(_))
    ));
}
