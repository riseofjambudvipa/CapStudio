// SPDX-License-Identifier: Apache-2.0

//! CapStudio Interchange — Zero-GPL SMPTE ST 12-1 timecode, OpenTimelineIO (`.otio`),
//! and FCPXML 1.11 / DaVinci Resolve conform interchange.

pub mod error;
pub mod fcpxml;
mod fcpxml_parser;
mod fcpxml_writer;
pub mod otio;
mod otio_types;
pub mod timecode;

pub use error::{InterchangeError, Result};
pub use fcpxml::{
    AssetClip, AssetResource, AudioClip, AudioRole, ChapterMarker, FcpxmlDocument, FcpxmlMarker,
    FcpxmlTime, FormatResource, GapClip, MediaResource, RefClip, Resources, Sequence, SpineItem,
    TcFormat, TransitionClip,
};
pub use otio::{
    CAPSTUDIO_METADATA_KEY, Clip, Composable, ExternalReference, Gap, Marker, MediaReference,
    MetadataMap, MissingReference, RationalTime, Stack, TimeRange, Timeline, Track, TrackKind,
    Transition,
};
pub use timecode::{Timebase, Timecode};
