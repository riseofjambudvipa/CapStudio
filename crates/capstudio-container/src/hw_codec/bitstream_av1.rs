// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! AV1 Open Bitstream Unit (OBU) and `AV1CodecConfigurationRecord` (`av1C`) helpers.

use crate::error::{ContainerError, ContainerResult};

const MAX_LEB128_BYTES: usize = 8;

/// Parsed AV1 Open Bitstream Unit (OBU) header and payload span.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Av1ObuHeader {
    #[doc = "4-bit `obu_type` (`1` = Sequence Header, `6` = Frame, etc.)."] pub obu_type: u8,
    #[doc = "Whether the optional 1-byte OBU extension header is present."] pub has_extension: bool,
    #[doc = "Whether the LEB128 `obu_size` field is present."] pub has_size_field: bool,
    #[doc = "3-bit `temporal_id` (`0` when no extension header is present)."] pub temporal_id: u8,
    #[doc = "2-bit `spatial_id` (`0` when no extension header is present)."] pub spatial_id: u8,
    #[doc = "Byte offset of the OBU payload within the stream buffer."] pub payload_offset: usize,
    #[doc = "Payload length in bytes."] pub payload_len: usize,
}

/// Parsed summary of an AV1 `AV1CodecConfigurationRecord` (`av1C`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Av1cConfigSummary {
    #[doc = "3-bit AV1 `seq_profile` (`0` Main, `1` High, `2` Professional)."] pub seq_profile: u8,
    #[doc = "5-bit `seq_level_idx_0`."] pub seq_level_idx_0: u8,
    #[doc = "`seq_tier_0` (`false` = Main, `true` = High)."] pub seq_tier_0: bool,
    #[doc = "Whether 10-bit or 12-bit coding is enabled."] pub high_bitdepth: bool,
    #[doc = "Whether 12-bit coding is enabled (requires `high_bitdepth`)."] pub twelve_bit: bool,
    #[doc = "Whether monochrome (4:0:0) coding is enabled."] pub monochrome: bool,
    #[doc = "Horizontal chroma subsampling flag."] pub chroma_subsampling_x: bool,
    #[doc = "Vertical chroma subsampling flag."] pub chroma_subsampling_y: bool,
    #[doc = "2-bit `chroma_sample_position` (`0..=3`)."] pub chroma_sample_position: u8,
    #[doc = "Whether `configOBUs` contains a validated `OBU_SEQUENCE_HEADER` (type 1)."] pub has_sequence_header_obu: bool,
    #[doc = "Total byte length of `configOBUs`."] pub config_obus_len: usize,
}

fn codec_err(msg: impl Into<String>) -> ContainerError {
    ContainerError::Mp4Codec(msg.into())
}

/// Parses and validates an AV1 `AV1CodecConfigurationRecord` (`av1C`) and its `configOBUs`.
pub fn parse_av1c_config(av1c_payload: &[u8]) -> ContainerResult<Av1cConfigSummary> {
    if av1c_payload.len() < 4 {
        return Err(codec_err("av1C configuration record shorter than 4 bytes"));
    }
    if (av1c_payload[0] & 0x80) == 0 || (av1c_payload[0] & 0x7F) != 1 {
        return Err(codec_err(format!(
            "invalid av1C marker/version byte: 0x{:02x}",
            av1c_payload[0]
        )));
    }
    let seq_profile = (av1c_payload[1] >> 5) & 0x07;
    if seq_profile > 2 {
        return Err(codec_err(format!("invalid AV1 seq_profile: {seq_profile}")));
    }
    let b2 = av1c_payload[2];
    let high_bitdepth = ((b2 >> 6) & 0x01) != 0;
    let twelve_bit = ((b2 >> 5) & 0x01) != 0;
    if twelve_bit && !high_bitdepth {
        return Err(codec_err(
            "invalid av1C: twelve_bit=1 requires high_bitdepth=1",
        ));
    }
    if (av1c_payload[3] & 0xE0) != 0 {
        return Err(codec_err(
            "invalid av1C: reserved bits in byte 3 must be zero",
        ));
    }
    let config_obus = &av1c_payload[4..];
    let has_sequence_header_obu = if config_obus.is_empty() {
        false
    } else {
        has_av1_sequence_header(config_obus)?
    };
    Ok(Av1cConfigSummary {
        seq_profile,
        seq_level_idx_0: av1c_payload[1] & 0x1F,
        seq_tier_0: ((b2 >> 7) & 0x01) != 0,
        high_bitdepth,
        twelve_bit,
        monochrome: ((b2 >> 4) & 0x01) != 0,
        chroma_subsampling_x: ((b2 >> 3) & 0x01) != 0,
        chroma_subsampling_y: ((b2 >> 2) & 0x01) != 0,
        chroma_sample_position: b2 & 0x03,
        has_sequence_header_obu,
        config_obus_len: config_obus.len(),
    })
}

/// Validates an AV1 OBU byte stream and returns parsed OBU headers.
pub fn validate_av1_obu_stream(data: &[u8]) -> ContainerResult<Vec<Av1ObuHeader>> {
    if data.is_empty() {
        return Err(codec_err("empty AV1 OBU stream"));
    }
    let mut obus = Vec::new();
    let mut offset = 0_usize;
    while offset < data.len() {
        let hdr = data[offset];
        offset += 1;
        if (hdr & 0x80) != 0 {
            return Err(codec_err("malformed AV1 OBU: obu_forbidden_bit must be 0"));
        }
        let obu_type = (hdr >> 3) & 0x0F;
        if obu_type == 0 || (9..=14).contains(&obu_type) {
            return Err(codec_err(format!(
                "invalid or reserved AV1 obu_type: {obu_type}"
            )));
        }
        let has_extension = ((hdr >> 2) & 0x01) != 0;
        let has_size_field = ((hdr >> 1) & 0x01) != 0;
        let (temporal_id, spatial_id) = if has_extension {
            if offset >= data.len() {
                return Err(codec_err("truncated AV1 OBU extension header"));
            }
            let ext = data[offset];
            offset += 1;
            ((ext >> 5) & 0x07, (ext >> 3) & 0x03)
        } else {
            (0, 0)
        };
        let payload_len = if has_size_field {
            let (sz, consumed) = decode_leb128(&data[offset..])?;
            offset += consumed;
            let end = offset
                .checked_add(sz)
                .ok_or_else(|| codec_err("AV1 OBU size overflow"))?;
            if end > data.len() {
                return Err(codec_err("truncated AV1 OBU payload"));
            }
            sz
        } else {
            data.len() - offset
        };
        obus.push(Av1ObuHeader {
            obu_type,
            has_extension,
            has_size_field,
            temporal_id,
            spatial_id,
            payload_offset: offset,
            payload_len,
        });
        offset += payload_len;
    }
    Ok(obus)
}

/// Validates an AV1 OBU stream and returns whether it contains an `OBU_SEQUENCE_HEADER` (type 1).
pub fn has_av1_sequence_header(data: &[u8]) -> ContainerResult<bool> {
    let obus = validate_av1_obu_stream(data)?;
    Ok(obus
        .iter()
        .any(|obu| obu.obu_type == 1 && obu.payload_len > 0))
}

/// Encodes an unsigned integer as AV1 LEB128 into `out`.
pub fn encode_leb128(mut value: usize, out: &mut Vec<u8>) {
    loop {
        let mut byte = (value & 0x7F) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
}

fn decode_leb128(bytes: &[u8]) -> ContainerResult<(usize, usize)> {
    let mut value = 0_u64;
    for (idx, &byte) in bytes.iter().take(MAX_LEB128_BYTES).enumerate() {
        value |= u64::from(byte & 0x7F) << (idx * 7);
        if (byte & 0x80) == 0 {
            let sz = usize::try_from(value).map_err(|_| codec_err("AV1 LEB128 overflow"))?;
            return Ok((sz, idx + 1));
        }
    }
    Err(codec_err("truncated or overlong AV1 LEB128 length field"))
}
