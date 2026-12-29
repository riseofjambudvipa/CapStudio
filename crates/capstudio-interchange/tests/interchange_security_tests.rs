// SPDX-License-Identifier: Apache-2.0

use capstudio_interchange::adm_axml::decode_axml;
use capstudio_interchange::cmx3600_edl::parse_cmx3600_edl;
use capstudio_interchange::import_fcpxml_conform;
use capstudio_interchange::timecode::Timebase;
use capstudio_interchange::otio::Timeline;

#[test]
fn interchange_parsers_reject_xxe_deep_nesting_nan_and_oversized_inputs() {
    let xxe = r#"<!DOCTYPE fcpxml [<!ENTITY x "a">]><fcpxml version="1.13"><clip name="a" offset="0/24s" duration="24/24s"/></fcpxml>"#;
    assert!(import_fcpxml_conform(xxe).is_err());

    let mut deep = String::from(r#"<fcpxml version="1.13">"#);
    for _ in 0..40 {
        deep.push_str(r#"<clip name="c" offset="0/24s" duration="24/24s">"#);
    }
    for _ in 0..40 {
        deep.push_str("</clip>");
    }
    deep.push_str("</fcpxml>");
    assert!(import_fcpxml_conform(&deep).is_err());

    let bad_adm = r#"<ebuCoreMain><coreMetadata><format><audioFormatExtended>
        <audioBlockFormat audioBlockFormatID="AB_00010001_00000001">
            <gain>NaN</gain>
            <position coordinate="azimuth">0.0</position>
        </audioBlockFormat>
    </audioFormatExtended></format></coreMetadata></ebuCoreMain>"#;
    assert!(decode_axml(bad_adm).is_err());

    let oversized_edl = "001  AX V C 00:00:00:00 00:00:01:00 00:00:00:00 00:00:01:00
".repeat(300_000);
    assert!(parse_cmx3600_edl(&oversized_edl, Timebase::FPS_24).is_err());

    let oversized_otio = " ".repeat(16 * 1024 * 1024 + 16);
    assert!(Timeline::from_json(&oversized_otio).is_err());
}
