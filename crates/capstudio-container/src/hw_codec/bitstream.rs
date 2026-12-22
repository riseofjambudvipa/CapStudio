// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Standards-compliant video bitstream adapters and validators for H.264 (`avcC`/Annex-B),
//! HEVC (`hvcC`), and AV1 OBU (`av1C`) with strict bounds and malformed-NAL rejection.

pub use super::bitstream_av1::*;

use crate::error::{ContainerError, ContainerResult};

/// Parsed summary of an ISO 14496-15 H.264 `AVCDecoderConfigurationRecord` (`avcC`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvccConfigSummary {
    #[doc = "H.264 `AVCProfileIndication` (e.g. `66` Baseline, `77` Main, `100` High)."] pub profile_idc: u8,
    #[doc = "H.264 `profile_compatibility` constraint flags."] pub profile_compatibility: u8,
    #[doc = "H.264 `AVCLevelIndication` (e.g. `31`, `40`, `51`)."] pub level_idc: u8,
    #[doc = "NAL length prefix size in bytes (`1`, `2`, or `4`)."] pub nal_length_size: u8,
    #[doc = "Extracted Sequence Parameter Set (SPS) NAL units."] pub sps_units: Vec<Vec<u8>>,
    #[doc = "Extracted Picture Parameter Set (PPS) NAL units."] pub pps_units: Vec<Vec<u8>>,
}

/// Parsed 2-byte HEVC NAL unit header and payload span.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HevcNalHeader {
    #[doc = "6-bit HEVC `nal_unit_type` (`0..=63`)."] pub nal_unit_type: u8,
    #[doc = "6-bit `nuh_layer_id`."] pub nuh_layer_id: u8,
    #[doc = "3-bit `nuh_temporal_id_plus1` (strictly `>= 1`)."] pub nuh_temporal_id_plus1: u8,
    #[doc = "Byte offset of this NAL unit within the packet buffer."] pub payload_offset: usize,
    #[doc = "Total NAL unit length in bytes (including the 2-byte header)."] pub payload_len: usize,
}

/// Parsed summary of an ISO 14496-15 HEVC `HEVCDecoderConfigurationRecord` (`hvcC`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HvccConfigSummary {
    #[doc = "2-bit `general_profile_space`."] pub profile_space: u8,
    #[doc = "`general_tier_flag` (`false` = Main, `true` = High)."] pub tier_flag: bool,
    #[doc = "5-bit `general_profile_idc` (e.g. `1` Main, `2` Main 10)."] pub profile_idc: u8,
    #[doc = "`general_level_idc` (30 * level, e.g. `120` = Level 4.0)."] pub level_idc: u8,
    #[doc = "NAL length prefix size in bytes (`1`, `2`, or `4`)."] pub nal_length_size: u8,
    #[doc = "Number of Video Parameter Set (VPS, type 32) NAL units."] pub vps_count: usize,
    #[doc = "Number of Sequence Parameter Set (SPS, type 33) NAL units."] pub sps_count: usize,
    #[doc = "Number of Picture Parameter Set (PPS, type 34) NAL units."] pub pps_count: usize,
    #[doc = "Total parameter-set NAL units parsed across all arrays."] pub total_nal_count: usize,
}

fn codec_err(msg: impl Into<String>) -> ContainerError {
    ContainerError::Mp4Codec(msg.into())
}

fn validate_nal_length_size(length_size: u8) -> ContainerResult<usize> {
    match length_size {
        1 | 2 | 4 => Ok(usize::from(length_size)),
        other => Err(ContainerError::InvalidArgument(format!(
            "unsupported NAL length_size {other}; expected 1, 2, or 4"
        ))),
    }
}

/// Converts an H.264 Annex-B (`00 00 01` / `00 00 00 01`) bitstream to AVCC length-prefixed format.
pub fn annex_b_to_avcc(annex_b: &[u8], length_size: u8) -> ContainerResult<Vec<u8>> {
    let len_bytes = validate_nal_length_size(length_size)?;
    if annex_b.is_empty() {
        return Err(codec_err("empty Annex-B bitstream"));
    }
    let first_sc_len = match_start_code(annex_b, 0)
        .ok_or_else(|| codec_err("Annex-B bitstream must begin with 00 00 01 or 00 00 00 01"))?;

    let mut out = Vec::with_capacity(annex_b.len() + 16);
    let mut cursor = first_sc_len;
    while cursor <= annex_b.len() {
        let mut next_sc_pos = annex_b.len();
        let mut next_sc_len = 0_usize;
        for scan in cursor..annex_b.len() {
            if let Some(sc_len) = match_start_code(annex_b, scan) {
                next_sc_pos = scan;
                next_sc_len = sc_len;
                break;
            }
        }
        let nal = &annex_b[cursor..next_sc_pos];
        if nal.is_empty() {
            return Err(codec_err("malformed Annex-B stream: empty NAL unit"));
        }
        validate_h264_nal_header(nal[0])?;
        write_nal_length(nal.len(), len_bytes, &mut out)?;
        out.extend_from_slice(nal);
        if next_sc_len == 0 {
            break;
        }
        cursor = next_sc_pos + next_sc_len;
        if cursor == annex_b.len() {
            return Err(codec_err("malformed Annex-B stream: trailing start code with empty NAL"));
        }
    }
    Ok(out)
}

/// Converts an AVCC length-prefixed H.264 packet to Annex-B (`00 00 00 01`) format.
pub fn avcc_to_annex_b(avcc: &[u8], length_size: u8) -> ContainerResult<Vec<u8>> {
    let len_bytes = validate_nal_length_size(length_size)?;
    if avcc.is_empty() {
        return Err(codec_err("empty AVCC packet"));
    }
    let mut out = Vec::with_capacity(avcc.len() + 16);
    let mut offset = 0_usize;
    while offset < avcc.len() {
        let nal = read_len_prefixed_nal(avcc, &mut offset, len_bytes, "AVCC")?;
        validate_h264_nal_header(nal[0])?;
        out.extend_from_slice(&[0x00, 0x00, 0x00, 0x01]);
        out.extend_from_slice(nal);
    }
    Ok(out)
}

/// Validates an AVCC length-prefixed H.264 packet and returns each NAL unit's 5-bit type.
pub fn validate_avcc_packet(avcc: &[u8], length_size: u8) -> ContainerResult<Vec<u8>> {
    let len_bytes = validate_nal_length_size(length_size)?;
    if avcc.is_empty() {
        return Err(codec_err("empty AVCC packet"));
    }
    let mut nal_types = Vec::new();
    let mut offset = 0_usize;
    while offset < avcc.len() {
        let nal = read_len_prefixed_nal(avcc, &mut offset, len_bytes, "AVCC")?;
        validate_h264_nal_header(nal[0])?;
        nal_types.push(nal[0] & 0x1F);
    }
    Ok(nal_types)
}

/// Parses and validates an H.264 `AVCDecoderConfigurationRecord` (`avcC`).
pub fn parse_avcc_config(avcc_payload: &[u8]) -> ContainerResult<AvccConfigSummary> {
    if avcc_payload.len() < 7 {
        return Err(codec_err("avcC configuration record shorter than 7 bytes"));
    }
    if avcc_payload[0] != 1 {
        return Err(codec_err(format!("unsupported avcC configurationVersion: {}", avcc_payload[0])));
    }
    let nal_length_size = (avcc_payload[4] & 0x03) + 1;
    let _ = validate_nal_length_size(nal_length_size)?;
    let num_sps = usize::from(avcc_payload[5] & 0x1F);
    if num_sps == 0 {
        return Err(codec_err("avcC requires at least one SPS NAL unit"));
    }
    let mut offset = 6_usize;
    let mut sps_units = Vec::with_capacity(num_sps);
    for _ in 0..num_sps {
        let nal = read_u16_prefixed_slice(avcc_payload, &mut offset, "avcC SPS")?;
        validate_h264_nal_header(nal[0])?;
        if (nal[0] & 0x1F) != 7 {
            return Err(codec_err(format!("avcC SPS entry has unexpected NAL type {}", nal[0] & 0x1F)));
        }
        sps_units.push(nal.to_vec());
    }
    if offset >= avcc_payload.len() {
        return Err(codec_err("truncated avcC before PPS count"));
    }
    let num_pps = usize::from(avcc_payload[offset]);
    offset += 1;
    if num_pps == 0 {
        return Err(codec_err("avcC requires at least one PPS NAL unit"));
    }
    let mut pps_units = Vec::with_capacity(num_pps);
    for _ in 0..num_pps {
        let nal = read_u16_prefixed_slice(avcc_payload, &mut offset, "avcC PPS")?;
        validate_h264_nal_header(nal[0])?;
        if (nal[0] & 0x1F) != 8 {
            return Err(codec_err(format!("avcC PPS entry has unexpected NAL type {}", nal[0] & 0x1F)));
        }
        pps_units.push(nal.to_vec());
    }
    Ok(AvccConfigSummary {
        profile_idc: avcc_payload[1],
        profile_compatibility: avcc_payload[2],
        level_idc: avcc_payload[3],
        nal_length_size,
        sps_units,
        pps_units,
    })
}

/// Parses and validates an HEVC `HEVCDecoderConfigurationRecord` (`hvcC`).
pub fn parse_hvcc_config(hvcc_payload: &[u8]) -> ContainerResult<HvccConfigSummary> {
    if hvcc_payload.len() < 23 { return Err(codec_err("hvcC configuration record shorter than 23 bytes")); }
    if hvcc_payload[0] != 1 { return Err(codec_err(format!("unsupported hvcC configurationVersion: {}", hvcc_payload[0]))); }
    let nal_length_size = (hvcc_payload[21] & 0x03) + 1;
    let _ = validate_nal_length_size(nal_length_size)?;
    let num_arrays = usize::from(hvcc_payload[22]);
    let (mut offset, mut vps_count, mut sps_count, mut pps_count, mut total_nal_count) = (23, 0, 0, 0, 0);

    for _ in 0..num_arrays {
        if offset + 3 > hvcc_payload.len() {
            return Err(codec_err("truncated hvcC NAL array header"));
        }
        let array_nal_type = hvcc_payload[offset] & 0x3F;
        let num_nalus = usize::from(u16::from_be_bytes([hvcc_payload[offset + 1], hvcc_payload[offset + 2]]));
        offset += 3;
        for _ in 0..num_nalus {
            let nal = read_u16_prefixed_slice(hvcc_payload, &mut offset, "hvcC NAL")?;
            let hdr = parse_hevc_nal_header(nal, 0)?;
            if hdr.nal_unit_type != array_nal_type {
                return Err(codec_err(format!(
                    "hvcC NAL type mismatch: array {array_nal_type}, header {}",
                    hdr.nal_unit_type
                )));
            }
            match hdr.nal_unit_type {
                32 => vps_count += 1,
                33 => sps_count += 1,
                34 => pps_count += 1,
                _ => {}
            }
            total_nal_count += 1;
        }
    }
    if sps_count == 0 || pps_count == 0 {
        return Err(codec_err("hvcC must contain at least one SPS (33) and PPS (34) NAL unit"));
    }
    Ok(HvccConfigSummary {
        profile_space: (hvcc_payload[1] >> 6) & 0x03,
        tier_flag: ((hvcc_payload[1] >> 5) & 0x01) != 0,
        profile_idc: hvcc_payload[1] & 0x1F,
        level_idc: hvcc_payload[12],
        nal_length_size,
        vps_count,
        sps_count,
        pps_count,
        total_nal_count,
    })
}

/// Validates a length-prefixed HEVC access unit and returns parsed 2-byte NAL headers.
pub fn validate_hevc_length_prefixed_packet(
    data: &[u8],
    length_size: u8,
) -> ContainerResult<Vec<HevcNalHeader>> {
    let len_bytes = validate_nal_length_size(length_size)?;
    if data.is_empty() {
        return Err(codec_err("empty HEVC packet"));
    }
    let mut headers = Vec::new();
    let mut offset = 0_usize;
    while offset < data.len() {
        let start = offset + len_bytes;
        let nal = read_len_prefixed_nal(data, &mut offset, len_bytes, "HEVC")?;
        headers.push(parse_hevc_nal_header(nal, start)?);
    }
    Ok(headers)
}

fn match_start_code(data: &[u8], pos: usize) -> Option<usize> {
    if pos + 4 <= data.len() && data[pos..pos + 4] == [0, 0, 0, 1] {
        Some(4)
    } else if pos + 3 <= data.len() && data[pos..pos + 3] == [0, 0, 1] {
        Some(3)
    } else {
        None
    }
}

fn validate_h264_nal_header(header: u8) -> ContainerResult<()> {
    if (header & 0x80) != 0 {
        return Err(codec_err("malformed H.264 NAL: forbidden_zero_bit is set"));
    }
    if (header & 0x1F) == 0 {
        return Err(codec_err("malformed H.264 NAL: unspecified nal_unit_type 0"));
    }
    Ok(())
}

fn parse_hevc_nal_header(nal: &[u8], offset: usize) -> ContainerResult<HevcNalHeader> {
    if nal.len() < 2 {
        return Err(codec_err("malformed HEVC NAL shorter than 2 bytes"));
    }
    if (nal[0] & 0x80) != 0 {
        return Err(codec_err("malformed HEVC NAL: forbidden_zero_bit is set"));
    }
    let nuh_temporal_id_plus1 = nal[1] & 0x07;
    if nuh_temporal_id_plus1 == 0 {
        return Err(codec_err("malformed HEVC NAL: nuh_temporal_id_plus1 cannot be 0"));
    }
    Ok(HevcNalHeader {
        nal_unit_type: (nal[0] >> 1) & 0x3F,
        nuh_layer_id: ((nal[0] & 0x01) << 5) | ((nal[1] >> 3) & 0x1F),
        nuh_temporal_id_plus1,
        payload_offset: offset,
        payload_len: nal.len(),
    })
}

fn write_nal_length(len: usize, len_bytes: usize, out: &mut Vec<u8>) -> ContainerResult<()> {
    match len_bytes {
        1 => out.push(u8::try_from(len).map_err(|_| codec_err("NAL length exceeds 1-byte limit"))?),
        2 => out.extend_from_slice(&u16::try_from(len).map_err(|_| codec_err("NAL length exceeds 2-byte limit"))?.to_be_bytes()),
        4 => out.extend_from_slice(&u32::try_from(len).map_err(|_| codec_err("NAL length exceeds 4-byte limit"))?.to_be_bytes()),
        _ => unreachable!(),
    }
    Ok(())
}

fn read_len_prefixed_nal<'a>(
    data: &'a [u8],
    offset: &mut usize,
    len_bytes: usize,
    label: &str,
) -> ContainerResult<&'a [u8]> {
    if *offset + len_bytes > data.len() {
        return Err(codec_err(format!("truncated {label} NAL length prefix")));
    }
    let raw = match len_bytes {
        1 => u32::from(data[*offset]),
        2 => u32::from(u16::from_be_bytes([data[*offset], data[*offset + 1]])),
        4 => u32::from_be_bytes([data[*offset], data[*offset + 1], data[*offset + 2], data[*offset + 3]]),
        _ => unreachable!(),
    };
    *offset += len_bytes;
    let nal_len = usize::try_from(raw).map_err(|_| codec_err(format!("{label} NAL length overflow")))?;
    if nal_len == 0 {
        return Err(codec_err(format!("malformed {label} packet: zero-length NAL unit")));
    }
    let end = offset.checked_add(nal_len).ok_or_else(|| codec_err(format!("{label} NAL length overflow")))?;
    if end > data.len() {
        return Err(codec_err(format!("truncated {label} NAL payload")));
    }
    let nal = &data[*offset..end];
    *offset = end;
    Ok(nal)
}

fn read_u16_prefixed_slice<'a>(data: &'a [u8], offset: &mut usize, label: &str) -> ContainerResult<&'a [u8]> {
    read_len_prefixed_nal(data, offset, 2, label)
}
