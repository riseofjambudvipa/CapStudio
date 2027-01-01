// SPDX-License-Identifier: Apache-2.0

use capstudio_mcp::dubbing_lipsync_tool::validate_dubbing_lipsync_firewall;
use capstudio_mcp::neural_stem_tool::validate_neural_stem_firewall;
use capstudio_mcp::realtime_diarized_tool::{
    RealtimeDiarizedToolRequest, execute_realtime_diarized_tool,
};

#[test]
fn mcp_firewalls_reject_homoglyphs_copyleft_and_direct_pointer_injection() {
    // Positive: valid Apache-2.0 MuseTalk and MIT HTDemucs pass.
    assert!(validate_dubbing_lipsync_firewall("musetalk-1.5-int8", "Apache-2.0").is_ok());
    assert!(validate_neural_stem_firewall("htdemucs-v4-int8", "MIT").is_ok());

    // Negative: Cyrillic 'а' homoglyph and copyleft model token must fail closed.
    assert!(validate_dubbing_lipsync_firewall("muset\u{0430}lk-1.5", "Apache-2.0").is_err());
    assert!(validate_dubbing_lipsync_firewall("musetalk-gpl-v3", "Apache-2.0").is_err());
    assert!(validate_neural_stem_firewall("htdemucs-\u{0430}udio", "MIT").is_err());

    // Negative: direct struct call with RFC 6901 '/' or '~' in media_id must fail closed.
    let bad_req = RealtimeDiarizedToolRequest {
        media_id: "../escape/id".to_owned(),
        model_id: "voxtral-mini-4b-realtime-int8".to_owned(),
        license: "Apache-2.0".to_owned(),
        estimated_ram_mib: 118,
        chunk_ms: 80,
        chunk_count: 4,
        max_speakers: 2,
        language_tag: "en".to_owned(),
        speech_activity_ratio: 0.75,
        bypass: false,
        emit_patch: true,
    };
    assert!(execute_realtime_diarized_tool(&bad_req).is_err());
}
