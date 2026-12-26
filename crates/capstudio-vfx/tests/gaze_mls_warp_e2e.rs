// SPDX-License-Identifier: Apache-2.0

use capstudio_vfx::{
    EyeLandmarkRoi, GazeMlsConfig, GazePoint2D, apply_gaze_mls_warp_rgba8,
};

fn sample_eye_roi() -> EyeLandmarkRoi {
    EyeLandmarkRoi {
        inner_corner: GazePoint2D { x: 16.0, y: 24.0 },
        outer_corner: GazePoint2D { x: 48.0, y: 24.0 },
        iris_center: GazePoint2D { x: 32.0, y: 24.0 },
        iris_radius_px: 5.0,
        openness: 0.75,
    }
}

fn synthetic_eye_frame(w: u32, h: u32) -> Vec<u8> {
    let mut buf = vec![210_u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let idx = ((y * w + x) * 4) as usize;
            let dx = x as f64 - 32.0;
            let dy = y as f64 - 24.0;
            if dx * dx + dy * dy <= 25.0 {
                buf[idx] = 25;
                buf[idx + 1] = 35;
                buf[idx + 2] = 60;
            }
            buf[idx + 3] = 255;
        }
    }
    buf
}

#[test]
fn blink_and_head_yaw_trigger_exact_zero_lsb_bypass() {
    let frame = synthetic_eye_frame(64, 48);
    let mut blinking = sample_eye_roi();
    blinking.openness = 0.10;
    let cfg = GazeMlsConfig {
        target_shift_x_px: 4.0,
        target_shift_y_px: -2.0,
        strength: 0.85,
        ..GazeMlsConfig::default()
    };
    let (out_blink, rep_blink) =
        apply_gaze_mls_warp_rgba8(&frame, 64, 48, &blinking, &cfg).expect("blink ok");
    assert!(rep_blink.bypassed);
    assert_eq!(out_blink, frame);

    let yaw_cfg = GazeMlsConfig {
        head_yaw_deg: 32.0,
        ..cfg
    };
    let (out_yaw, rep_yaw) =
        apply_gaze_mls_warp_rgba8(&frame, 64, 48, &sample_eye_roi(), &yaw_cfg).expect("yaw ok");
    assert!(rep_yaw.bypassed);
    assert_eq!(out_yaw, frame);
}

#[test]
fn mls_gaze_warp_preserves_exterior_zero_lsb_and_positive_jacobian() {
    let frame = synthetic_eye_frame(64, 48);
    let roi = sample_eye_roi();
    let cfg = GazeMlsConfig {
        target_shift_x_px: 20.0, // Deliberately large to verify 0.20x inter-canthal clamp + Jacobian guard.
        target_shift_y_px: 0.0,
        strength: 1.0,
        ..GazeMlsConfig::default()
    };
    let (out, rep) = apply_gaze_mls_warp_rgba8(&frame, 64, 48, &roi, &cfg).expect("warp ok");
    assert!(!rep.bypassed);
    assert!(rep.modified_roi_pixels > 50);
    assert!(rep.applied_shift_px[0].abs() <= 32.0 * 0.20 + 1e-6);
    assert!(rep.min_observed_jacobian >= cfg.min_jacobian - 1e-6);
    // Exterior corner pixel (0,0) and (63,47) must be 0-LSB unchanged.
    assert_eq!(&out[0..4], &frame[0..4]);
    let last = frame.len() - 4;
    assert_eq!(&out[last..], &frame[last..]);
    assert_ne!(out, frame);
}

#[test]
fn invalid_gaze_configs_fail_closed() {
    let frame = synthetic_eye_frame(64, 48);
    let bad = GazeMlsConfig {
        strength: 1.5,
        ..GazeMlsConfig::default()
    };
    assert!(apply_gaze_mls_warp_rgba8(&frame, 64, 48, &sample_eye_roi(), &bad).is_err());
}
