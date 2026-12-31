// SPDX-License-Identifier: Apache-2.0

//! SMPTE ST 2067 IMF Package (`ASSETMAP`, `PKL`, `CPL`) data models and validator (`M26.5`).

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::error::{InterchangeError, Result};
use crate::imf_xml::{
    base64_decode, constant_time_eq, parse_asset_map_xml, parse_cpl_xml, parse_pkl_xml,
    sha1_digest, sha256_digest, validate_imf_relative_path,
};

/// Hash algorithm declared for an asset in a SMPTE ST 429-8 Packing List.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ImfHashAlgorithm {
    /// SHA-1 (`http://www.w3.org/2000/09/xmldsig#sha1`).
    #[default]
    Sha1,
    /// SHA-256 (`http://www.w3.org/2001/04/xmlenc#sha256`).
    Sha256,
}

impl ImfHashAlgorithm {
    /// Canonical W3C XML Signature URI for this algorithm.
    #[must_use]
    pub const fn xml_uri(self) -> &'static str {
        match self {
            Self::Sha1 => "http://www.w3.org/2000/09/xmldsig#sha1",
            Self::Sha256 => "http://www.w3.org/2001/04/xmlenc#sha256",
        }
    }

    /// Parses a W3C XML Signature algorithm URI.
    pub fn from_xml_uri(uri: &str) -> Result<Self> {
        let lower = uri.trim().to_ascii_lowercase();
        if lower.ends_with("#sha1") {
            Ok(Self::Sha1)
        } else if lower.ends_with("#sha256") {
            Ok(Self::Sha256)
        } else {
            Err(InterchangeError::ImfParse(format!("unsupported PKL hash algorithm URI: '{uri}'")))
        }
    }
}

/// SMPTE ST 429-9 `ASSETMAP` document.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ImfAssetMap {
    /// Unique identifier (`urn:uuid:...`).
    pub id: String,
    /// Generating software identifier.
    pub creator: String,
    /// Total number of volumes in the IMP.
    pub volume_count: u32,
    /// ISO 8601 issue timestamp.
    pub issue_date: String,
    /// Issuing organization.
    pub issuer: String,
    /// Registered asset entries.
    pub assets: Vec<ImfAssetEntry>,
}

/// Single asset entry inside an [`ImfAssetMap`].
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ImfAssetEntry {
    /// Unique identifier (`urn:uuid:...`).
    pub id: String,
    /// `true` if this asset is a Packing List (`PKL.xml`).
    pub packing_list: bool,
    /// Strict POSIX relative path to the asset file within the IMP directory.
    pub path: String,
    /// Byte offset of the asset chunk inside the file.
    pub offset: u64,
    /// Optional byte length of the asset chunk.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length: Option<u64>,
}

/// SMPTE ST 429-8 `PackingList` (`PKL`) document.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ImfPackingList {
    /// Unique identifier (`urn:uuid:...`).
    pub id: String,
    /// Optional human-readable annotation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub annotation: Option<String>,
    /// ISO 8601 issue timestamp.
    pub issue_date: String,
    /// Issuing organization.
    pub issuer: String,
    /// Generating software identifier.
    pub creator: String,
    /// Listed assets with cryptographic digests and sizes.
    pub assets: Vec<ImfPklAsset>,
}

/// Single asset entry inside an [`ImfPackingList`].
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ImfPklAsset {
    /// Unique identifier (`urn:uuid:...`).
    pub id: String,
    /// Optional human-readable annotation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub annotation: Option<String>,
    /// Hash algorithm used to compute `hash_base64`.
    pub hash_algorithm: ImfHashAlgorithm,
    /// Base64-encoded message digest.
    pub hash_base64: String,
    /// Exact asset file size in bytes.
    pub size: u64,
    /// MIME type (e.g., `application/mxf`, `text/xml`).
    pub mime_type: String,
    /// Optional original filename hint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original_file_name: Option<String>,
}

/// Exact rational edit rate (`num / den` ticks per second).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImfEditRate {
    /// Numerator (must be `> 0`).
    pub num: u64,
    /// Denominator (must be `> 0`).
    pub den: u64,
}

impl Default for ImfEditRate {
    fn default() -> Self { Self { num: 24, den: 1 } }
}

impl ImfEditRate {
    /// Formats as `"num den"` for ST 2067-3 XML.
    #[must_use]
    pub fn to_xml_string(self) -> String { format!("{} {}", self.num, self.den) }

    /// Parses `"num den"` (or `"num/den"`) into an [`ImfEditRate`].
    pub fn parse_xml_str(s: &str) -> Result<Self> {
        let parts: Vec<&str> = s.split(|c: char| c.is_ascii_whitespace() || c == '/').filter(|p| !p.is_empty()).collect();
        if parts.len() != 2 { return Err(InterchangeError::ImfParse(format!("invalid EditRate '{s}'"))); }
        let num = parts[0].parse::<u64>().map_err(|_| InterchangeError::ImfParse(format!("invalid EditRate numerator: '{s}'")))?;
        let den = parts[1].parse::<u64>().map_err(|_| InterchangeError::ImfParse(format!("invalid EditRate denominator: '{s}'")))?;
        if num == 0 || den == 0 { return Err(InterchangeError::ImfParse(format!("EditRate must be positive: '{s}'"))); }
        Ok(Self { num, den })
    }
}

/// SMPTE ST 2067-3 / App #2E `CompositionPlaylist` (`CPL`) document.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ImfCompositionPlaylist {
    /// Unique identifier (`urn:uuid:...`).
    pub id: String,
    /// Optional human-readable annotation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub annotation: Option<String>,
    /// ISO 8601 issue timestamp.
    pub issue_date: String,
    /// Issuing organization.
    pub issuer: String,
    /// Generating software identifier.
    pub creator: String,
    /// Composition content title.
    pub content_title: String,
    /// Composition-level edit rate.
    pub edit_rate: ImfEditRate,
    /// Ordered timeline segments.
    pub segments: Vec<ImfSegment>,
}

/// Single segment inside an [`ImfCompositionPlaylist`].
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ImfSegment {
    /// Unique identifier (`urn:uuid:...`).
    pub id: String,
    /// Parallel track sequences spanning this segment.
    pub sequences: Vec<ImfSequence>,
}

/// Track sequence kind in SMPTE ST 2067-3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ImfSequenceKind {
    /// Main image (video) track.
    #[default]
    MainImage,
    /// Main audio track.
    MainAudio,
    /// Timed-text / subtitles track.
    Subtitles,
    /// Editorial marker track.
    Marker,
}

impl ImfSequenceKind {
    /// Returns the ST 2067-3 XML element name for this sequence kind.
    #[must_use]
    pub const fn xml_tag(self) -> &'static str {
        match self {
            Self::MainImage => "MainImageSequence",
            Self::MainAudio => "MainAudioSequence",
            Self::Subtitles => "SubtitlesSequence",
            Self::Marker => "MarkerSequence",
        }
    }
}

/// Single sequence within an [`ImfSegment`].
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ImfSequence {
    /// Unique identifier (`urn:uuid:...`).
    pub id: String,
    /// Persistent track identifier shared across segments.
    pub track_id: String,
    /// Sequence kind.
    pub kind: ImfSequenceKind,
    /// Ordered essence resources inside this sequence.
    pub resources: Vec<ImfResource>,
    /// Optional markers attached to this sequence.
    pub markers: Vec<ImfMarker>,
}

impl ImfSequence {
    /// Creates an empty sequence with the given [`ImfSequenceKind`].
    #[must_use]
    pub fn new_kind(kind: ImfSequenceKind) -> Self { Self { kind, ..Self::default() } }
}

/// Single essence resource inside an [`ImfSequence`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImfResource {
    /// Unique identifier (`urn:uuid:...`).
    pub id: String,
    /// Optional reference to an asset UUID in `PKL` / `ASSETMAP`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_file_id: Option<String>,
    /// Resource edit rate.
    pub edit_rate: ImfEditRate,
    /// Intrinsic duration in resource edit units.
    pub intrinsic_duration: u64,
    /// Entry point offset in resource edit units.
    pub entry_point: u64,
    /// Active source duration in resource edit units.
    pub source_duration: u64,
    /// Repeat count (must be `>= 1`).
    pub repeat_count: u64,
    /// Optional source encoding UUID reference.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_encoding: Option<String>,
}

impl Default for ImfResource {
    fn default() -> Self {
        Self { id: String::new(), track_file_id: None, edit_rate: ImfEditRate::default(), intrinsic_duration: 0, entry_point: 0, source_duration: 0, repeat_count: 1, source_encoding: None }
    }
}

/// Editorial marker inside a `MarkerSequence`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ImfMarker {
    /// Marker label (e.g., `FFOC`, `LFOC`, `FFTC`).
    pub label: String,
    /// Offset in composition edit units from the start of the segment.
    pub offset: u64,
    /// Optional annotation text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub annotation: Option<String>,
}

/// Severity of an [`ImfValidationIssue`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImfValidationSeverity {
    /// Hard specification or integrity violation.
    Error,
    /// Non-fatal advisory issue.
    Warning,
}

/// Single diagnostic produced by [`validate_imf_package`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImfValidationIssue {
    /// Severity level.
    pub severity: ImfValidationSeverity,
    /// Machine-readable issue code.
    pub code: String,
    /// Human-readable description.
    pub message: String,
    /// Optional document/element location context.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
}

/// Summary report returned by [`validate_imf_package`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImfValidationReport {
    /// `true` iff zero `Error`-severity issues were reported.
    pub valid: bool,
    /// Number of entries in `ASSETMAP`.
    pub asset_count: usize,
    /// Number of entries in `PKL`.
    pub pkl_asset_count: usize,
    /// Number of segments in `CPL`.
    pub segment_count: usize,
    /// Total composition duration numerator (reduced seconds).
    pub total_duration_num: i128,
    /// Total composition duration denominator (reduced seconds).
    pub total_duration_den: i128,
    /// Collected validation issues.
    pub issues: Vec<ImfValidationIssue>,
}

/// JSON request envelope for [`probe_imf_package_json`] (M26.6 FFI bridge).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImfProbeRequest {
    /// Raw `ASSETMAP.xml` content.
    pub asset_map_xml: String,
    /// Raw `PKL.xml` content.
    pub pkl_xml: String,
    /// Raw `CPL.xml` content.
    pub cpl_xml: String,
    /// Optional map of asset UUID (or relative path) to Base64-encoded file bytes.
    #[serde(default)]
    pub payloads_base64: Option<BTreeMap<String, String>>,
}

fn gcd_i128(mut a: i128, mut b: i128) -> i128 {
    a = a.abs(); b = b.abs();
    while b != 0 { let t = a % b; a = b; b = t; }
    if a == 0 { 1 } else { a }
}

fn rat_add(a: (i128, i128), b: (i128, i128)) -> (i128, i128) {
    let g = gcd_i128(a.1, b.1);
    let num = a.0.saturating_mul(b.1 / g).saturating_add(b.0.saturating_mul(a.1 / g));
    let den = (a.1 / g).saturating_mul(b.1);
    let g2 = gcd_i128(num, den);
    (num / g2, den / g2)
}

fn rat_eq(a: (i128, i128), b: (i128, i128)) -> bool { a.0.saturating_mul(b.1) == b.0.saturating_mul(a.1) }

fn err_issue(issues: &mut Vec<ImfValidationIssue>, code: &str, msg: String, loc: Option<String>) {
    issues.push(ImfValidationIssue { severity: ImfValidationSeverity::Error, code: code.to_owned(), message: msg, location: loc });
}

/// Validates cross-document integrity, optional payload digests/sizes, and ST 2067-3 timing rules.
#[must_use]
pub fn validate_imf_package(
    asset_map: &ImfAssetMap,
    pkl: &ImfPackingList,
    cpl: &ImfCompositionPlaylist,
    asset_payloads: Option<&BTreeMap<String, Vec<u8>>>,
) -> ImfValidationReport {
    let mut issues = Vec::new();
    let mut am_map: HashMap<&str, &ImfAssetEntry> = HashMap::new();
    for a in &asset_map.assets {
        if let Err(e) = validate_imf_relative_path(&a.path) { err_issue(&mut issues, "UnsafeAssetPath", e.to_string(), Some(a.id.clone())); }
        if am_map.insert(a.id.as_str(), a).is_some() { err_issue(&mut issues, "DuplicateAssetMapId", format!("duplicate ASSETMAP id '{}'", a.id), Some(a.id.clone())); }
    }
    let mut pkl_map: HashMap<&str, &ImfPklAsset> = HashMap::new();
    for a in &pkl.assets {
        if pkl_map.insert(a.id.as_str(), a).is_some() { err_issue(&mut issues, "DuplicatePklId", format!("duplicate PKL id '{}'", a.id), Some(a.id.clone())); }
        if !am_map.contains_key(a.id.as_str()) { err_issue(&mut issues, "MissingAssetMapEntry", format!("PKL asset '{}' missing from ASSETMAP", a.id), Some(a.id.clone())); }
        if let Some(payloads) = asset_payloads {
            match payloads.get(&a.id).or_else(|| am_map.get(a.id.as_str()).and_then(|e| payloads.get(&e.path))) {
                None => err_issue(&mut issues, "MissingPayload", format!("no payload provided for '{}'", a.id), Some(a.id.clone())),
                Some(bytes) => {
                    if bytes.len() as u64 != a.size { err_issue(&mut issues, "SizeMismatch", format!("asset '{}' size {} != {}", a.id, bytes.len(), a.size), Some(a.id.clone())); }
                    match base64_decode(&a.hash_base64) {
                        Err(e) => err_issue(&mut issues, "InvalidHashBase64", e.to_string(), Some(a.id.clone())),
                        Ok(exp) => {
                            let ok = match a.hash_algorithm {
                                ImfHashAlgorithm::Sha1 => constant_time_eq(&sha1_digest(bytes), &exp),
                                ImfHashAlgorithm::Sha256 => constant_time_eq(&sha256_digest(bytes), &exp),
                            };
                            if !ok { err_issue(&mut issues, "HashMismatch", format!("digest mismatch for '{}'", a.id), Some(a.id.clone())); }
                        }
                    }
                }
            }
        }
    }
    if cpl.edit_rate.num == 0 || cpl.edit_rate.den == 0 { err_issue(&mut issues, "InvalidEditRate", "CPL EditRate must be non-zero".to_owned(), Some(cpl.id.clone())); }
    let (mut track_kinds, mut ref_tracks, mut total_dur) = (HashMap::<&str, ImfSequenceKind>::new(), None::<HashSet<&str>>, (0i128, 1i128));
    for seg in &cpl.segments {
        let (mut seg_dur, mut seg_tracks) = (None::<(i128, i128)>, HashSet::<&str>::new());
        for seq in &seg.sequences {
            seg_tracks.insert(seq.track_id.as_str());
            if let Some(&prev) = track_kinds.get(seq.track_id.as_str()) {
                if prev != seq.kind { err_issue(&mut issues, "TrackIdKindMismatch", format!("track '{}' changed kind", seq.track_id), Some(seg.id.clone())); }
            } else { track_kinds.insert(seq.track_id.as_str(), seq.kind); }
            let mut seq_dur = (0i128, 1i128);
            for r in &seq.resources {
                if let Some(ref tfid) = r.track_file_id && !pkl_map.contains_key(tfid.as_str()) {
                    err_issue(&mut issues, "MissingPklEntry", format!("resource '{}' references unknown PKL asset '{tfid}'", r.id), Some(seg.id.clone()));
                }
                if r.edit_rate.num == 0 || r.edit_rate.den == 0 { err_issue(&mut issues, "InvalidEditRate", format!("resource '{}' zero EditRate", r.id), Some(seg.id.clone())); continue; }
                if r.repeat_count == 0 { err_issue(&mut issues, "InvalidRepeatCount", format!("resource '{}' RepeatCount must be >= 1", r.id), Some(seg.id.clone())); }
                if r.entry_point > r.intrinsic_duration { err_issue(&mut issues, "InvalidEntryPoint", format!("resource '{}' EntryPoint > IntrinsicDuration", r.id), Some(r.id.clone())); }
                let avail = r.intrinsic_duration.saturating_sub(r.entry_point);
                if r.source_duration == 0 || r.source_duration > avail { err_issue(&mut issues, "InvalidSourceDuration", format!("resource '{}' SourceDuration out of range", r.id), Some(r.id.clone())); }
                let ticks = i128::from(r.source_duration).saturating_mul(i128::from(r.repeat_count));
                seq_dur = rat_add(seq_dur, (ticks.saturating_mul(i128::from(r.edit_rate.den)), i128::from(r.edit_rate.num)));
            }
            if !seq.resources.is_empty() {
                if let Some(exp) = seg_dur {
                    if !rat_eq(exp, seq_dur) { err_issue(&mut issues, "SequenceDurationMismatch", format!("sequence '{}' duration mismatch", seq.id), Some(seg.id.clone())); }
                } else { seg_dur = Some(seq_dur); }
            }
        }
        if let Some(exp_tracks) = &ref_tracks {
            if exp_tracks != &seg_tracks { err_issue(&mut issues, "TrackIdConsistency", format!("segment '{}' TrackId set differs", seg.id), Some(seg.id.clone())); }
        } else { ref_tracks = Some(seg_tracks); }
        if let Some(sd) = seg_dur {
            if cpl.edit_rate.num > 0 && cpl.edit_rate.den > 0 {
                for m in seg.sequences.iter().flat_map(|s| s.markers.iter()) {
                    let mt = (i128::from(m.offset).saturating_mul(i128::from(cpl.edit_rate.den)), i128::from(cpl.edit_rate.num));
                    if mt.0.saturating_mul(sd.1) > sd.0.saturating_mul(mt.1) {
                        err_issue(&mut issues, "MarkerOutOfBounds", format!("marker '{}' offset {} out of bounds", m.label, m.offset), Some(seg.id.clone()));
                    }
                }
            }
            total_dur = rat_add(total_dur, sd);
        }
    }
    ImfValidationReport {
        valid: !issues.iter().any(|i| i.severity == ImfValidationSeverity::Error),
        asset_count: asset_map.assets.len(),
        pkl_asset_count: pkl.assets.len(),
        segment_count: cpl.segments.len(),
        total_duration_num: total_dur.0,
        total_duration_den: total_dur.1,
        issues,
    }
}

/// Maximum IMF probe JSON envelope size (16 MiB).
pub const MAX_IMF_PROBE_JSON_BYTES: usize = 16 * 1024 * 1024;
/// Maximum number of Base64 payload entries accepted in a single IMF probe request.
pub const MAX_IMF_PAYLOAD_ENTRIES: usize = 256;
/// Maximum cumulative decoded Base64 payload bytes accepted in a single IMF probe request (8 MiB).
pub const MAX_IMF_PAYLOAD_DECODED_BYTES: usize = 8 * 1024 * 1024;

/// JSON-in / JSON-out entry point for probing and validating an IMF package.
pub fn probe_imf_package_json(request_json: &str) -> Result<String> {
    if request_json.len() > MAX_IMF_PROBE_JSON_BYTES {
        return Err(InterchangeError::ImfParse(format!(
            "IMF probe request JSON exceeds {} byte limit",
            MAX_IMF_PROBE_JSON_BYTES
        )));
    }
    let req: ImfProbeRequest = serde_json::from_str(request_json)?;
    let (am, pkl, cpl) = (parse_asset_map_xml(&req.asset_map_xml)?, parse_pkl_xml(&req.pkl_xml)?, parse_cpl_xml(&req.cpl_xml)?);
    let decoded = if let Some(raw_map) = req.payloads_base64 {
        if raw_map.len() > MAX_IMF_PAYLOAD_ENTRIES {
            return Err(InterchangeError::ImfParse(format!(
                "IMF probe payloads_base64 exceeds {} entry limit",
                MAX_IMF_PAYLOAD_ENTRIES
            )));
        }
        let mut out = BTreeMap::new();
        let mut total_bytes: usize = 0;
        for (k, v) in raw_map {
            if v.len() > (MAX_IMF_PAYLOAD_DECODED_BYTES / 3).saturating_mul(4).saturating_add(16) {
                return Err(InterchangeError::ImfParse(
                    "IMF probe base64 payload entry exceeds maximum decoded size".to_owned(),
                ));
            }
            let bytes = base64_decode(&v)?;
            total_bytes = total_bytes.saturating_add(bytes.len());
            if total_bytes > MAX_IMF_PAYLOAD_DECODED_BYTES {
                return Err(InterchangeError::ImfParse(format!(
                    "IMF probe cumulative decoded payloads exceed {} byte limit",
                    MAX_IMF_PAYLOAD_DECODED_BYTES
                )));
            }
            out.insert(k, bytes);
        }
        Some(out)
    } else { None };
    Ok(serde_json::to_string(&validate_imf_package(&am, &pkl, &cpl, decoded.as_ref()))?)
}
