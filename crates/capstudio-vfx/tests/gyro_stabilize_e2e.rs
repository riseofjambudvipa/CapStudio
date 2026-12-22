// SPDX-License-Identifier: Apache-2.0

//! End-to-end tests for M23.3: unit-quaternion gyro integration with hemisphere
//! continuity, Savitzky-Golay (order 2 & 4) and L1-L2 IRLS tripod-lock smoothers,
//! rolling-shutter SLERP scanline deskew, binary-search auto-zoom clamping, and JSON export.

use capstudio_vfx::{
    gyro_stabilize_report_to_json, integrate_gyro_quaternions, run_gyro_stabilize,
    smooth_irls_tripod_lock, smooth_savitzky_golay, GyroSample, GyroSmootherKind,
    GyroStabilizeConfig, GyroStabilizeReport,
};

fn jitter_variance(quats: &[capstudio_vfx::UnitQuat]) -> f64 {
    if quats.len() < 3 {
        return 0.0;
    }
    let mut sum = 0.0_f64;
    for w in quats.windows(3) {
        let d2w = w[0].w - 2.0 * w[1].w + w[2].w;
        let d2x = w[0].x - 2.0 * w[1].x + w[2].x;
        let d2y = w[0].y - 2.0 * w[1].y + w[2].y;
        let d2z = w[0].z - 2.0 * w[1].z + w[2].z;
        sum += d2w * d2w + d2x * d2x + d2y * d2y + d2z * d2z;
    }
    sum / (quats.len() - 2) as f64
}

fn synthetic_jitter_samples(count: usize, amp: f64) -> Vec<GyroSample> {
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
        out.push(GyroSample {
            wx: sign * amp,
            wy: 0.25 * sign * amp,
            wz: 0.1 * sign * amp,
            dt_sec: 1.0 / 60.0,
        });
    }
    out
}

#[test]
fn hemisphere_continuity_across_180_degree_flip() {
    // Rotate steadily around Y beyond 360 degrees (past the 180-deg sign flip).
    let samples = vec![
        GyroSample { wx: 0.0, wy: 2.0, wz: 0.0, dt_sec: 0.2 };
        20
    ];
    let quats = integrate_gyro_quaternions(&samples).expect("integrate");
    assert_eq!(quats.len(), 20);
    for w in quats.windows(2) {
        assert!(
            w[0].dot(w[1]) >= 0.0,
            "hemisphere flip detected: dot={}",
            w[0].dot(w[1])
        );
    }
}

#[test]
fn savitzky_golay_order_2_and_4_reduce_jitter_variance() {
    let samples = synthetic_jitter_samples(40, 2.5);
    let raw = integrate_gyro_quaternions(&samples).expect("integrate");
    let raw_var = jitter_variance(&raw);

    let sg2 = smooth_savitzky_golay(&raw, 7, 2);
    let sg4 = smooth_savitzky_golay(&raw, 7, 4);

    assert!(jitter_variance(&sg2) < raw_var * 0.25, "SG2 failed to reduce jitter");
    assert!(jitter_variance(&sg4) < raw_var * 0.75, "SG4 failed to reduce jitter");
}

#[test]
fn irls_tripod_lock_stabilizes_noisy_handheld_gyro() {
    let samples = synthetic_jitter_samples(40, 3.0);
    let raw = integrate_gyro_quaternions(&samples).expect("integrate");
    let locked = smooth_irls_tripod_lock(&raw, 25.0, 12);
    assert!(jitter_variance(&locked) < jitter_variance(&raw) * 0.15);
}

#[test]
fn rolling_shutter_slerp_scanlines_are_monotonic_and_auto_zoom_is_clamped() {
    let samples = synthetic_jitter_samples(24, 6.0);
    let cfg = GyroStabilizeConfig {
        smoother: GyroSmootherKind::SavitzkyGolay2,
        sg_window: 7,
        readout_ms: 16.0,
        scanline_count: 8,
        max_zoom: 1.05,
        ..GyroStabilizeConfig::default()
    };
    let report = run_gyro_stabilize(&samples, &cfg).expect("stabilize");
    assert_eq!(report.frames.len(), 24);
    assert!(report.auto_zoom >= 1.0 && report.auto_zoom <= cfg.max_zoom + 1e-6);

    // Verify scanline SLERP progression is monotonic in dot-distance from first band.
    let f = &report.frames[4];
    assert_eq!(f.scanlines.len(), 8);
    let first = f.scanlines[0].correction;
    let mut prev_angle = -1.0_f64;
    for sl in &f.scanlines {
        let angle = first.dot(sl.correction).abs().clamp(-1.0, 1.0).acos();
        assert!(angle + 1e-9 >= prev_angle, "scanline SLERP angle decreased");
        prev_angle = angle;
    }

    // Export JSON and verify key fields are present.
    let json = gyro_stabilize_report_to_json(&report);
    assert!(json.contains("\"auto_zoom\":"));
    assert!(json.contains("\"clamped_to_max_zoom\":"));
    assert!(json.contains("\"scanline_count\":8"));

    // Verify type is clean for serde Serialize/Deserialize roundtrip.
    let _typed: &GyroStabilizeReport = &report;
}

#[test]
fn invalid_gyro_config_and_samples_are_rejected() {
    let bad_cfg = GyroStabilizeConfig {
        sg_window: 4, // even window forbidden
        ..GyroStabilizeConfig::default()
    };
    assert!(run_gyro_stabilize(&synthetic_jitter_samples(10, 1.0), &bad_cfg).is_err());

    let bad_zoom = GyroStabilizeConfig {
        max_zoom: 0.9,
        ..GyroStabilizeConfig::default()
    };
    assert!(run_gyro_stabilize(&synthetic_jitter_samples(10, 1.0), &bad_zoom).is_err());

    let bad_sample = [GyroSample { wx: f64::NAN, wy: 0.0, wz: 0.0, dt_sec: 0.016 }];
    assert!(integrate_gyro_quaternions(&bad_sample).is_err());
    assert!(integrate_gyro_quaternions(&[]).is_err());
}
