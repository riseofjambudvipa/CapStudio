// SPDX-License-Identifier: Apache-2.0

use capstudio_api::RationalTime;
use capstudio_timeline::speed_ramp::{ShutterBlurConfig, SpeedRampEngine, SpeedRampPreset};

#[test]
fn shutter_blur_radius_handles_valid_and_malformed_bounds_without_panic() {
    let mut engine = SpeedRampEngine::from_preset(
        SpeedRampPreset::HeroTime,
        RationalTime::new(120, 24).expect("valid rational time"),
        ShutterBlurConfig::default(),
    )
    .expect("speed ramp engine");

    let ok = engine.shutter_blur_radius_px(2.0);
    assert!(ok.is_finite() && ok > 0.0);

    engine.shutter.max_blur_radius_px = -5.0;
    assert_eq!(engine.shutter_blur_radius_px(2.0), 0.0);

    engine.shutter.max_blur_radius_px = f64::NAN;
    assert_eq!(engine.shutter_blur_radius_px(2.0), 0.0);

    engine.shutter.max_blur_radius_px = 12.0;
    assert_eq!(engine.shutter_blur_radius_px(f64::NAN), 0.0);
    assert_eq!(engine.shutter_blur_radius_px(f64::INFINITY), 0.0);
}
