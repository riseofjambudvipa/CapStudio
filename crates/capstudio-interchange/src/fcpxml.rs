// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust FCPXML 1.11 / DaVinci Resolve conform data model.

use std::fmt;

use crate::error::{InterchangeError, Result};
use crate::fcpxml_parser::parse_fcpxml;
use crate::fcpxml_writer::write_fcpxml;
use crate::timecode::Timebase;

/// Supported FCPXML specification version.
pub const FCPXML_VERSION: &str = "1.11";

/// Rational-seconds time value used throughout FCPXML (e.g., `0s`, `1001/30000s`, `10s`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FcpxmlTime {
    pub numerator: i64,
    pub denominator: i64,
}

impl FcpxmlTime {
    #[must_use]
    pub const fn zero() -> Self {
        Self {
            numerator: 0,
            denominator: 1,
        }
    }

    /// Creates a rational time in seconds from an exact frame count and [`Timebase`].
    #[must_use]
    pub fn from_frames(frames: i64, timebase: Timebase) -> Self {
        if frames == 0 {
            return Self::zero();
        }
        let r = timebase.reduced();
        Self {
            numerator: frames.saturating_mul(i64::from(r.denominator)),
            denominator: i64::from(r.numerator),
        }
    }

    /// Parses an FCPXML rational time string (`0s`, `24s`, `1001/30000s`).
    pub fn parse(raw: &str) -> Result<Self> {
        let s = raw.trim().strip_suffix('s').ok_or_else(|| {
            InterchangeError::InvalidRationalTime(format!("missing 's' suffix: {raw}"))
        })?;
        if let Some((n, d)) = s.split_once('/') {
            let numerator: i64 = n
                .parse()
                .map_err(|_| InterchangeError::InvalidRationalTime(raw.to_owned()))?;
            let denominator: i64 = d
                .parse()
                .map_err(|_| InterchangeError::InvalidRationalTime(raw.to_owned()))?;
            if denominator <= 0 {
                return Err(InterchangeError::InvalidRationalTime(raw.to_owned()));
            }
            Ok(Self {
                numerator,
                denominator,
            })
        } else {
            let numerator: i64 = s
                .parse()
                .map_err(|_| InterchangeError::InvalidRationalTime(raw.to_owned()))?;
            Ok(Self {
                numerator,
                denominator: 1,
            })
        }
    }
}

impl fmt::Display for FcpxmlTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.numerator == 0 {
            f.write_str("0s")
        } else if self.denominator == 1 {
            write!(f, "{}s", self.numerator)
        } else {
            write!(f, "{}/{}s", self.numerator, self.denominator)
        }
    }
}

/// Timecode format attribute (`tcFormat="DF|NDF"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TcFormat {
    Df,
    Ndf,
}

impl TcFormat {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Df => "DF",
            Self::Ndf => "NDF",
        }
    }

    pub fn parse(s: &str) -> Result<Self> {
        match s {
            "DF" => Ok(Self::Df),
            "NDF" => Ok(Self::Ndf),
            other => Err(InterchangeError::FcpxmlParse(format!(
                "invalid tcFormat: {other}"
            ))),
        }
    }
}

/// Explicit audio stem role (`role="dialogue|music|effects"` or custom role).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AudioRole {
    Dialogue,
    Music,
    Effects,
    Custom(String),
}

impl AudioRole {
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Dialogue => "dialogue",
            Self::Music => "music",
            Self::Effects => "effects",
            Self::Custom(s) => s.as_str(),
        }
    }

    #[must_use]
    pub fn parse(s: &str) -> Self {
        match s {
            "dialogue" => Self::Dialogue,
            "music" => Self::Music,
            "effects" => Self::Effects,
            other => Self::Custom(other.to_owned()),
        }
    }
}

/// `<format>` resource entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatResource {
    pub id: String,
    pub name: String,
    pub frame_duration: FcpxmlTime,
    pub width: u32,
    pub height: u32,
}

/// `<asset>` resource entry with `<media-rep kind="original-media" src="..."/>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetResource {
    pub id: String,
    pub name: String,
    pub start: FcpxmlTime,
    pub duration: FcpxmlTime,
    pub has_video: bool,
    pub has_audio: bool,
    pub format_ref: Option<String>,
    pub src: String,
}

/// `<media>` resource entry holding a compound sequence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaResource {
    pub id: String,
    pub name: String,
    pub sequence: Sequence,
}

/// `<resources>` container.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Resources {
    pub formats: Vec<FormatResource>,
    pub assets: Vec<AssetResource>,
    pub media: Vec<MediaResource>,
}

/// `<marker>` element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FcpxmlMarker {
    pub start: FcpxmlTime,
    pub duration: FcpxmlTime,
    pub value: String,
    pub note: Option<String>,
}

/// `<chapter-marker>` element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChapterMarker {
    pub start: FcpxmlTime,
    pub duration: FcpxmlTime,
    pub value: String,
    pub poster_offset: FcpxmlTime,
    pub note: Option<String>,
}

/// `<asset-clip>` element on the primary spine or a positive/negative lane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetClip {
    pub asset_ref: String,
    pub name: String,
    pub offset: FcpxmlTime,
    pub start: FcpxmlTime,
    pub duration: FcpxmlTime,
    pub lane: Option<i32>,
    pub tc_format: Option<TcFormat>,
    pub lane_items: Vec<SpineItem>,
    pub markers: Vec<FcpxmlMarker>,
    pub chapter_markers: Vec<ChapterMarker>,
}

/// `<gap>` element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GapClip {
    pub name: String,
    pub offset: FcpxmlTime,
    pub start: FcpxmlTime,
    pub duration: FcpxmlTime,
    pub lane_items: Vec<SpineItem>,
    pub markers: Vec<FcpxmlMarker>,
    pub chapter_markers: Vec<ChapterMarker>,
}

/// Compound `<ref-clip>` referencing a `<media>` resource.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefClip {
    pub media_ref: String,
    pub name: String,
    pub offset: FcpxmlTime,
    pub start: FcpxmlTime,
    pub duration: FcpxmlTime,
    pub lane: Option<i32>,
    pub lane_items: Vec<SpineItem>,
    pub markers: Vec<FcpxmlMarker>,
    pub chapter_markers: Vec<ChapterMarker>,
}

/// `<audio>` stem element with explicit role and optional lane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioClip {
    pub asset_ref: String,
    pub name: String,
    pub offset: FcpxmlTime,
    pub start: FcpxmlTime,
    pub duration: FcpxmlTime,
    pub lane: Option<i32>,
    pub role: AudioRole,
    pub markers: Vec<FcpxmlMarker>,
    pub chapter_markers: Vec<ChapterMarker>,
}

/// `<transition>` element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionClip {
    pub name: String,
    pub offset: FcpxmlTime,
    pub duration: FcpxmlTime,
}

/// Item inside a `<spine>` or attached to a clip via `lane`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpineItem {
    AssetClip(AssetClip),
    Gap(GapClip),
    RefClip(RefClip),
    Audio(AudioClip),
    Transition(TransitionClip),
}

/// `<sequence>` element with `<spine>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sequence {
    pub format_ref: String,
    pub duration: FcpxmlTime,
    pub tc_start: FcpxmlTime,
    pub tc_format: TcFormat,
    pub audio_layout: Option<String>,
    pub audio_rate: Option<String>,
    pub spine: Vec<SpineItem>,
}

/// Complete FCPXML 1.11 document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FcpxmlDocument {
    pub version: String,
    pub resources: Resources,
    pub event_name: String,
    pub project_name: String,
    pub sequence: Sequence,
}

impl FcpxmlDocument {
    /// Serializes this document to formatted FCPXML 1.11 XML.
    pub fn to_xml(&self) -> Result<String> {
        write_fcpxml(self)
    }

    /// Parses an FCPXML 1.11 document from XML text.
    pub fn from_xml(xml: &str) -> Result<Self> {
        parse_fcpxml(xml)
    }
}
