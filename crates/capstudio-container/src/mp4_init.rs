// SPDX-License-Identifier: Apache-2.0

//! Zero-GPL ISO-BMFF (`shiguredo_mp4`) file-type and fragmented MP4 box utilities.

use serde::{Deserialize, Serialize};
use shiguredo_mp4::boxes::{Brand, FtypBox};
use shiguredo_mp4::{BoxHeader, BoxType, Decode, Encode};

use crate::error::{ContainerError, ContainerResult};

/// Supported ISO-BMFF container profiles for CapStudio exports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContainerProfile {
    /// Standard progressive MP4 (`isom` / `iso2` / `mp41`).
    StandardMp4,
    /// Fragmented MP4 (`iso5` / `iso6` / `mp41`) suitable for chunked crash-resilient export.
    FragmentedMp4,
    /// CMAF / DASH-ready fragmented MP4 (`cmfc` / `iso6` / `iso5`).
    CmafFragmented,
}

impl ContainerProfile {
    /// Builds the canonical ISO-BMFF [`FtypBox`] for this container profile.
    #[must_use]
    pub fn build_ftyp_box(self) -> FtypBox {
        match self {
            Self::StandardMp4 => FtypBox {
                major_brand: Brand::ISOM,
                minor_version: 512,
                compatible_brands: vec![Brand::ISOM, Brand::ISO2, Brand::MP41],
            },
            Self::FragmentedMp4 => FtypBox {
                major_brand: Brand::ISO5,
                minor_version: 512,
                compatible_brands: vec![Brand::ISO5, Brand::ISO6, Brand::ISOM, Brand::MP41],
            },
            Self::CmafFragmented => FtypBox {
                major_brand: Brand::CMFC,
                minor_version: 0,
                compatible_brands: vec![Brand::CMFC, Brand::ISO6, Brand::ISO5, Brand::ISOM],
            },
        }
    }
}

/// Decoded summary of an ISO-BMFF `ftyp` box.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FtypSummary {
    /// Four-character major brand (e.g. `"iso5"`, `"isom"`, `"cmfc"`).
    pub major_brand: [u8; 4],
    /// Minor version integer stored in `ftyp`.
    pub minor_version: u32,
    /// Compatible brands listed in `ftyp`.
    pub compatible_brands: Vec<[u8; 4]>,
    /// Total encoded byte length of the `ftyp` box.
    pub encoded_bytes: usize,
}

/// Encodes an ISO-BMFF `ftyp` box for the requested [`ContainerProfile`] using `shiguredo_mp4`.
pub fn encode_ftyp_box(profile: ContainerProfile) -> ContainerResult<Vec<u8>> {
    let ftyp = profile.build_ftyp_box();
    ftyp.encode_to_vec()
        .map_err(|err| ContainerError::Mp4Codec(err.to_string()))
}

/// Decodes and validates a leading ISO-BMFF `ftyp` box from `bytes` using `shiguredo_mp4`.
pub fn decode_ftyp_box(bytes: &[u8]) -> ContainerResult<FtypSummary> {
    if bytes.len() < 16 {
        return Err(ContainerError::Mp4Codec(
            "buffer too short to contain an ISO-BMFF ftyp box".to_string(),
        ));
    }

    let (ftyp, consumed) =
        FtypBox::decode(bytes).map_err(|err| ContainerError::Mp4Codec(err.to_string()))?;

    let major_brand = ftyp.major_brand.get();
    let compatible_brands = ftyp
        .compatible_brands
        .into_iter()
        .map(Brand::get)
        .collect::<Vec<_>>();

    Ok(FtypSummary {
        major_brand,
        minor_version: ftyp.minor_version,
        compatible_brands,
        encoded_bytes: consumed,
    })
}

/// Inspects the leading ISO-BMFF box header of a media fragment chunk (`styp`, `moof`, `mdat`, or `ftyp`).
pub fn inspect_leading_box_type(bytes: &[u8]) -> ContainerResult<[u8; 4]> {
    if bytes.len() < 8 {
        return Err(ContainerError::Mp4Codec(
            "fragment buffer too short to contain an ISO-BMFF box header".to_string(),
        ));
    }

    let (header, _header_size) =
        BoxHeader::decode(bytes).map_err(|err| ContainerError::Mp4Codec(err.to_string()))?;

    match header.box_type {
        BoxType::Normal(fourcc) => Ok(fourcc),
        BoxType::Uuid(_) => Err(ContainerError::Mp4Codec(
            "unexpected UUID box at start of media fragment".to_string(),
        )),
    }
}

/// Returns `true` if `fourcc` is a valid leading box type for a fragmented MP4 chunk.
#[must_use]
pub fn is_valid_fragment_leading_box(fourcc: [u8; 4]) -> bool {
    matches!(&fourcc, b"styp" | b"moof" | b"mdat" | b"sidx" | b"emsg")
}
