// SPDX-License-Identifier: Apache-2.0

//! M24.5 — Broadcast Wave (`bext` v2, EBU Tech 3285) & Production Sound `iXML` Metadata Codec.
//!
//! Pure-Rust RIFF/WAVE chunk scanner & emitter with:
//! - Strict EBU Tech 3285 v2 602-byte fixed `bext` header + variable `CodingHistory`
//! - 64-bit `TimeReference` (`TimeReferenceLow` | `TimeReferenceHigh << 32`)
//! - SMPTE ST 330M 64-byte UMID and EBU R128 loudness fields (`0.01 LUFS/LU/dBTP`)
//! - `iXML` `<BWFXML>` production sound metadata via `quick-xml` (`PROJECT`, `SCENE`,
//!   `TAKE`, `TAPE`, `NOTE`, `SPEED/TIMECODE_RATE`, `TIMECODE_FLAG`, `TRACK_LIST/TRACK`)
//! - Fail-closed RIFF/WAVE bounds, even-byte pad handling, and `u32` overflow protection

use serde::{Deserialize, Serialize};

use crate::error::{InterchangeError, Result};

/// Fixed binary header size of an EBU Tech 3285 v2 `bext` chunk (before `CodingHistory`).
pub const BEXT_V2_FIXED_BYTES: usize = 602;
/// Maximum RIFF/WAVE container size accepted by the in-memory codec (`64 MiB`).
pub const MAX_RIFF_WAV_BYTES: usize = 64 * 1024 * 1024;

/// EBU Tech 3285 v2 Broadcast Audio Extension (`bext`) metadata chunk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BextV2Metadata {
    /// Free-text description (`<= 256` ASCII bytes).
    pub description: String,
    /// Originating recorder or studio (`<= 32` ASCII bytes).
    pub originator: String,
    /// Unique originator reference (`<= 32` ASCII bytes).
    pub originator_reference: String,
    /// Origination date (`YYYY-MM-DD`, `<= 10` ASCII bytes).
    pub origination_date: String,
    /// Origination time (`HH:MM:SS`, `<= 8` ASCII bytes).
    pub origination_time: String,
    /// 64-bit sample count since midnight (`TimeReferenceLow | TimeReferenceHigh << 32`).
    pub time_reference: u64,
    /// BWF version (`2` for EBU Tech 3285 v2).
    pub version: u16,
    /// SMPTE ST 330M 64-byte UMID encoded as lowercase hex (or empty when all zero).
    pub umid_hex: String,
    /// Integrated loudness in `0.01 LUFS` units (e.g. `-2300` = `-23.00 LUFS`).
    pub loudness_value: i16,
    /// Loudness range in `0.01 LU` units.
    pub loudness_range: i16,
    /// Maximum true peak in `0.01 dBTP` units.
    pub max_true_peak_level: i16,
    /// Maximum momentary loudness in `0.01 LUFS` units.
    pub max_momentary_loudness: i16,
    /// Maximum short-term loudness in `0.01 LUFS` units.
    pub max_short_term_loudness: i16,
    /// Variable-length `CodingHistory` text following the 602-byte fixed header.
    pub coding_history: String,
}

impl Default for BextV2Metadata {
    fn default() -> Self {
        Self {
            description: String::new(),
            originator: "CapStudio".to_string(),
            originator_reference: String::new(),
            origination_date: "2026-01-01".to_string(),
            origination_time: "00:00:00".to_string(),
            time_reference: 0,
            version: 2,
            umid_hex: String::new(),
            loudness_value: 0,
            loudness_range: 0,
            max_true_peak_level: 0,
            max_momentary_loudness: 0,
            max_short_term_loudness: 0,
            coding_history: String::new(),
        }
    }
}

/// Single polyphonic track entry inside an `iXML` `<TRACK_LIST>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IxmlTrack {
    /// 1-based channel index.
    pub channel_index: u32,
    /// 1-based interleave index.
    pub interleave_index: u32,
    /// Human-readable track name (e.g. `"Boom 1"`, `"Lav Sarah"`).
    pub name: String,
    /// Production sound function/role (e.g. `"Boom"`, `"Dialogue"`).
    pub function: String,
}

/// Production sound `iXML` (`<BWFXML>`) metadata chunk.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct IxmlMetadata {
    /// Project / production title (`<PROJECT>`).
    pub project: String,
    /// Scene identifier (`<SCENE>`).
    pub scene: String,
    /// Take number/identifier (`<TAKE>`).
    pub take: String,
    /// Sound roll / tape identifier (`<TAPE>`).
    pub tape: String,
    /// Production sound notes (`<NOTE>`).
    pub note: String,
    /// Rational timecode rate string inside `<SPEED><TIMECODE_RATE>` (e.g. `"24000/1001"`).
    pub timecode_rate: String,
    /// Drop-frame flag inside `<SPEED><TIMECODE_FLAG>` (`"NDF"` or `"DF"`).
    pub timecode_flag: String,
    /// Polyphonic track list (`<TRACK_LIST><TRACK>`).
    pub tracks: Vec<IxmlTrack>,
}

/// Parsed Broadcast Wave metadata summary returned by `parse_bwf_wav_bytes`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BwfWavMetadata {
    /// Parsed `bext` chunk if present.
    pub bext: Option<BextV2Metadata>,
    /// Parsed `iXML` chunk if present.
    pub ixml: Option<IxmlMetadata>,
    /// Ordered list of all RIFF FourCC chunk IDs discovered in the container.
    pub chunk_ids: Vec<String>,
    /// Total container size in bytes.
    pub total_bytes: usize,
}

pub(crate) fn bwf_err(msg: impl Into<String>) -> InterchangeError {
    InterchangeError::FcpxmlParse(format!("BWF/iXML: {}", msg.into()))
}

fn read_ascii_fixed(slice: &[u8]) -> String {
    let end = slice.iter().position(|&b| b == 0).unwrap_or(slice.len());
    String::from_utf8_lossy(&slice[..end]).trim_end().to_string()
}

fn write_ascii_fixed(dst: &mut [u8], value: &str, field: &str) -> Result<()> {
    let bytes = value.as_bytes();
    if bytes.len() > dst.len() {
        return Err(bwf_err(format!(
            "bext.{field} length {} exceeds {} bytes",
            bytes.len(),
            dst.len()
        )));
    }
    dst.fill(0);
    dst[..bytes.len()].copy_from_slice(bytes);
    Ok(())
}

fn parse_umid_hex(hex: &str) -> Result<[u8; 64]> {
    let mut out = [0u8; 64];
    let trimmed = hex.trim();
    if trimmed.is_empty() {
        return Ok(out);
    }
    if trimmed.len() > 128 || !trimmed.len().is_multiple_of(2) {
        return Err(bwf_err(
            "umid_hex must be an even-length hex string of at most 128 characters",
        ));
    }
    for (i, pair) in trimmed.as_bytes().as_chunks::<2>().0.iter().enumerate() {
        let s = std::str::from_utf8(pair).map_err(|_| bwf_err("umid_hex must be ASCII hex"))?;
        out[i] = u8::from_str_radix(s, 16)
            .map_err(|_| bwf_err(format!("invalid hex byte '{s}' in umid_hex")))?;
    }
    Ok(out)
}

fn encode_umid_hex(umid: &[u8]) -> String {
    if umid.iter().all(|&b| b == 0) {
        return String::new();
    }
    let mut s = String::with_capacity(umid.len() * 2);
    for &b in umid {
        use std::fmt::Write as _;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

/// Encodes an EBU Tech 3285 v2 `bext` chunk payload (602 fixed bytes + `CodingHistory`).
pub fn encode_bext_v2(meta: &BextV2Metadata) -> Result<Vec<u8>> {
    let mut buf = vec![0u8; BEXT_V2_FIXED_BYTES];
    write_ascii_fixed(&mut buf[0..256], &meta.description, "description")?;
    write_ascii_fixed(&mut buf[256..288], &meta.originator, "originator")?;
    write_ascii_fixed(
        &mut buf[288..320],
        &meta.originator_reference,
        "originator_reference",
    )?;
    write_ascii_fixed(&mut buf[320..330], &meta.origination_date, "origination_date")?;
    write_ascii_fixed(&mut buf[330..338], &meta.origination_time, "origination_time")?;

    let low = (meta.time_reference & 0xFFFF_FFFF) as u32;
    let high = (meta.time_reference >> 32) as u32;
    buf[338..342].copy_from_slice(&low.to_le_bytes());
    buf[342..346].copy_from_slice(&high.to_le_bytes());
    buf[346..348].copy_from_slice(&meta.version.to_le_bytes());

    let umid = parse_umid_hex(&meta.umid_hex)?;
    buf[348..412].copy_from_slice(&umid);

    buf[412..414].copy_from_slice(&meta.loudness_value.to_le_bytes());
    buf[414..416].copy_from_slice(&meta.loudness_range.to_le_bytes());
    buf[416..418].copy_from_slice(&meta.max_true_peak_level.to_le_bytes());
    buf[418..420].copy_from_slice(&meta.max_momentary_loudness.to_le_bytes());
    buf[420..422].copy_from_slice(&meta.max_short_term_loudness.to_le_bytes());
    // 422..602 Reserved (180 zero bytes).

    if !meta.coding_history.is_empty() {
        buf.extend_from_slice(meta.coding_history.as_bytes());
    }
    Ok(buf)
}

/// Decodes an EBU Tech 3285 `bext` chunk payload (fails closed if `< 602` bytes).
pub fn decode_bext_v2(bytes: &[u8]) -> Result<BextV2Metadata> {
    if bytes.len() < BEXT_V2_FIXED_BYTES {
        return Err(bwf_err(format!(
            "bext chunk too small: {} bytes (minimum {BEXT_V2_FIXED_BYTES})",
            bytes.len()
        )));
    }
    let read_u32 = |off: usize| -> u32 {
        u32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
    };
    let read_u16 = |off: usize| -> u16 { u16::from_le_bytes([bytes[off], bytes[off + 1]]) };
    let read_i16 = |off: usize| -> i16 { i16::from_le_bytes([bytes[off], bytes[off + 1]]) };

    let low = u64::from(read_u32(338));
    let high = u64::from(read_u32(342));
    let version = read_u16(346);
    if version > 2 {
        return Err(bwf_err(format!("unsupported bext version {version}")));
    }
    let (lv, lr, mtp, mml, mstl) = if version >= 2 {
        (
            read_i16(412),
            read_i16(414),
            read_i16(416),
            read_i16(418),
            read_i16(420),
        )
    } else {
        (0, 0, 0, 0, 0)
    };

    let history_raw = &bytes[BEXT_V2_FIXED_BYTES..];
    let hist_end = history_raw
        .iter()
        .position(|&b| b == 0)
        .unwrap_or(history_raw.len());
    let coding_history = String::from_utf8_lossy(&history_raw[..hist_end]).to_string();

    Ok(BextV2Metadata {
        description: read_ascii_fixed(&bytes[0..256]),
        originator: read_ascii_fixed(&bytes[256..288]),
        originator_reference: read_ascii_fixed(&bytes[288..320]),
        origination_date: read_ascii_fixed(&bytes[320..330]),
        origination_time: read_ascii_fixed(&bytes[330..338]),
        time_reference: (high << 32) | low,
        version,
        umid_hex: encode_umid_hex(&bytes[348..412]),
        loudness_value: lv,
        loudness_range: lr,
        max_true_peak_level: mtp,
        max_momentary_loudness: mml,
        max_short_term_loudness: mstl,
        coding_history,
    })
}

/// Serializes `IxmlMetadata` into a canonical UTF-8 `<BWFXML>` payload via `quick-xml`.
pub fn encode_ixml(meta: &IxmlMetadata) -> Result<Vec<u8>> {
    crate::bwf_ixml_xml::encode_ixml_impl(meta)
}

/// Parses an `iXML` `<BWFXML>` chunk payload via `quick-xml` (fail-closed on malformed XML).
pub fn decode_ixml(bytes: &[u8]) -> Result<IxmlMetadata> {
    crate::bwf_ixml_xml::decode_ixml_impl(bytes)
}

fn push_riff_chunk(out: &mut Vec<u8>, id: &[u8; 4], payload: &[u8]) -> Result<()> {
    let size = u32::try_from(payload.len())
        .map_err(|_| bwf_err("chunk payload exceeds u32 RIFF limit"))?;
    out.extend_from_slice(id);
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(payload);
    if payload.len() & 1 == 1 {
        out.push(0);
    }
    Ok(())
}

/// Builds a minimal valid RIFF/WAVE Broadcast Wave file containing `fmt `, `bext`, `iXML`, and `data`.
pub fn emit_bwf_wav_bytes(
    bext: Option<&BextV2Metadata>,
    ixml: Option<&IxmlMetadata>,
    sample_rate_hz: u32,
    channels: u16,
    pcm_data: &[u8],
) -> Result<Vec<u8>> {
    if sample_rate_hz == 0 || channels == 0 {
        return Err(bwf_err("sample_rate_hz and channels must be > 0"));
    }
    let mut body = Vec::with_capacity(1024 + pcm_data.len());
    body.extend_from_slice(b"WAVE");

    // Standard 16-byte PCM fmt chunk (16-bit LE).
    let mut fmt_chunk = [0u8; 16];
    let bits_per_sample: u16 = 16;
    let block_align = channels
        .checked_mul(bits_per_sample / 8)
        .ok_or_else(|| bwf_err("block_align overflow"))?;
    let byte_rate = sample_rate_hz
        .checked_mul(u32::from(block_align))
        .ok_or_else(|| bwf_err("byte_rate overflow"))?;
    fmt_chunk[0..2].copy_from_slice(&1u16.to_le_bytes());
    fmt_chunk[2..4].copy_from_slice(&channels.to_le_bytes());
    fmt_chunk[4..8].copy_from_slice(&sample_rate_hz.to_le_bytes());
    fmt_chunk[8..12].copy_from_slice(&byte_rate.to_le_bytes());
    fmt_chunk[12..14].copy_from_slice(&block_align.to_le_bytes());
    fmt_chunk[14..16].copy_from_slice(&bits_per_sample.to_le_bytes());
    push_riff_chunk(&mut body, b"fmt ", &fmt_chunk)?;

    if let Some(b) = bext {
        let payload = encode_bext_v2(b)?;
        push_riff_chunk(&mut body, b"bext", &payload)?;
    }
    if let Some(x) = ixml {
        let payload = encode_ixml(x)?;
        push_riff_chunk(&mut body, b"iXML", &payload)?;
    }
    push_riff_chunk(&mut body, b"data", pcm_data)?;

    let riff_size = u32::try_from(body.len())
        .map_err(|_| bwf_err("RIFF container exceeds u32 size limit"))?;
    let mut out = Vec::with_capacity(8 + body.len());
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_size.to_le_bytes());
    out.extend_from_slice(&body);
    if out.len() > MAX_RIFF_WAV_BYTES {
        return Err(bwf_err("emitted RIFF/WAVE exceeds MAX_RIFF_WAV_BYTES"));
    }
    Ok(out)
}

/// Scans a RIFF/WAVE container and extracts `bext` v2 and `iXML` metadata (fail-closed on truncation/overflow).
pub fn parse_bwf_wav_bytes(bytes: &[u8]) -> Result<BwfWavMetadata> {
    if bytes.len() < 12 {
        return Err(bwf_err("RIFF/WAVE buffer shorter than 12-byte header"));
    }
    if bytes.len() > MAX_RIFF_WAV_BYTES {
        return Err(bwf_err(format!(
            "RIFF/WAVE buffer {} exceeds {MAX_RIFF_WAV_BYTES} bytes",
            bytes.len()
        )));
    }
    if &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(bwf_err("missing RIFF/WAVE container magic header"));
    }
    let riff_size = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;
    let riff_end = 8usize
        .checked_add(riff_size)
        .ok_or_else(|| bwf_err("RIFF size overflow"))?;
    if riff_end > bytes.len() || riff_end < 12 {
        return Err(bwf_err(format!(
            "truncated RIFF/WAVE: header declares {riff_end} bytes, buffer has {}",
            bytes.len()
        )));
    }

    let mut offset = 12usize;
    let mut bext = None;
    let mut ixml = None;
    let mut chunk_ids = Vec::new();

    while offset < riff_end {
        let header_end = offset
            .checked_add(8)
            .ok_or_else(|| bwf_err("chunk header offset overflow"))?;
        if header_end > riff_end {
            return Err(bwf_err("truncated RIFF chunk header"));
        }
        let id = &bytes[offset..offset + 4];
        let chunk_size = u32::from_le_bytes([
            bytes[offset + 4],
            bytes[offset + 5],
            bytes[offset + 6],
            bytes[offset + 7],
        ]) as usize;
        let data_end = header_end
            .checked_add(chunk_size)
            .ok_or_else(|| bwf_err("chunk size overflow"))?;
        if data_end > riff_end {
            return Err(bwf_err(format!(
                "truncated chunk '{}': needs {} bytes, only {} remain",
                String::from_utf8_lossy(id),
                chunk_size,
                riff_end - header_end
            )));
        }
        let pad = chunk_size & 1;
        let next_offset = data_end
            .checked_add(pad)
            .ok_or_else(|| bwf_err("chunk pad offset overflow"))?;
        if next_offset > riff_end {
            return Err(bwf_err("truncated RIFF even-byte pad byte"));
        }

        let payload = &bytes[header_end..data_end];
        chunk_ids.push(String::from_utf8_lossy(id).to_string());
        if id == b"bext" {
            bext = Some(decode_bext_v2(payload)?);
        } else if id == b"iXML" {
            ixml = Some(decode_ixml(payload)?);
        }
        offset = next_offset;
    }

    Ok(BwfWavMetadata {
        bext,
        ixml,
        chunk_ids,
        total_bytes: bytes.len(),
    })
}
