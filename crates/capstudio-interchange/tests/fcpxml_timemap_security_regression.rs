// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_interchange::import_fcpxml_conform;

#[test]
fn fcpxml_conform_rejects_nested_and_unmatched_timemap_and_accepts_valid() {
    let nested = r#"<fcpxml version="1.13"><clip name="A" duration="60f" fps="30"><timeMap><timeMap><timept time="0s" value="0s" interp="linear"/></timeMap></timeMap></clip></fcpxml>"#;
    assert!(import_fcpxml_conform(nested).is_err());

    let unmatched = r#"<fcpxml version="1.13"><clip name="A" duration="60f" fps="30"></timeMap></clip></fcpxml>"#;
    assert!(import_fcpxml_conform(unmatched).is_err());

    let valid = r#"<fcpxml version="1.13"><clip name="A" duration="60f" fps="30"><timeMap><timept time="0s" value="0s" interp="linear"/><timept time="2s" value="4s" interp="smooth2"/></timeMap></clip></fcpxml>"#;
    assert!(import_fcpxml_conform(valid).is_ok());
}
