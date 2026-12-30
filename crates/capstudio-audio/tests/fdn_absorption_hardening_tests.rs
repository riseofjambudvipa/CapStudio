// SPDX-License-Identifier: Apache-2.0

use capstudio_audio::fdn_filters::OnePoleAbsorption;

#[test]
fn one_pole_absorption_design_handles_valid_and_degenerate_inputs() {
    let mut valid = OnePoleAbsorption::design(1024, 48_000, 1.8, 0.9);
    let y = valid.process(1.0);
    assert!(y.is_finite() && y > 0.0 && y < 1.0);

    let mut zero_sr = OnePoleAbsorption::design(1024, 0, 1.5, 0.8);
    assert!(zero_sr.process(0.5).is_finite());

    let mut nan_rt = OnePoleAbsorption::design(512, 48_000, f64::NAN, -1.0);
    assert!(nan_rt.process(0.5).is_finite());

    let mut zero_delay_zero_rt = OnePoleAbsorption::design(0, 48_000, 0.0, 0.0);
    assert!(zero_delay_zero_rt.process(0.5).is_finite());
}
