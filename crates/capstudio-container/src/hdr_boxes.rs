// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! ISO BMFF 10-bit HDR metadata boxes (`colr`/`nclx`, `mdcv`, `clli`) and
//! 6-platform 10-bit HDR hardware encoder profile negotiation (`M16.4`).

use serde::{Deserialize, Serialize};

use crate::error::{ContainerError, ContainerResult};
pub use crate::hdr_negotiator::*;

/// Exact serialized byte length of an ISO/IEC 14496-12 `colr` (`nclx`) box.
pub const COLR_NCLX_BOX_SIZE: usize = 19;
/// Exact serialized byte length of an SMPTE ST 2086 `mdcv` box.
pub const MDCV_BOX_SIZE: usize = 32;
/// Exact serialized byte length of a CTA-861.3 `clli` box.
pub const CLLI_BOX_SIZE: usize = 12;
/// ITU-T H.273 colour primaries code for BT.709.
pub const COLOR_PRIMARIES_BT709: u16 = 1;
/// ITU-T H.273 colour primaries code for BT.2020.
pub const COLOR_PRIMARIES_BT2020: u16 = 9;
/// ITU-T H.273 transfer characteristics code for BT.709.
pub const TRANSFER_BT709: u16 = 1;
/// ITU-T H.273 transfer characteristics code for sRGB / IEC 61966-2-1.
pub const TRANSFER_SRGB: u16 = 13;
/// ITU-T H.273 transfer characteristics code for SMPTE ST 2084 (PQ).
pub const TRANSFER_PQ_ST2084: u16 = 16;
/// ITU-T H.273 transfer characteristics code for ARIB STD-B67 (HLG).
pub const TRANSFER_HLG_ARIB_B67: u16 = 18;
/// ITU-T H.273 matrix coefficients code for BT.709.
pub const MATRIX_BT709: u16 = 1;
/// ITU-T H.273 matrix coefficients code for BT.2020 non-constant luminance.
pub const MATRIX_BT2020_NCL: u16 = 9;
/// Maximum valid CIE 1931 chromaticity coordinate in `0.00002` units (`1.00000`).
pub const MAX_CHROMA_COORD_UNITS: u16 = 50_000;
/// Luminance scale factor (`1 cd/m^2` = `10_000` units of `0.0001 cd/m^2`).
pub const LUMINANCE_UNITS_PER_NIT: u32 = 10_000;

/// ISO/IEC 14496-12 `colr` box with `nclx` (on-screen colour) payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ColrNclxBox {
    /// ITU-T H.273 colour primaries (`9` = BT.2020, `1` = BT.709).
    pub color_primaries: u16,
    /// ITU-T H.273 transfer characteristics (`16` = PQ ST 2084, `18` = HLG, `1` = BT.709).
    pub transfer_characteristics: u16,
    /// ITU-T H.273 matrix coefficients (`9` = BT.2020 NCL, `1` = BT.709).
    pub matrix_coefficients: u16,
    /// Full-range flag (`true` = full range, `false` = limited/video range).
    pub full_range_flag: bool,
}

impl ColrNclxBox {
    /// Returns a BT.2020 / Rec.2100 PQ (SMPTE ST 2084) `colr`/`nclx` box.
    #[must_use]
    pub const fn bt2020_pq(full_range_flag: bool) -> Self {
        Self { color_primaries: COLOR_PRIMARIES_BT2020, transfer_characteristics: TRANSFER_PQ_ST2084, matrix_coefficients: MATRIX_BT2020_NCL, full_range_flag }
    }

    /// Returns a BT.2020 / Rec.2100 HLG (ARIB STD-B67) `colr`/`nclx` box.
    #[must_use]
    pub const fn bt2020_hlg(full_range_flag: bool) -> Self {
        Self { color_primaries: COLOR_PRIMARIES_BT2020, transfer_characteristics: TRANSFER_HLG_ARIB_B67, matrix_coefficients: MATRIX_BT2020_NCL, full_range_flag }
    }

    /// Returns a BT.709 SDR `colr`/`nclx` box (used for AgX SDR fallback).
    #[must_use]
    pub const fn bt709_sdr(full_range_flag: bool) -> Self {
        Self { color_primaries: COLOR_PRIMARIES_BT709, transfer_characteristics: TRANSFER_BT709, matrix_coefficients: MATRIX_BT709, full_range_flag }
    }

    /// Validates ITU-T H.273 signaling codes.
    pub fn validate(&self) -> ContainerResult<()> {
        if !matches!(self.color_primaries, COLOR_PRIMARIES_BT709 | COLOR_PRIMARIES_BT2020) {
            return Err(ContainerError::InvalidArgument(format!("unsupported colr/nclx color_primaries: {}", self.color_primaries)));
        }
        if !matches!(self.transfer_characteristics, TRANSFER_BT709 | TRANSFER_SRGB | TRANSFER_PQ_ST2084 | TRANSFER_HLG_ARIB_B67) {
            return Err(ContainerError::InvalidArgument(format!("invalid colr/nclx transfer_characteristics: {}", self.transfer_characteristics)));
        }
        if !matches!(self.matrix_coefficients, MATRIX_BT709 | MATRIX_BT2020_NCL) {
            return Err(ContainerError::InvalidArgument(format!("unsupported colr/nclx matrix_coefficients: {}", self.matrix_coefficients)));
        }
        Ok(())
    }

    /// Serializes this `colr` (`nclx`) box into exact 19-byte big-endian ISO BMFF format.
    pub fn to_bytes(&self) -> ContainerResult<Vec<u8>> {
        self.validate()?;
        let mut out = Vec::with_capacity(COLR_NCLX_BOX_SIZE);
        out.extend_from_slice(&(COLR_NCLX_BOX_SIZE as u32).to_be_bytes());
        out.extend_from_slice(b"colrnclx");
        out.extend_from_slice(&self.color_primaries.to_be_bytes());
        out.extend_from_slice(&self.transfer_characteristics.to_be_bytes());
        out.extend_from_slice(&self.matrix_coefficients.to_be_bytes());
        out.push(if self.full_range_flag { 0x80 } else { 0x00 });
        Ok(out)
    }

    /// Parses and validates a big-endian ISO BMFF `colr` (`nclx`) box.
    pub fn from_bytes(bytes: &[u8]) -> ContainerResult<Self> {
        verify_box_header(bytes, b"colr", COLR_NCLX_BOX_SIZE)?;
        if &bytes[8..12] != b"nclx" {
            return Err(ContainerError::Mp4Codec("colr box colour_type must be 'nclx'".into()));
        }
        let flags = bytes[18];
        if (flags & 0x7f) != 0 {
            return Err(ContainerError::Mp4Codec(format!("colr/nclx reserved bits must be zero, got 0x{flags:02x}")));
        }
        let parsed = Self {
            color_primaries: read_u16_be(bytes, 12),
            transfer_characteristics: read_u16_be(bytes, 14),
            matrix_coefficients: read_u16_be(bytes, 16),
            full_range_flag: (flags & 0x80) != 0,
        };
        parsed.validate()?;
        Ok(parsed)
    }
}

/// SMPTE ST 2086 `mdcv` (Mastering Display Colour Volume) ISO BMFF box.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MasteringDisplayColorVolumeBox {
    /// Three display primaries `[x, y]` in `0.00002` CIE 1931 units (G, B, R order).
    pub display_primaries: [[u16; 2]; 3],
    /// White point `[x, y]` in `0.00002` CIE 1931 units.
    pub white_point: [u16; 2],
    /// Maximum mastering display luminance in `0.0001 cd/m^2` units.
    pub max_display_mastering_luminance: u32,
    /// Minimum mastering display luminance in `0.0001 cd/m^2` units.
    pub min_display_mastering_luminance: u32,
}

impl MasteringDisplayColorVolumeBox {
    /// BT.2020 primaries (G, B, R) with D65 white point, 1000-nit max, 0.005-nit min.
    #[must_use]
    pub const fn bt2020_d65_1000_nits() -> Self {
        Self {
            display_primaries: [[8_500, 39_850], [6_550, 2_300], [35_400, 14_600]],
            white_point: [15_635, 16_450],
            max_display_mastering_luminance: 1_000 * LUMINANCE_UNITS_PER_NIT,
            min_display_mastering_luminance: 50,
        }
    }

    /// BT.2020 primaries (G, B, R) with D65 white point, 4000-nit max, 0.005-nit min.
    #[must_use]
    pub const fn bt2020_d65_4000_nits() -> Self {
        Self {
            display_primaries: [[8_500, 39_850], [6_550, 2_300], [35_400, 14_600]],
            white_point: [15_635, 16_450],
            max_display_mastering_luminance: 4_000 * LUMINANCE_UNITS_PER_NIT,
            min_display_mastering_luminance: 50,
        }
    }

    /// Validates chromaticity bounds and luminance ordering invariants.
    pub fn validate(&self) -> ContainerResult<()> {
        for (idx, [x, y]) in self.display_primaries.iter().chain(std::iter::once(&self.white_point)).enumerate() {
            if *x == 0 || *y == 0 || *x > MAX_CHROMA_COORD_UNITS || *y > MAX_CHROMA_COORD_UNITS {
                return Err(ContainerError::InvalidArgument(format!("mdcv chromaticity[{idx}] out of range (1..={MAX_CHROMA_COORD_UNITS}): [{x}, {y}]")));
            }
        }
        if self.max_display_mastering_luminance == 0 || self.min_display_mastering_luminance == 0 {
            return Err(ContainerError::InvalidArgument("mdcv mastering display luminance must be > 0".into()));
        }
        if self.min_display_mastering_luminance >= self.max_display_mastering_luminance {
            return Err(ContainerError::InvalidArgument(format!(
                "mdcv min luminance ({}) must be < max ({})",
                self.min_display_mastering_luminance, self.max_display_mastering_luminance
            )));
        }
        Ok(())
    }

    /// Serializes this `mdcv` box into exact 32-byte big-endian ISO BMFF format.
    pub fn to_bytes(&self) -> ContainerResult<Vec<u8>> {
        self.validate()?;
        let mut out = Vec::with_capacity(MDCV_BOX_SIZE);
        out.extend_from_slice(&(MDCV_BOX_SIZE as u32).to_be_bytes());
        out.extend_from_slice(b"mdcv");
        for [x, y] in self.display_primaries {
            out.extend_from_slice(&x.to_be_bytes());
            out.extend_from_slice(&y.to_be_bytes());
        }
        out.extend_from_slice(&self.white_point[0].to_be_bytes());
        out.extend_from_slice(&self.white_point[1].to_be_bytes());
        out.extend_from_slice(&self.max_display_mastering_luminance.to_be_bytes());
        out.extend_from_slice(&self.min_display_mastering_luminance.to_be_bytes());
        Ok(out)
    }

    /// Parses and validates a big-endian ISO BMFF `mdcv` box.
    pub fn from_bytes(bytes: &[u8]) -> ContainerResult<Self> {
        verify_box_header(bytes, b"mdcv", MDCV_BOX_SIZE)?;
        let parsed = Self {
            display_primaries: [
                [read_u16_be(bytes, 8), read_u16_be(bytes, 10)],
                [read_u16_be(bytes, 12), read_u16_be(bytes, 14)],
                [read_u16_be(bytes, 16), read_u16_be(bytes, 18)],
            ],
            white_point: [read_u16_be(bytes, 20), read_u16_be(bytes, 22)],
            max_display_mastering_luminance: read_u32_be(bytes, 24),
            min_display_mastering_luminance: read_u32_be(bytes, 28),
        };
        parsed.validate()?;
        Ok(parsed)
    }
}

/// CTA-861.3 / ISO BMFF `clli` (Content Light Level Information) box.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ContentLightLevelInfoBox {
    /// Maximum Content Light Level (MaxCLL) in `cd/m^2` (nits).
    pub max_content_light_level: u16,
    /// Maximum Frame-Average Light Level (MaxFALL) in `cd/m^2` (nits).
    pub max_frame_average_light_level: u16,
}

impl ContentLightLevelInfoBox {
    /// Constructs a validated `clli` box enforcing `0 < max_fall <= max_cll`.
    pub fn new(max_cll: u16, max_fall: u16) -> ContainerResult<Self> {
        let val = Self { max_content_light_level: max_cll, max_frame_average_light_level: max_fall };
        val.validate()?;
        Ok(val)
    }

    /// Validates that both light levels are non-zero and `max_fall <= max_cll`.
    pub fn validate(&self) -> ContainerResult<()> {
        if self.max_content_light_level == 0 || self.max_frame_average_light_level == 0 {
            return Err(ContainerError::InvalidArgument("clli MaxCLL and MaxFALL must be > 0".into()));
        }
        if self.max_frame_average_light_level > self.max_content_light_level {
            return Err(ContainerError::InvalidArgument(format!(
                "clli MaxFALL ({}) cannot exceed MaxCLL ({})",
                self.max_frame_average_light_level, self.max_content_light_level
            )));
        }
        Ok(())
    }

    /// Serializes this `clli` box into exact 12-byte big-endian ISO BMFF format.
    pub fn to_bytes(&self) -> ContainerResult<Vec<u8>> {
        self.validate()?;
        let mut out = Vec::with_capacity(CLLI_BOX_SIZE);
        out.extend_from_slice(&(CLLI_BOX_SIZE as u32).to_be_bytes());
        out.extend_from_slice(b"clli");
        out.extend_from_slice(&self.max_content_light_level.to_be_bytes());
        out.extend_from_slice(&self.max_frame_average_light_level.to_be_bytes());
        Ok(out)
    }

    /// Parses and validates a big-endian ISO BMFF `clli` box.
    pub fn from_bytes(bytes: &[u8]) -> ContainerResult<Self> {
        verify_box_header(bytes, b"clli", CLLI_BOX_SIZE)?;
        let parsed = Self {
            max_content_light_level: read_u16_be(bytes, 8),
            max_frame_average_light_level: read_u16_be(bytes, 10),
        };
        parsed.validate()?;
        Ok(parsed)
    }
}

fn verify_box_header(bytes: &[u8], expected_fourcc: &[u8; 4], expected_size: usize) -> ContainerResult<()> {
    if bytes.len() != expected_size {
        return Err(ContainerError::Mp4Codec(format!(
            "invalid '{}' box length: expected {expected_size} bytes, got {}",
            String::from_utf8_lossy(expected_fourcc), bytes.len()
        )));
    }
    let declared_size = read_u32_be(bytes, 0) as usize;
    if declared_size != expected_size {
        return Err(ContainerError::Mp4Codec(format!(
            "invalid '{}' box size header: expected {expected_size}, got {declared_size}",
            String::from_utf8_lossy(expected_fourcc)
        )));
    }
    if &bytes[4..8] != expected_fourcc {
        return Err(ContainerError::Mp4Codec(format!(
            "wrong box 4CC: expected '{}', got '{}'",
            String::from_utf8_lossy(expected_fourcc), String::from_utf8_lossy(&bytes[4..8])
        )));
    }
    Ok(())
}

fn read_u16_be(bytes: &[u8], offset: usize) -> u16 { u16::from_be_bytes([bytes[offset], bytes[offset + 1]]) }
fn read_u32_be(bytes: &[u8], offset: usize) -> u32 { u32::from_be_bytes([bytes[offset], bytes[offset + 1], bytes[offset + 2], bytes[offset + 3]]) }
