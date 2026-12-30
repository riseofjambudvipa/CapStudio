// SPDX-License-Identifier: Apache-2.0

//! ITU-R BS.2076 ADM referential validator and RIFF/WAVE `axml`/`chna` embed/extract helpers.

use std::collections::HashSet;

use crate::adm_axml::{decode_axml, encode_axml};
use crate::adm_chna::{decode_chna, encode_chna};
use crate::adm_types::{
    AdmChnaChunk, AdmDocument, AdmPosition, AdmValidationIssue, AdmValidationReport,
};
use crate::error::InterchangeError;

fn adm_err(msg: impl Into<String>) -> InterchangeError {
    InterchangeError::FcpxmlParse(format!("ADM axml: {}", msg.into()))
}

fn push_issue(issues: &mut Vec<AdmValidationIssue>, code: &str, severity: &str, msg: String) {
    issues.push(AdmValidationIssue {
        code: code.to_string(),
        severity: severity.to_string(),
        message: msg,
    });
}

/// Validates full referential integrity, IDs, gain, and spatial bounds of an [`AdmDocument`].
#[must_use]
pub fn validate_adm(doc: &AdmDocument) -> AdmValidationReport {
    let mut issues = Vec::new();
    let content_ids: HashSet<&str> = doc.contents.iter().map(|c| c.id.as_str()).collect();
    let object_ids: HashSet<&str> = doc.objects.iter().map(|o| o.id.as_str()).collect();
    let pack_ids: HashSet<&str> = doc.pack_formats.iter().map(|p| p.id.as_str()).collect();
    let chan_ids: HashSet<&str> = doc.channel_formats.iter().map(|c| c.id.as_str()).collect();
    let uid_ids: HashSet<&str> = doc.track_uids.iter().map(|u| u.id.as_str()).collect();
    let chna_uids: HashSet<&str> = doc.chna.audio_ids.iter().map(|a| a.uid.as_str()).collect();

    for p in &doc.programmes {
        if p.id.is_empty() {
            push_issue(
                &mut issues,
                "EMPTY_ID",
                "error",
                "audioProgramme has empty ID".into(),
            );
        }
        for r in &p.content_refs {
            if !content_ids.contains(r.as_str()) {
                push_issue(
                    &mut issues,
                    "BROKEN_CONTENT_REF",
                    "error",
                    format!("programme '{}' references missing content '{r}'", p.id),
                );
            }
        }
    }
    for c in &doc.contents {
        if c.id.is_empty() {
            push_issue(
                &mut issues,
                "EMPTY_ID",
                "error",
                "audioContent has empty ID".into(),
            );
        }
        for r in &c.object_refs {
            if !object_ids.contains(r.as_str()) {
                push_issue(
                    &mut issues,
                    "BROKEN_OBJECT_REF",
                    "error",
                    format!("content '{}' references missing object '{r}'", c.id),
                );
            }
        }
    }
    for o in &doc.objects {
        if o.id.is_empty() {
            push_issue(
                &mut issues,
                "EMPTY_ID",
                "error",
                "audioObject has empty ID".into(),
            );
        }
        for r in &o.pack_format_refs {
            if !pack_ids.contains(r.as_str()) {
                push_issue(
                    &mut issues,
                    "BROKEN_PACK_REF",
                    "error",
                    format!("object '{}' references missing pack '{r}'", o.id),
                );
            }
        }
        for r in &o.track_uid_refs {
            if !uid_ids.contains(r.as_str()) {
                push_issue(
                    &mut issues,
                    "BROKEN_TRACK_UID_REF",
                    "error",
                    format!("object '{}' references missing trackUid '{r}'", o.id),
                );
            }
        }
    }
    for pk in &doc.pack_formats {
        if pk.id.is_empty() {
            push_issue(
                &mut issues,
                "EMPTY_ID",
                "error",
                "audioPackFormat has empty ID".into(),
            );
        }
        for r in &pk.channel_format_refs {
            if !chan_ids.contains(r.as_str()) {
                push_issue(
                    &mut issues,
                    "BROKEN_CHANNEL_REF",
                    "error",
                    format!("pack '{}' references missing channelFormat '{r}'", pk.id),
                );
            }
        }
    }
    for cf in &doc.channel_formats {
        if cf.id.is_empty() {
            push_issue(
                &mut issues,
                "EMPTY_ID",
                "error",
                "audioChannelFormat has empty ID".into(),
            );
        }
        for b in &cf.blocks {
            if b.id.is_empty() {
                push_issue(
                    &mut issues,
                    "EMPTY_ID",
                    "error",
                    format!("block in '{}' has empty ID", cf.id),
                );
            }
            if !b.gain.is_finite() || b.gain < 0.0 {
                push_issue(
                    &mut issues,
                    "INVALID_GAIN",
                    "error",
                    format!("block '{}' has invalid gain {}", b.id, b.gain),
                );
            }
            match b.position {
                AdmPosition::Polar(pol) => {
                    if !pol.azimuth.is_finite() || !(-180.0..=180.0).contains(&pol.azimuth) {
                        push_issue(
                            &mut issues,
                            "POLAR_OUT_OF_RANGE",
                            "error",
                            format!("block '{}' azimuth {} out of [-180, 180]", b.id, pol.azimuth),
                        );
                    }
                    if !pol.elevation.is_finite() || !(-90.0..=90.0).contains(&pol.elevation) {
                        push_issue(
                            &mut issues,
                            "POLAR_OUT_OF_RANGE",
                            "error",
                            format!(
                                "block '{}' elevation {} out of [-90, 90]",
                                b.id, pol.elevation
                            ),
                        );
                    }
                    if !pol.distance.is_finite() || !(0.0..=1.0).contains(&pol.distance) {
                        push_issue(
                            &mut issues,
                            "POLAR_OUT_OF_RANGE",
                            "error",
                            format!("block '{}' distance {} out of [0, 1]", b.id, pol.distance),
                        );
                    }
                }
                AdmPosition::Cartesian(cart) => {
                    for (axis, val) in [("x", cart.x), ("y", cart.y), ("z", cart.z)] {
                        if !val.is_finite() || !(-1.0..=1.0).contains(&val) {
                            push_issue(
                                &mut issues,
                                "CARTESIAN_OUT_OF_RANGE",
                                "error",
                                format!("block '{}' {axis} {val} out of [-1, 1]", b.id),
                            );
                        }
                    }
                }
            }
        }
    }
    for u in &doc.track_uids {
        if u.id.is_empty() {
            push_issue(
                &mut issues,
                "EMPTY_ID",
                "error",
                "audioTrackUID has empty ID".into(),
            );
        }
        if !pack_ids.contains(u.pack_format_ref.as_str()) {
            push_issue(
                &mut issues,
                "BROKEN_PACK_REF",
                "error",
                format!(
                    "trackUid '{}' references missing pack '{}'",
                    u.id, u.pack_format_ref
                ),
            );
        }
        if !chna_uids.contains(u.id.as_str()) {
            push_issue(
                &mut issues,
                "MISSING_CHNA_UID",
                "error",
                format!("trackUid '{}' missing from chna chunk", u.id),
            );
        }
    }
    if usize::from(doc.chna.num_uids) != doc.chna.audio_ids.len() {
        push_issue(
            &mut issues,
            "CHNA_COUNT_MISMATCH",
            "error",
            format!(
                "chna.num_uids {} != audio_ids.len() {}",
                doc.chna.num_uids,
                doc.chna.audio_ids.len()
            ),
        );
    }
    for a in &doc.chna.audio_ids {
        if !uid_ids.contains(a.uid.as_str()) {
            push_issue(
                &mut issues,
                "CHNA_UNKNOWN_UID",
                "error",
                format!("chna UID '{}' not defined in axml", a.uid),
            );
        }
        if !pack_ids.contains(a.pack_ref.as_str()) {
            push_issue(
                &mut issues,
                "CHNA_UNKNOWN_PACK",
                "error",
                format!("chna pack_ref '{}' not defined in axml", a.pack_ref),
            );
        }
    }
    let valid = !issues.iter().any(|i| i.severity == "error");
    AdmValidationReport {
        valid,
        programme_count: doc.programmes.len(),
        object_count: doc.objects.len(),
        track_uid_count: doc.track_uids.len(),
        chna_uid_count: doc.chna.audio_ids.len(),
        issues,
    }
}

const MAX_ADM_RIFF_WAV_BYTES: usize = 64 * 1024 * 1024;

fn validate_riff_wave(wav_bytes: &[u8]) -> Result<(), InterchangeError> {
    if wav_bytes.len() > MAX_ADM_RIFF_WAV_BYTES {
        return Err(adm_err("RIFF/WAVE input exceeds 64 MiB safety limit"));
    }
    if wav_bytes.len() < 12 || &wav_bytes[0..4] != b"RIFF" || &wav_bytes[8..12] != b"WAVE" {
        return Err(adm_err("input is not a valid RIFF/WAVE container"));
    }
    Ok(())
}

fn append_chunk(out: &mut Vec<u8>, id: &[u8; 4], payload: &[u8]) -> Result<(), InterchangeError> {
    let size = u32::try_from(payload.len()).map_err(|_| adm_err("chunk exceeds u32 size"))?;
    out.extend_from_slice(id);
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(payload);
    if !payload.len().is_multiple_of(2) {
        out.push(0);
    }
    Ok(())
}

/// Embeds ADM `axml` and `chna` chunks into a RIFF/WAVE byte buffer, replacing any prior ones.
pub fn embed_adm_in_wav_bytes(
    wav_bytes: &[u8],
    doc: &AdmDocument,
) -> Result<Vec<u8>, InterchangeError> {
    validate_riff_wave(wav_bytes)?;
    let axml = encode_axml(doc)?;
    let chna = encode_chna(&doc.chna)?;
    let cap = wav_bytes.len().checked_add(axml.len()).and_then(|v| v.checked_add(chna.len())).and_then(|v| v.checked_add(32))
        .ok_or_else(|| adm_err("WAV output buffer capacity overflow"))?;
    let mut out = Vec::new();
    out.try_reserve_exact(cap).map_err(|_| adm_err("WAV output buffer allocation failed"))?;
    out.extend_from_slice(&wav_bytes[0..12]);

    let mut pos = 12usize;
    while pos + 8 <= wav_bytes.len() {
        let id = &wav_bytes[pos..pos + 4];
        let size = u32::from_le_bytes([
            wav_bytes[pos + 4],
            wav_bytes[pos + 5],
            wav_bytes[pos + 6],
            wav_bytes[pos + 7],
        ]) as usize;
        let payload_end = pos
            .checked_add(8)
            .and_then(|v| v.checked_add(size))
            .ok_or_else(|| adm_err("chunk offset overflow"))?;
        if payload_end > wav_bytes.len() {
            return Err(adm_err("truncated RIFF chunk"));
        }
        let next = payload_end + (size & 1);
        if id != b"axml" && id != b"chna" {
            let chunk_id: [u8; 4] = [id[0], id[1], id[2], id[3]];
            append_chunk(&mut out, &chunk_id, &wav_bytes[pos + 8..payload_end])?;
        }
        pos = next.min(wav_bytes.len());
    }
    append_chunk(&mut out, b"axml", axml.as_bytes())?;
    append_chunk(&mut out, b"chna", &chna)?;
    let riff_size = u32::try_from(out.len() - 8).map_err(|_| adm_err("RIFF size exceeds u32"))?;
    out[4..8].copy_from_slice(&riff_size.to_le_bytes());
    Ok(out)
}

/// Extracts and decodes ADM `axml` and `chna` chunks from a RIFF/WAVE byte buffer.
pub fn extract_adm_from_wav_bytes(wav_bytes: &[u8]) -> Result<AdmDocument, InterchangeError> {
    validate_riff_wave(wav_bytes)?;
    let mut axml_slice: Option<&[u8]> = None;
    let mut chna_slice: Option<&[u8]> = None;
    let mut pos = 12usize;
    while pos + 8 <= wav_bytes.len() {
        let id = &wav_bytes[pos..pos + 4];
        let size = u32::from_le_bytes([
            wav_bytes[pos + 4],
            wav_bytes[pos + 5],
            wav_bytes[pos + 6],
            wav_bytes[pos + 7],
        ]) as usize;
        let payload_end = pos
            .checked_add(8)
            .and_then(|v| v.checked_add(size))
            .ok_or_else(|| adm_err("chunk offset overflow"))?;
        if payload_end > wav_bytes.len() {
            return Err(adm_err("truncated RIFF chunk"));
        }
        if id == b"axml" {
            if axml_slice.is_some() { return Err(adm_err("duplicate 'axml' chunk in WAV")); }
            axml_slice = Some(&wav_bytes[pos + 8..payload_end]);
        } else if id == b"chna" {
            if chna_slice.is_some() { return Err(adm_err("duplicate 'chna' chunk in WAV")); }
            chna_slice = Some(&wav_bytes[pos + 8..payload_end]);
        }
        pos = (payload_end + (size & 1)).min(wav_bytes.len());
    }
    let axml_bytes = axml_slice.ok_or_else(|| adm_err("missing 'axml' chunk in WAV"))?;
    let chna_bytes = chna_slice.ok_or_else(|| adm_err("missing 'chna' chunk in WAV"))?;
    let xml = std::str::from_utf8(axml_bytes)
        .map_err(|e| adm_err(format!("axml chunk is not UTF-8: {e}")))?;
    let mut doc = decode_axml(xml)?;
    let chna: AdmChnaChunk = decode_chna(chna_bytes)?;
    doc.chna = chna;
    Ok(doc)
}
