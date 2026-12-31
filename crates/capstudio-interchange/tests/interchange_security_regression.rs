// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

use capstudio_interchange::ale_dailies::{MAX_ALE_JSON_BYTES, capstudio_ale_dailies_json};
use capstudio_interchange::conform_effects::import_fcpxml_conform;
use capstudio_interchange::imf_package::{
    MAX_IMF_PAYLOAD_ENTRIES, MAX_IMF_PROBE_JSON_BYTES, probe_imf_package_json,
};
use capstudio_interchange::ttml_chapters::{
    TtmlCue, TtmlDocument, emit_ttml_imsc11, validate_ttml_imsc11,
};

#[test]
fn ttml_valid_document_passes_and_unclosed_or_mismatched_tags_fail() {
    let doc = TtmlDocument {
        language: "en".to_owned(),
        cues: vec![TtmlCue {
            region: "bottom".to_owned(),
            begin_ms: 0,
            end_ms: 1_500,
            text: "Hello CapStudio".to_owned(),
        }],
    };
    let xml = emit_ttml_imsc11(&doc).expect("emit valid TTML");
    let report = validate_ttml_imsc11(&xml).expect("valid TTML must pass");
    assert!(report.valid);
    assert_eq!(report.cue_count, 1);

    let unclosed = format!("{xml}<broken");
    assert!(validate_ttml_imsc11(&unclosed).is_err());

    let mismatched = xml.replace("</p>", "</div>");
    assert!(validate_ttml_imsc11(&mismatched).is_err());
}

#[test]
fn fcpxml_blocks_lowercase_doctype_and_entity() {
    let doctype_xml = r#"<?xml version="1.0"?><!doctype fcpxml><fcpxml version="1.11"/>"#;
    assert!(import_fcpxml_conform(doctype_xml).is_err());

    let entity_xml = r#"<?xml version="1.0"?><!entity x "boom"><fcpxml version="1.11"/>"#;
    assert!(import_fcpxml_conform(entity_xml).is_err());
}

#[test]
fn imf_and_ale_json_entrypoints_reject_oversized_envelopes() {
    let oversized_imf = " ".repeat(MAX_IMF_PROBE_JSON_BYTES + 1);
    assert!(probe_imf_package_json(&oversized_imf).is_err());

    let oversized_ale = " ".repeat(MAX_ALE_JSON_BYTES + 1);
    assert!(capstudio_ale_dailies_json(&oversized_ale).is_err());

    let mut entries = Vec::with_capacity(MAX_IMF_PAYLOAD_ENTRIES + 1);
    for i in 0..=MAX_IMF_PAYLOAD_ENTRIES {
        entries.push(format!("\"k{i}\":\"AAAA\""));
    }
    let too_many_payloads = format!(
        r#"{{"asset_map_xml":"<AssetMap><AssetList/></AssetMap>","pkl_xml":"<PackingList><AssetList/></PackingList>","cpl_xml":"<CompositionPlaylist><SegmentList/></CompositionPlaylist>","payloads_base64":{{{}}}}}"#,
        entries.join(",")
    );
    assert!(probe_imf_package_json(&too_many_payloads).is_err());
}
