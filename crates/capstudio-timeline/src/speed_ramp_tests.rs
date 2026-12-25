// SPDX-License-Identifier: Apache-2.0

use super::*;

#[test]
fn all_forward_presets_preserve_exact_rational_duration_and_bounds() {
    let dur = RationalTime::new(9000, 30).unwrap_or(RationalTime::ZERO);
    for preset in SpeedRampPreset::all() {
        let engine = SpeedRampEngine::from_preset(preset, dur, ShutterBlurConfig::default());
        assert!(engine.is_ok());
        if let Ok(eng) = engine {
            let samples = eng.sample_curve(33);
            assert!(samples.is_ok());
            if let Ok(list) = samples {
                assert_eq!(list[0].source_time.num(), 0);
                for s in &list {
                    assert!((MIN_RAMP_SPEED..=MAX_RAMP_SPEED).contains(&s.instantaneous_speed));
                    assert!(s.blur_radius_px >= 0.0);
                }
                if preset != SpeedRampPreset::Boomerang {
                    assert_eq!(list[list.len() - 1].source_time.num(), dur.num());
                    for w in list.windows(2) {
                        assert!(w[1].source_time.num() >= w[0].source_time.num());
                    }
                } else {
                    assert_eq!(list[16].source_time.num(), dur.num());
                    assert_eq!(list[32].source_time.num(), 0);
                    assert!(!list[8].is_reverse);
                    assert!(list[24].is_reverse);
                    assert!((list[8].source_time.num() - list[24].source_time.num()).abs() <= 1);
                }
            }
        }
    }
}

#[test]
fn shutter_blur_couples_monotonically_with_speed_and_angle() {
    let dur = RationalTime::new(300, 30).unwrap_or(RationalTime::ZERO);
    let zero = ShutterBlurConfig { shutter_angle_deg: 0.0, ..Default::default() };
    let half = ShutterBlurConfig { shutter_angle_deg: 180.0, ..Default::default() };
    let full = ShutterBlurConfig { shutter_angle_deg: 360.0, ..Default::default() };
    if let (Ok(e0), Ok(e1), Ok(e2)) = (
        SpeedRampEngine::from_preset(SpeedRampPreset::SCurve, dur, zero),
        SpeedRampEngine::from_preset(SpeedRampPreset::SCurve, dur, half),
        SpeedRampEngine::from_preset(SpeedRampPreset::SCurve, dur, full),
    ) {
        assert_eq!(e0.shutter_blur_radius_px(2.0), 0.0);
        assert!(e1.shutter_blur_radius_px(2.0) > e1.shutter_blur_radius_px(1.0));
        assert!(e2.shutter_blur_radius_px(1.0) > e1.shutter_blur_radius_px(1.0));
    }
}

#[test]
fn invalid_speed_ramp_inputs_fail_closed() {
    let bad_dur = RationalTime::ZERO;
    assert!(SpeedRampEngine::from_preset(SpeedRampPreset::Montage, bad_dur, ShutterBlurConfig::default()).is_err());
    let bad_shutter = ShutterBlurConfig { shutter_angle_deg: 400.0, ..Default::default() };
    assert!(SpeedRampEngine::from_preset(SpeedRampPreset::Montage, RationalTime::new(60, 30).unwrap_or(RationalTime::ZERO), bad_shutter).is_err());
}
