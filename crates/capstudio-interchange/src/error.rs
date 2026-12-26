// SPDX-License-Identifier: Apache-2.0

//! Error types for `capstudio-interchange`.

use thiserror::Error;

/// Unified result alias for interchange operations.
pub type Result<T> = std::result::Result<T, InterchangeError>;

/// Errors produced by SMPTE timecode, OpenTimelineIO, FCPXML, EDL, and ALE interchange operations.
#[derive(Debug, Error)]
pub enum InterchangeError {
    /// Timebase numerator or denominator is invalid (e.g., zero).
    #[error("invalid rational timebase: {numerator}/{denominator}")]
    InvalidTimebase { numerator: u32, denominator: u32 },

    /// Drop-frame timecode was requested for a timebase that forbids it (e.g., 23.976 / 24000/1001).
    #[error("drop-frame timecode is not supported for timebase {timebase}")]
    UnsupportedDropFrame { timebase: String },

    /// Timecode string did not match `HH:MM:SS:FF` or `HH:MM:SS;FF`.
    #[error("invalid timecode format: {0}")]
    InvalidTimecodeFormat(String),

    /// A timecode component exceeded its valid SMPTE ST 12-1 range.
    #[error("invalid timecode {field}: {value} (maximum allowed: {max})")]
    InvalidTimecodeComponent {
        field: &'static str,
        value: u64,
        max: u64,
    },

    /// The timecode refers to a frame label omitted by SMPTE ST 12-1 drop-frame counting.
    #[error("timecode {timecode} is a dropped frame number and does not exist")]
    DroppedFrameNumber { timecode: String },

    /// Rational time string could not be parsed.
    #[error("invalid rational time value: {0}")]
    InvalidRationalTime(String),

    /// An OpenTimelineIO JSON object carried an unexpected `OTIO_SCHEMA` value.
    #[error("OTIO schema mismatch: expected {expected}, found {found}")]
    OtioSchemaMismatch {
        expected: &'static str,
        found: String,
    },

    /// JSON serialization or deserialization failure.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    /// XML reader/writer error from `quick-xml`.
    #[error("XML error: {0}")]
    Xml(#[from] quick_xml::Error),

    /// XML attribute decoding error from `quick-xml`.
    #[error("XML attribute error: {0}")]
    XmlAttr(#[from] quick_xml::events::attributes::AttrError),

    /// Structural or semantic FCPXML 1.11 parsing error.
    #[error("FCPXML parse error: {0}")]
    FcpxmlParse(String),

    /// Structural or semantic Avid Log Exchange (ALE) parsing or validation error.
    #[error("ALE parse error: {0}")]
    AleParse(String),

    /// Structural or semantic SMPTE ST 2067 IMF package parsing error.
    #[error("IMF parse error: {0}")]
    ImfParse(String),

    /// Structural or semantic TTML/IMSC 1.1 or MP4 chapter parsing error.
    #[error("TTML/chapter parse error: {0}")]
    TtmlParse(String),

    /// Validation or security error in TTML/IMSC 1.1 or MP4 chapter payloads.
    #[error("TTML/chapter validation error: {0}")]
    TtmlValidation(String),

    /// Security policy violation while parsing or validating an IMF package.
    #[error("IMF security error: {0}")]
    ImfSecurity(String),

    /// UTF-8 decoding error while serializing XML.
    #[error("UTF-8 encoding error: {0}")]
    Utf8(#[from] std::string::FromUtf8Error),

    /// I/O error while reading or writing interchange payloads.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}
