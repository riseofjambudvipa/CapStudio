// SPDX-License-Identifier: Apache-2.0

//! CapStudio Interchange — Zero-GPL SMPTE ST 12-1 timecode, OpenTimelineIO (`.otio`),
//! Avid Log Exchange (`.ale`), CMX 3600 EDL, BWF/iXML, and FCPXML 1.11-1.14 conform interchange.

pub mod adm_axml;
pub mod adm_chna;
mod adm_presets;
pub mod adm_types;
mod adm_validate;
pub mod ale_dailies;
mod ale_dailies_parse;
pub mod bwf_ixml_meta;
mod bwf_ixml_xml;
pub mod caption_compliance;
pub mod cmx3600_edl;
pub mod conform_effects;
mod conform_fcpxml;
pub mod error;
pub mod fcpxml;
mod fcpxml_parser;
mod fcpxml_writer;
mod imf_crypto;
pub mod imf_package;
pub mod imf_xml;
pub mod otio;
mod otio_types;
pub mod proxy_conform;
pub mod review_markers;
pub mod timecode;
pub mod ttml_chapters;

pub use adm_axml::{
    decode_axml, embed_adm_in_wav_bytes, encode_axml, extract_adm_from_wav_bytes, validate_adm,
};
pub use adm_chna::{decode_chna, encode_chna};
pub use adm_types::{
    AdmAudioId, AdmBlockFormat, AdmCartesianPosition, AdmChannelFormat, AdmChnaChunk, AdmContent,
    AdmDocument, AdmObject, AdmPackFormat, AdmPolarPosition, AdmPosition, AdmProgramme,
    AdmTrackUid, AdmTypeDefinition, AdmValidationIssue, AdmValidationReport, CHNA_AUDIO_ID_BYTES,
    CHNA_HEADER_BYTES, MAX_ADM_XML_BYTES, MAX_ADM_XML_DEPTH, MAX_CHNA_UIDS,
    preset_atmos_7_1_4_with_object, preset_direct_speakers_5_1, preset_hoa_ambix,
};
pub use ale_dailies::{
    AleAscCdl, AleDailiesReport, AleDailiesRequest, AleDailiesRow, AleDocument, AleHeading,
    MAX_ALE_BYTES, MAX_ALE_COLUMNS, MAX_ALE_ROWS, capstudio_ale_dailies_json, emit_ale,
    format_asc_sop, inspect_ale, parse_ale, parse_asc_sat, parse_asc_sop,
};
pub use bwf_ixml_meta::{
    BEXT_V2_FIXED_BYTES, BextV2Metadata, BwfWavMetadata, IxmlMetadata, IxmlTrack,
    MAX_RIFF_WAV_BYTES, decode_bext_v2, decode_ixml, emit_bwf_wav_bytes, encode_bext_v2,
    encode_ixml, parse_bwf_wav_bytes,
};
pub use caption_compliance::{
    BIDI_FSI, BIDI_PDI, CaptionComplianceReport, CaptionComplianceRequest, CaptionCue,
    CaptionStandard, CaptionViolation, ViolationSeverity, capstudio_caption_compliance_json,
    isolate_arabic_bidi, segment_grapheme_clusters, validate_and_fix_captions,
    wrap_lines_grapheme_safe,
};
pub use cmx3600_edl::{
    Cmx3600Edl, EdlAscCdl, EdlEvent, EdlM2Speed, EdlTransition, edl_to_fcpxml_114_metadata_note,
    emit_cmx3600_edl, parse_cmx3600_edl,
};
pub use conform_effects::{
    AudioRoleLane, ConformClip, ConformDiagnostic, ConformReport, ConformSeverity,
    OTIO_SCHEMA_CLIP, OTIO_SCHEMA_FREEZE_FRAME, OTIO_SCHEMA_LINEAR_TIME_WARP, OTIO_SCHEMA_STACK,
    SUPPORTED_FCPXML_VERSIONS, TimeEffect, export_fcpxml_conform, export_otio_018_conform,
    import_fcpxml_conform, import_otio_018_conform,
};
pub use error::{InterchangeError, Result};
pub use fcpxml::{
    AssetClip, AssetResource, AudioClip, AudioRole, ChapterMarker, FcpxmlDocument, FcpxmlMarker,
    FcpxmlTime, FormatResource, GapClip, MediaResource, RefClip, Resources, Sequence, SpineItem,
    TcFormat, TransitionClip,
};
pub use imf_package::{
    ImfAssetEntry, ImfAssetMap, ImfCompositionPlaylist, ImfEditRate, ImfHashAlgorithm, ImfMarker,
    ImfPackingList, ImfPklAsset, ImfProbeRequest, ImfResource, ImfSegment, ImfSequence,
    ImfSequenceKind, ImfValidationIssue, ImfValidationReport, ImfValidationSeverity,
    probe_imf_package_json, validate_imf_package,
};
pub use imf_xml::{
    MAX_IMF_ASSETS, MAX_IMF_RESOURCES, MAX_IMF_XML_BYTES, MAX_XML_DEPTH, base64_decode,
    base64_encode, constant_time_eq, emit_asset_map_xml, emit_cpl_xml, emit_pkl_xml,
    parse_asset_map_xml, parse_cpl_xml, parse_pkl_xml, sha1_digest, sha256_digest,
    validate_imf_relative_path,
};
pub use otio::{
    CAPSTUDIO_METADATA_KEY, Clip, Composable, ExternalReference, Gap, Marker, MediaReference,
    MetadataMap, MissingReference, RationalTime, Stack, TimeRange, Timeline, Track, TrackKind,
    Transition,
};
pub use proxy_conform::{
    ConformClipDiff, ConformMatchStatus, MasterMediaRecord, ProxyClipRecord, ProxyConformReport,
    audit_proxy_to_master_conform,
};
pub use review_markers::{
    FrameIoV4Comment, MAX_REVIEW_JSON_BYTES, MAX_REVIEW_MARKERS, ReviewMarkerRecord,
    export_frameio_v4_json, export_otio_markers_json, import_frameio_v4_json,
    import_otio_markers_json,
};
pub use timecode::{Timebase, Timecode};

pub use ttml_chapters::{
    MAX_MP4_CHAPTERS, MAX_TTML_BYTES, MAX_TTML_DEPTH, Mp4Chapter, TtmlCue, TtmlDocument,
    TtmlValidationReport, decode_mp4_chpl_box, emit_ttml_imsc11, encode_mp4_chpl_box,
    encode_tx3g_sample_entry, format_ttml_clock_ms, parse_ttml_clock_ms, validate_ttml_imsc11,
};
