// SPDX-License-Identifier: Apache-2.0

//! ITU-R BS.2076 Audio Definition Model (ADM) data types and built-in spatial presets.

use serde::{Deserialize, Serialize};

/// Maximum accepted size of an ADM `axml` UTF-8 XML payload (`16 MiB`).
pub const MAX_ADM_XML_BYTES: usize = 16 * 1024 * 1024;
/// Maximum permitted XML element nesting depth when parsing ADM `axml`.
pub const MAX_ADM_XML_DEPTH: usize = 32;
/// Maximum number of `audioID` records permitted in a `chna` chunk.
pub const MAX_CHNA_UIDS: usize = 4_096;
/// Fixed binary header size of an ITU-R BS.2076 `chna` chunk (`numTracks` + `numUIDs`).
pub const CHNA_HEADER_BYTES: usize = 4;
/// Fixed binary size of a single `chna` `audioID` entry.
pub const CHNA_AUDIO_ID_BYTES: usize = 40;

/// Single ITU-R BS.2076 `chna` audio ID record mapping a WAV track index to ADM identifiers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdmAudioId {
    /// 1-based interleaved WAV track index (`>= 1`).
    pub track_index: u16,
    /// `audioTrackUID` identifier (`ATU_xxxxxxxx`, up to 12 ASCII bytes).
    pub uid: String,
    /// `audioTrackFormatIDRef` identifier (`AT_xxxxxxxx_xx`, up to 14 ASCII bytes).
    pub track_ref: String,
    /// `audioPackFormatIDRef` identifier (`AP_xxxxxxxx`, up to 11 ASCII bytes).
    pub pack_ref: String,
}

/// Binary `chna` chunk associating interleaved WAV tracks with ADM `axml` identifiers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdmChnaChunk {
    /// Total number of tracks referenced in the chunk.
    pub num_tracks: u16,
    /// Total number of UID records in the chunk (`audio_ids.len()`).
    pub num_uids: u16,
    /// Ordered list of track-to-ADM identifier mappings.
    pub audio_ids: Vec<AdmAudioId>,
}

/// ITU-R BS.2076 `typeDefinition` classification for packs and channels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AdmTypeDefinition {
    /// Channel-based speaker feeds (`0001`, `DirectSpeakers`).
    DirectSpeakers,
    /// Matrixed channels (`0002`, `Matrix`).
    Matrix,
    /// Dynamic or static audio objects (`0003`, `Objects`).
    Objects,
    /// Higher-Order Ambisonics scene-based audio (`0004`, `HOA`).
    Hoa,
    /// Binaural headphone render (`0005`, `Binaural`).
    Binaural,
}

impl AdmTypeDefinition {
    /// Returns the canonical ITU-R BS.2076 `typeDefinition` attribute string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DirectSpeakers => "DirectSpeakers",
            Self::Matrix => "Matrix",
            Self::Objects => "Objects",
            Self::Hoa => "HOA",
            Self::Binaural => "Binaural",
        }
    }

    /// Returns the canonical ITU-R BS.2076 4-digit `typeLabel` attribute string.
    #[must_use]
    pub const fn type_label(self) -> &'static str {
        match self {
            Self::DirectSpeakers => "0001",
            Self::Matrix => "0002",
            Self::Objects => "0003",
            Self::Hoa => "0004",
            Self::Binaural => "0005",
        }
    }

    /// Parses an ITU-R BS.2076 `typeDefinition` label string.
    #[must_use]
    pub fn from_label(label: &str) -> Option<Self> {
        match label {
            "DirectSpeakers" | "0001" => Some(Self::DirectSpeakers),
            "Matrix" | "0002" => Some(Self::Matrix),
            "Objects" | "0003" => Some(Self::Objects),
            "HOA" | "Hoa" | "0004" => Some(Self::Hoa),
            "Binaural" | "0005" => Some(Self::Binaural),
            _ => None,
        }
    }
}

/// Spherical/polar ADM position coordinates (`azimuth`, `elevation`, `distance`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AdmPolarPosition {
    /// Horizontal angle in degrees, valid range `[-180.0, 180.0]`.
    pub azimuth: f64,
    /// Vertical angle in degrees, valid range `[-90.0, 90.0]`.
    pub elevation: f64,
    /// Normalized radial distance, valid range `[0.0, 1.0]`.
    pub distance: f64,
}

/// Cartesian ADM position coordinates (`x`, `y`, `z`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AdmCartesianPosition {
    /// Left/right axis, valid range `[-1.0, 1.0]`.
    pub x: f64,
    /// Front/back axis, valid range `[-1.0, 1.0]`.
    pub y: f64,
    /// Up/down axis, valid range `[-1.0, 1.0]`.
    pub z: f64,
}

/// Spatial position representation within an `audioBlockFormat`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum AdmPosition {
    /// Spherical polar coordinates.
    Polar(AdmPolarPosition),
    /// Normalized Cartesian coordinates.
    Cartesian(AdmCartesianPosition),
}

/// Time-varying parameter block within an `audioChannelFormat`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdmBlockFormat {
    /// Block identifier (`AB_xxxxxxxx_yyyyyyyy`).
    pub id: String,
    /// Optional start time relative to the parent object (`HH:MM:SS.SSSSS`).
    pub rtime: Option<String>,
    /// Optional duration of this block (`HH:MM:SS.SSSSS`).
    pub duration: Option<String>,
    /// Linear gain multiplier (must be finite and non-negative).
    pub gain: f64,
    /// Spatial position for this block.
    pub position: AdmPosition,
}

/// Single ADM `audioChannelFormat` definition containing parameter blocks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdmChannelFormat {
    /// Channel format identifier (`AC_xxxxxxxx`).
    pub id: String,
    /// Human-readable channel name.
    pub name: String,
    /// Content classification type definition.
    pub type_definition: AdmTypeDefinition,
    /// Ordered list of spatial/gain parameter blocks.
    pub blocks: Vec<AdmBlockFormat>,
}

/// ADM `audioPackFormat` grouping one or more `audioChannelFormat` references.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdmPackFormat {
    /// Pack format identifier (`AP_xxxxxxxx`).
    pub id: String,
    /// Human-readable pack name.
    pub name: String,
    /// Content classification type definition.
    pub type_definition: AdmTypeDefinition,
    /// References to `AdmChannelFormat::id` entries.
    pub channel_format_refs: Vec<String>,
}

/// ADM `audioTrackUID` linking an audio essence track to format definitions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdmTrackUid {
    /// Track UID identifier (`ATU_xxxxxxxx`).
    pub id: String,
    /// Sample rate in Hz (e.g. `48000`).
    pub sample_rate: u32,
    /// Bit depth per sample (e.g. `24`).
    pub bit_depth: u16,
    /// Referenced `audioTrackFormat` identifier (`AT_xxxxxxxx_xx`).
    pub track_format_ref: String,
    /// Referenced `audioPackFormat` identifier (`AP_xxxxxxxx`).
    pub pack_format_ref: String,
}

/// ADM `audioObject` tying packs and track UIDs together over a timeline interval.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdmObject {
    /// Object identifier (`AO_xxxx`).
    pub id: String,
    /// Human-readable object name.
    pub name: String,
    /// Start timecode string (`HH:MM:SS.SSSSS`).
    pub start: String,
    /// Duration timecode string (`HH:MM:SS.SSSSS`).
    pub duration: String,
    /// Referenced `audioPackFormat` identifiers.
    pub pack_format_refs: Vec<String>,
    /// Referenced `audioTrackUID` identifiers.
    pub track_uid_refs: Vec<String>,
}

/// ADM `audioContent` grouping related `audioObject` references.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdmContent {
    /// Content identifier (`ACO_xxxx`).
    pub id: String,
    /// Human-readable content name.
    pub name: String,
    /// Referenced `audioObject` identifiers.
    pub object_refs: Vec<String>,
}

/// Top-level ADM `audioProgramme` describing a complete deliverable mix.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdmProgramme {
    /// Programme identifier (`APR_xxxx`).
    pub id: String,
    /// Human-readable programme name.
    pub name: String,
    /// ISO 639 language code (e.g. `"und"` or `"eng"`).
    pub language: String,
    /// Programme start timecode (`HH:MM:SS.SSSSS`).
    pub start: String,
    /// Programme end timecode (`HH:MM:SS.SSSSS`).
    pub end: String,
    /// Referenced `audioContent` identifiers.
    pub content_refs: Vec<String>,
}

/// Complete ITU-R BS.2076 ADM document combining `axml` metadata and `chna` track mappings.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AdmDocument {
    /// Programme definitions.
    pub programmes: Vec<AdmProgramme>,
    /// Content definitions.
    pub contents: Vec<AdmContent>,
    /// Object definitions.
    pub objects: Vec<AdmObject>,
    /// Pack format definitions.
    pub pack_formats: Vec<AdmPackFormat>,
    /// Channel format definitions.
    pub channel_formats: Vec<AdmChannelFormat>,
    /// Track UID definitions.
    pub track_uids: Vec<AdmTrackUid>,
    /// Binary `chna` chunk mapping WAV track indices to ADM IDs.
    pub chna: AdmChnaChunk,
}

/// Single diagnostic finding produced by [`crate::adm_axml::validate_adm`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdmValidationIssue {
    /// Machine-readable diagnostic code (e.g. `"BROKEN_TRACK_UID_REF"`).
    pub code: String,
    /// Severity level (`"error"` or `"warning"`).
    pub severity: String,
    /// Human-readable explanation of the finding.
    pub message: String,
}

/// Summary report produced by validating an [`AdmDocument`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdmValidationReport {
    /// `true` when zero `"error"`-level issues were found.
    pub valid: bool,
    /// Number of `audioProgramme` entries inspected.
    pub programme_count: usize,
    /// Number of `audioObject` entries inspected.
    pub object_count: usize,
    /// Number of `audioTrackUID` entries inspected.
    pub track_uid_count: usize,
    /// Number of `chna` `audioID` entries inspected.
    pub chna_uid_count: usize,
    /// All diagnostic findings recorded during validation.
    pub issues: Vec<AdmValidationIssue>,
}

pub use crate::adm_presets::{
    preset_atmos_7_1_4_with_object, preset_direct_speakers_5_1, preset_hoa_ambix,
};
