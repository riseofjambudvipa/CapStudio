// SPDX-License-Identifier: Apache-2.0

//! Dynamic HDR10+ (SMPTE ST 2094-40) ITU-T T.35 user data metadata framing and validation.

use serde::{Deserialize, Serialize};

use crate::error::{ContainerError, ContainerResult};

/// ITU-T T.35 country code for United States (`0xB5`).
pub const HDR10PLUS_COUNTRY_CODE: u8 = 0xB5;
/// ITU-T T.35 terminal provider code for Samsung Electronics (`0x003C`).
pub const HDR10PLUS_PROVIDER_CODE: u16 = 0x003C;
/// ITU-T T.35 terminal provider oriented code for ST 2094-40 (`0x0001`).
pub const HDR10PLUS_PROVIDER_ORIENTED_CODE: u16 = 0x0001;
/// SMPTE ST 2094-40 application identifier (`4`).
pub const HDR10PLUS_APP_ID: u8 = 4;
/// SMPTE ST 2094-40 application version (`1`).
pub const HDR10PLUS_APP_VERSION: u8 = 1;
/// Maximum allowed HDR10+ luminance in `cd/m^2` (nits).
pub const MAX_HDR10PLUS_NITS: f64 = 10_000.0;
/// Maximum number of Bezier curve anchors allowed by SMPTE ST 2094-40.
pub const MAX_HDR10PLUS_BEZIER_ANCHORS: usize = 15;

/// Fixed byte length of the ITU-T T.35 HDR10+ prefix header.
const T35_HEADER_LEN: usize = 7;
/// Maximum 12-bit knee point coordinate value (`0..=4095`).
const MAX_KNEE_POINT: u16 = 4_095;

/// Dynamic HDR10+ (SMPTE ST 2094-40) scene/frame metadata carried in ITU-T T.35 payloads.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hdr10PlusMetadata {
    /// Target system display maximum luminance in nits (`(0.0, 10_000.0]`).
    pub target_display_max_luminance_nits: f64,
    /// Per-channel maximum RGB luminance `[R, G, B]` in nits (`(0.0, 10_000.0]`).
    pub max_rgb_nits: [f64; 3],
    /// Scene luminance percentile values in nits (`(0.0, 10_000.0]`).
    pub percentile_values_nits: Vec<f64>,
    /// Bezier tone-mapping knee point X coordinate (`0..=4095`).
    pub knee_point_x: u16,
    /// Bezier tone-mapping knee point Y coordinate (`0..=4095`).
    pub knee_point_y: u16,
    /// Bezier tone-mapping curve anchor points (at most [`MAX_HDR10PLUS_BEZIER_ANCHORS`]).
    pub bezier_curve_anchors: Vec<u16>,
}

impl Hdr10PlusMetadata {
    /// Validates all SMPTE ST 2094-40 luminance, knee-point, and Bezier anchor invariants.
    pub fn validate(&self) -> ContainerResult<()> {
        validate_nits(
            self.target_display_max_luminance_nits,
            "target_display_max_luminance_nits",
        )?;
        for (idx, &val) in self.max_rgb_nits.iter().enumerate() {
            validate_nits(val, &format!("max_rgb_nits[{idx}]"))?;
        }
        if self.percentile_values_nits.len() > usize::from(u8::MAX) {
            return Err(ContainerError::InvalidArgument(format!(
                "percentile_values_nits length ({}) exceeds {}",
                self.percentile_values_nits.len(),
                u8::MAX
            )));
        }
        for (idx, &val) in self.percentile_values_nits.iter().enumerate() {
            validate_nits(val, &format!("percentile_values_nits[{idx}]"))?;
        }
        if self.knee_point_x > MAX_KNEE_POINT || self.knee_point_y > MAX_KNEE_POINT {
            return Err(ContainerError::InvalidArgument(format!(
                "knee point ({}, {}) exceeds maximum {MAX_KNEE_POINT}",
                self.knee_point_x, self.knee_point_y
            )));
        }
        if self.bezier_curve_anchors.len() > MAX_HDR10PLUS_BEZIER_ANCHORS {
            return Err(ContainerError::InvalidArgument(format!(
                "bezier_curve_anchors length ({}) exceeds maximum {MAX_HDR10PLUS_BEZIER_ANCHORS}",
                self.bezier_curve_anchors.len()
            )));
        }
        Ok(())
    }

    /// Serializes this metadata into a big-endian ITU-T T.35 binary payload.
    pub fn to_t35_bytes(&self) -> ContainerResult<Vec<u8>> {
        self.validate()?;

        let capacity = T35_HEADER_LEN
            + 8
            + 24
            + 1
            + self.percentile_values_nits.len() * 8
            + 4
            + 1
            + self.bezier_curve_anchors.len() * 2;
        let mut out = Vec::with_capacity(capacity);

        out.push(HDR10PLUS_COUNTRY_CODE);
        out.extend_from_slice(&HDR10PLUS_PROVIDER_CODE.to_be_bytes());
        out.extend_from_slice(&HDR10PLUS_PROVIDER_ORIENTED_CODE.to_be_bytes());
        out.push(HDR10PLUS_APP_ID);
        out.push(HDR10PLUS_APP_VERSION);

        out.extend_from_slice(&self.target_display_max_luminance_nits.to_be_bytes());
        for channel in self.max_rgb_nits {
            out.extend_from_slice(&channel.to_be_bytes());
        }
        out.push(self.percentile_values_nits.len() as u8);
        for &val in &self.percentile_values_nits {
            out.extend_from_slice(&val.to_be_bytes());
        }
        out.extend_from_slice(&self.knee_point_x.to_be_bytes());
        out.extend_from_slice(&self.knee_point_y.to_be_bytes());
        out.push(self.bezier_curve_anchors.len() as u8);
        for &anchor in &self.bezier_curve_anchors {
            out.extend_from_slice(&anchor.to_be_bytes());
        }

        Ok(out)
    }

    /// Parses and validates an ITU-T T.35 HDR10+ binary payload.
    pub fn from_t35_bytes(bytes: &[u8]) -> ContainerResult<Self> {
        if bytes.len() < T35_HEADER_LEN {
            return Err(ContainerError::InvalidArgument(format!(
                "truncated HDR10+ T.35 header: expected at least {T35_HEADER_LEN} bytes, got {}",
                bytes.len()
            )));
        }

        let country = bytes[0];
        let provider = u16::from_be_bytes([bytes[1], bytes[2]]);
        let oriented = u16::from_be_bytes([bytes[3], bytes[4]]);
        let app_id = bytes[5];
        let app_version = bytes[6];

        if country != HDR10PLUS_COUNTRY_CODE
            || provider != HDR10PLUS_PROVIDER_CODE
            || oriented != HDR10PLUS_PROVIDER_ORIENTED_CODE
            || app_id != HDR10PLUS_APP_ID
            || app_version != HDR10PLUS_APP_VERSION
        {
            return Err(ContainerError::InvalidArgument(format!(
                "invalid HDR10+ T.35 header: country=0x{country:02X}, provider=0x{provider:04X}, oriented=0x{oriented:04X}, app_id={app_id}, app_version={app_version}"
            )));
        }

        let mut cursor = T35_HEADER_LEN;
        let target_display_max_luminance_nits = read_f64_be(bytes, &mut cursor, "target_display_max_luminance_nits")?;
        let max_rgb_nits = [
            read_f64_be(bytes, &mut cursor, "max_rgb_nits[0]")?,
            read_f64_be(bytes, &mut cursor, "max_rgb_nits[1]")?,
            read_f64_be(bytes, &mut cursor, "max_rgb_nits[2]")?,
        ];

        let percentile_count = usize::from(read_u8(bytes, &mut cursor, "percentile_count")?);
        let mut percentile_values_nits = Vec::with_capacity(percentile_count);
        for idx in 0..percentile_count {
            percentile_values_nits.push(read_f64_be(
                bytes,
                &mut cursor,
                &format!("percentile_values_nits[{idx}]"),
            )?);
        }

        let knee_point_x = read_u16_be(bytes, &mut cursor, "knee_point_x")?;
        let knee_point_y = read_u16_be(bytes, &mut cursor, "knee_point_y")?;

        let anchor_count = usize::from(read_u8(bytes, &mut cursor, "bezier_anchor_count")?);
        if anchor_count > MAX_HDR10PLUS_BEZIER_ANCHORS {
            return Err(ContainerError::InvalidArgument(format!(
                "bezier_curve_anchors count ({anchor_count}) exceeds maximum {MAX_HDR10PLUS_BEZIER_ANCHORS}"
            )));
        }
        let mut bezier_curve_anchors = Vec::with_capacity(anchor_count);
        for idx in 0..anchor_count {
            bezier_curve_anchors.push(read_u16_be(
                bytes,
                &mut cursor,
                &format!("bezier_curve_anchors[{idx}]"),
            )?);
        }

        if cursor != bytes.len() {
            return Err(ContainerError::InvalidArgument(format!(
                "unexpected trailing bytes in HDR10+ T.35 payload: {} extra byte(s)",
                bytes.len() - cursor
            )));
        }

        let parsed = Self {
            target_display_max_luminance_nits,
            max_rgb_nits,
            percentile_values_nits,
            knee_point_x,
            knee_point_y,
            bezier_curve_anchors,
        };
        parsed.validate()?;
        Ok(parsed)
    }
}

fn validate_nits(value: f64, field: &str) -> ContainerResult<()> {
    if !value.is_finite() || value <= 0.0 || value > MAX_HDR10PLUS_NITS {
        return Err(ContainerError::InvalidArgument(format!(
            "{field} must be finite and in (0.0, {MAX_HDR10PLUS_NITS}], got {value}"
        )));
    }
    Ok(())
}

fn read_u8(bytes: &[u8], cursor: &mut usize, field: &str) -> ContainerResult<u8> {
    let val = *bytes.get(*cursor).ok_or_else(|| {
        ContainerError::InvalidArgument(format!("truncated HDR10+ T.35 payload reading {field}"))
    })?;
    *cursor += 1;
    Ok(val)
}

fn read_u16_be(bytes: &[u8], cursor: &mut usize, field: &str) -> ContainerResult<u16> {
    let slice = bytes.get(*cursor..*cursor + 2).ok_or_else(|| {
        ContainerError::InvalidArgument(format!("truncated HDR10+ T.35 payload reading {field}"))
    })?;
    *cursor += 2;
    Ok(u16::from_be_bytes([slice[0], slice[1]]))
}

fn read_f64_be(bytes: &[u8], cursor: &mut usize, field: &str) -> ContainerResult<f64> {
    let slice = bytes.get(*cursor..*cursor + 8).ok_or_else(|| {
        ContainerError::InvalidArgument(format!("truncated HDR10+ T.35 payload reading {field}"))
    })?;
    *cursor += 8;
    Ok(f64::from_be_bytes([
        slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6], slice[7],
    ]))
}
