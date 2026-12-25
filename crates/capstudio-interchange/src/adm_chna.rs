// SPDX-License-Identifier: Apache-2.0

//! ITU-R BS.2076 `chna` binary chunk encoder and decoder.
//!
//! Layout per ITU-R BS.2076-2 Section 6.2:
//! - 4-byte header: `numTracks: u16 LE`, `numUIDs: u16 LE`
//! - `numUIDs` records × 40 bytes each:
//!   - bytes `0..2`: `trackIndex: u16 LE` (1-based)
//!   - bytes `2..14`: `UID` (12 ASCII bytes, e.g. `ATU_00000001`)
//!   - bytes `14..28`: `trackRef` (14 ASCII bytes, e.g. `AT_00010001_01`)
//!   - bytes `28..39`: `packRef` (11 ASCII bytes, e.g. `AP_00010001`)
//!   - byte `39`: pad byte (`0x00`)

use crate::adm_types::{
    AdmAudioId, AdmChnaChunk, CHNA_AUDIO_ID_BYTES, CHNA_HEADER_BYTES, MAX_CHNA_UIDS,
};
use crate::error::InterchangeError;

const UID_WIDTH: usize = 12;
const TRACK_REF_WIDTH: usize = 14;
const PACK_REF_WIDTH: usize = 11;

fn adm_err(msg: impl Into<String>) -> InterchangeError {
    InterchangeError::FcpxmlParse(format!("ADM chna: {}", msg.into()))
}

fn write_ascii_field(
    out: &mut [u8],
    value: &str,
    field_name: &str,
) -> Result<(), InterchangeError> {
    if value.is_empty() {
        return Err(adm_err(format!("{field_name} must not be empty")));
    }
    if value.len() > out.len() {
        return Err(adm_err(format!(
            "{field_name} '{value}' exceeds fixed field width of {} bytes",
            out.len()
        )));
    }
    let bytes = value.as_bytes();
    if bytes.iter().any(|&b| b == 0 || !b.is_ascii()) {
        return Err(adm_err(format!(
            "{field_name} '{value}' contains non-ASCII or NUL byte"
        )));
    }
    out[..bytes.len()].copy_from_slice(bytes);
    for b in &mut out[bytes.len()..] {
        *b = 0;
    }
    Ok(())
}

fn read_ascii_field(slice: &[u8], field_name: &str) -> Result<String, InterchangeError> {
    let mut end = slice.len();
    let mut saw_nul = false;
    for (i, &b) in slice.iter().enumerate() {
        if b == 0 {
            if !saw_nul {
                end = i;
                saw_nul = true;
            }
        } else if saw_nul {
            return Err(adm_err(format!(
                "{field_name} contains embedded NUL before trailing byte"
            )));
        } else if !b.is_ascii() {
            return Err(adm_err(format!("{field_name} contains non-ASCII byte")));
        }
    }
    let text = std::str::from_utf8(&slice[..end])
        .map_err(|e| adm_err(format!("{field_name} is not valid ASCII/UTF-8: {e}")))?
        .trim_end_matches(' ')
        .to_string();
    if text.is_empty() {
        return Err(adm_err(format!("{field_name} must not be empty")));
    }
    Ok(text)
}

/// Encodes an [`AdmChnaChunk`] into its exact ITU-R BS.2076 binary layout.
pub fn encode_chna(chunk: &AdmChnaChunk) -> Result<Vec<u8>, InterchangeError> {
    if chunk.audio_ids.len() > MAX_CHNA_UIDS {
        return Err(adm_err(format!(
            "num_uids {} exceeds MAX_CHNA_UIDS ({MAX_CHNA_UIDS})",
            chunk.audio_ids.len()
        )));
    }
    if usize::from(chunk.num_uids) != chunk.audio_ids.len() {
        return Err(adm_err(format!(
            "num_uids ({}) does not match audio_ids.len() ({})",
            chunk.num_uids,
            chunk.audio_ids.len()
        )));
    }
    let total_bytes = CHNA_HEADER_BYTES
        .checked_add(chunk.audio_ids.len() * CHNA_AUDIO_ID_BYTES)
        .ok_or_else(|| adm_err("chna chunk size overflow"))?;
    let mut out = vec![0u8; total_bytes];
    out[0..2].copy_from_slice(&chunk.num_tracks.to_le_bytes());
    out[2..4].copy_from_slice(&chunk.num_uids.to_le_bytes());

    for (idx, item) in chunk.audio_ids.iter().enumerate() {
        if item.track_index == 0 {
            return Err(adm_err(format!(
                "audio_id[{idx}] has invalid track_index=0 (must be 1-based)"
            )));
        }
        let base = CHNA_HEADER_BYTES + idx * CHNA_AUDIO_ID_BYTES;
        let rec = &mut out[base..base + CHNA_AUDIO_ID_BYTES];
        rec[0..2].copy_from_slice(&item.track_index.to_le_bytes());
        write_ascii_field(&mut rec[2..2 + UID_WIDTH], &item.uid, "uid")?;
        write_ascii_field(
            &mut rec[14..14 + TRACK_REF_WIDTH],
            &item.track_ref,
            "track_ref",
        )?;
        write_ascii_field(&mut rec[28..28 + PACK_REF_WIDTH], &item.pack_ref, "pack_ref")?;
        rec[39] = 0;
    }
    Ok(out)
}

/// Decodes an ITU-R BS.2076 binary `chna` chunk payload (fail-closed on malformed input).
pub fn decode_chna(bytes: &[u8]) -> Result<AdmChnaChunk, InterchangeError> {
    if bytes.len() < CHNA_HEADER_BYTES {
        return Err(adm_err(format!(
            "truncated chna header: expected at least {CHNA_HEADER_BYTES} bytes, got {}",
            bytes.len()
        )));
    }
    let num_tracks = u16::from_le_bytes([bytes[0], bytes[1]]);
    let num_uids = u16::from_le_bytes([bytes[2], bytes[3]]);
    let count = usize::from(num_uids);
    if count > MAX_CHNA_UIDS {
        return Err(adm_err(format!(
            "num_uids {count} exceeds MAX_CHNA_UIDS ({MAX_CHNA_UIDS})"
        )));
    }
    let required = CHNA_HEADER_BYTES
        .checked_add(count * CHNA_AUDIO_ID_BYTES)
        .ok_or_else(|| adm_err("chna size overflow"))?;
    if bytes.len() < required {
        return Err(adm_err(format!(
            "truncated chna payload: expected {required} bytes for {count} UIDs, got {}",
            bytes.len()
        )));
    }

    let mut audio_ids = Vec::with_capacity(count);
    for idx in 0..count {
        let base = CHNA_HEADER_BYTES + idx * CHNA_AUDIO_ID_BYTES;
        let rec = &bytes[base..base + CHNA_AUDIO_ID_BYTES];
        let track_index = u16::from_le_bytes([rec[0], rec[1]]);
        if track_index == 0 {
            return Err(adm_err(format!(
                "record {idx} has invalid track_index=0 (must be 1-based)"
            )));
        }
        let uid = read_ascii_field(&rec[2..2 + UID_WIDTH], "uid")?;
        let track_ref = read_ascii_field(&rec[14..14 + TRACK_REF_WIDTH], "track_ref")?;
        let pack_ref = read_ascii_field(&rec[28..28 + PACK_REF_WIDTH], "pack_ref")?;
        audio_ids.push(AdmAudioId {
            track_index,
            uid,
            track_ref,
            pack_ref,
        });
    }
    Ok(AdmChnaChunk {
        num_tracks,
        num_uids,
        audio_ids,
    })
}
