// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust ISO-BMFF (`MP4`/`fMP4`) box parser and C2PA 2.4/2.5 `c2pa.hash.bmff.v3`
//! hard-binding hasher with C2PA JUMBF `uuid` box exclusion support.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256, Sha384};

use crate::error::{C2paError, C2paResult};

/// Official C2PA JUMBF `uuid` box usertype (16 bytes: `d8fec3d6-1b0e-483c-9297-5828877ec481`).
pub const C2PA_JUMBF_UUID: [u8; 16] = [
    0xd8, 0xfe, 0xc3, 0xd6, 0x1b, 0x0e, 0x48, 0x3c, 0x92, 0x97, 0x58, 0x28, 0x87, 0x7e, 0xc4,
    0x81,
];

/// Supported C2PA 2.4/2.5 cryptographic hash algorithms for `c2pa.hash.bmff.v3`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BmffHashAlgorithm {
    /// SHA-256 (`sha256`).
    #[serde(rename = "sha256")]
    Sha256,
    /// SHA-384 (`sha384`).
    #[serde(rename = "sha384")]
    Sha384,
}

impl BmffHashAlgorithm {
    /// Canonical C2PA algorithm string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sha256 => "sha256",
            Self::Sha384 => "sha384",
        }
    }
}

/// A single `c2pa.hash.bmff.v3` box exclusion rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BmffExclusion {
    /// XPath-like top-level box selector (for example `"/uuid"` or `"/free"`).
    pub xpath: String,
    /// Optional 16-byte UUID match for `/uuid` boxes (lowercase hex, 32 chars).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uuid_hex: Option<String>,
}

impl BmffExclusion {
    /// Standard C2PA exclusion for the embedded C2PA JUMBF `uuid` box so inserting
    /// the signed manifest does not invalidate the container's hard-binding hash.
    #[must_use]
    pub fn c2pa_jumbf_uuid() -> Self {
        Self {
            xpath: "/uuid".to_owned(),
            uuid_hex: Some(hex_encode(&C2PA_JUMBF_UUID)),
        }
    }

    /// Excludes any top-level box matching `box_fourcc` (for example `"free"`).
    #[must_use]
    pub fn top_level_box(box_fourcc: &str) -> Self {
        Self {
            xpath: format!("/{box_fourcc}"),
            uuid_hex: None,
        }
    }
}

/// Parsed top-level ISO-BMFF box span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BmffBoxSpan {
    /// Four-character ASCII box type (for example `ftyp`, `moov`, `mdat`, `uuid`).
    pub box_type: [u8; 4],
    /// Byte offset of the box start in the container.
    pub offset: usize,
    /// Total byte length of the box (header + payload).
    pub total_len: usize,
    /// Header size in bytes (`8` for standard 32-bit size, `16` for 64-bit largesize).
    pub header_len: usize,
}

impl BmffBoxSpan {
    /// Returns the FourCC as a UTF-8 string if valid ASCII.
    #[must_use]
    pub fn fourcc_str(&self) -> String {
        String::from_utf8_lossy(&self.box_type).into_owned()
    }

    /// Returns the payload slice (excluding the 8- or 16-byte box header).
    #[must_use]
    pub fn payload<'a>(&self, container: &'a [u8]) -> &'a [u8] {
        &container[self.offset + self.header_len..self.offset + self.total_len]
    }
}

/// C2PA 2.4/2.5 `c2pa.hash.bmff.v3` assertion payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BmffHashV3Assertion {
    /// Assertion label (`"c2pa.hash.bmff.v3"`).
    pub label: String,
    /// Hash algorithm (`"sha256"` or `"sha384"`).
    pub alg: BmffHashAlgorithm,
    /// Active box exclusions applied during hashing.
    pub exclusions: Vec<BmffExclusion>,
    /// Deterministic hex digest over all included ISO-BMFF boxes.
    pub hash_hex: String,
    /// Number of included top-level boxes hashed.
    pub hashed_box_count: usize,
    /// Total number of bytes hashed across included boxes.
    pub total_hashed_bytes: u64,
}

/// Parses all top-level ISO-BMFF boxes from `bytes` with strict bounds checks.
pub fn parse_top_level_boxes(bytes: &[u8]) -> C2paResult<Vec<BmffBoxSpan>> {
    if bytes.len() < 8 {
        return Err(C2paError::InvalidBmffContainer {
            reason: "container is shorter than a single 8-byte ISO-BMFF box header".to_owned(),
        });
    }

    let mut spans = Vec::new();
    let mut offset = 0usize;

    while offset < bytes.len() {
        if bytes.len() - offset < 8 {
            return Err(C2paError::InvalidBmffContainer {
                reason: format!("truncated box header at byte offset {offset}"),
            });
        }

        let raw_size = u32::from_be_bytes([
            bytes[offset],
            bytes[offset + 1],
            bytes[offset + 2],
            bytes[offset + 3],
        ]);
        let box_type = [
            bytes[offset + 4],
            bytes[offset + 5],
            bytes[offset + 6],
            bytes[offset + 7],
        ];

        if !box_type.iter().all(|b| b.is_ascii_graphic() || *b == b' ') {
            return Err(C2paError::InvalidBmffContainer {
                reason: format!("non-ASCII box FourCC at byte offset {offset}"),
            });
        }

        let (total_len, header_len) = match raw_size {
            0 => (bytes.len() - offset, 8usize),
            1 => {
                if bytes.len() - offset < 16 {
                    return Err(C2paError::InvalidBmffContainer {
                        reason: format!("truncated 64-bit largesize box at byte offset {offset}"),
                    });
                }
                let large = u64::from_be_bytes([
                    bytes[offset + 8],
                    bytes[offset + 9],
                    bytes[offset + 10],
                    bytes[offset + 11],
                    bytes[offset + 12],
                    bytes[offset + 13],
                    bytes[offset + 14],
                    bytes[offset + 15],
                ]);
                let large_usize = usize::try_from(large).map_err(|_| {
                    C2paError::InvalidBmffContainer {
                        reason: format!("64-bit box size overflows platform usize at {offset}"),
                    }
                })?;
                if large_usize < 16 {
                    return Err(C2paError::InvalidBmffContainer {
                        reason: format!("invalid 64-bit box size {large_usize} at {offset}"),
                    });
                }
                (large_usize, 16usize)
            }
            n if n < 8 => {
                return Err(C2paError::InvalidBmffContainer {
                    reason: format!("invalid box size {n} (< 8) at byte offset {offset}"),
                });
            }
            n => (n as usize, 8usize),
        };

        if total_len > bytes.len() - offset {
            return Err(C2paError::InvalidBmffContainer {
                reason: format!(
                    "box `{}` at offset {offset} declares length {total_len} exceeding container size {}",
                    String::from_utf8_lossy(&box_type),
                    bytes.len()
                ),
            });
        }

        spans.push(BmffBoxSpan {
            box_type,
            offset,
            total_len,
            header_len,
        });
        offset += total_len;
    }

    if !spans.iter().any(|b| b.box_type == *b"ftyp") {
        return Err(C2paError::MissingRequiredBox {
            box_type: "ftyp".to_owned(),
        });
    }

    Ok(spans)
}

/// Computes a deterministic `c2pa.hash.bmff.v3` assertion over `bytes`, skipping any
/// boxes matched by `exclusions`.
fn validate_exclusions(exclusions: &[BmffExclusion]) -> C2paResult<()> {
    let c2pa_hex = hex_encode(&C2PA_JUMBF_UUID);
    for rule in exclusions {
        match rule.xpath.as_str() {
            "/free" if rule.uuid_hex.is_none() => {}
            "/uuid" => match rule.uuid_hex.as_deref() {
                Some(h) if h.eq_ignore_ascii_case(&c2pa_hex) => {}
                _ => {
                    return Err(C2paError::InvalidBmffContainer {
                        reason: "only the C2PA JUMBF uuid box may be excluded".to_owned(),
                    });
                }
            },
            other => {
                return Err(C2paError::InvalidBmffContainer {
                    reason: format!("disallowed BMFF hash exclusion `{other}`"),
                });
            }
        }
    }
    Ok(())
}

pub fn compute_bmff_hash_v3(
    bytes: &[u8],
    alg: BmffHashAlgorithm,
    exclusions: Vec<BmffExclusion>,
) -> C2paResult<BmffHashV3Assertion> {
    validate_exclusions(&exclusions)?;
    let boxes = parse_top_level_boxes(bytes)?;
    let mut hashed_box_count = 0usize;
    let mut total_hashed_bytes = 0u64;

    let hash_hex = match alg {
        BmffHashAlgorithm::Sha256 => {
            let mut hasher = Sha256::new();
            hasher.update(b"c2pa.hash.bmff.v3:sha256:");
            for span in &boxes {
                if is_box_excluded(span, bytes, &exclusions) {
                    continue;
                }
                let raw = &bytes[span.offset..span.offset + span.total_len];
                hasher.update(span.box_type);
                hasher.update((raw.len() as u64).to_be_bytes());
                hasher.update(raw);
                hashed_box_count += 1;
                total_hashed_bytes += raw.len() as u64;
            }
            hex_encode(&hasher.finalize())
        }
        BmffHashAlgorithm::Sha384 => {
            let mut hasher = Sha384::new();
            hasher.update(b"c2pa.hash.bmff.v3:sha384:");
            for span in &boxes {
                if is_box_excluded(span, bytes, &exclusions) {
                    continue;
                }
                let raw = &bytes[span.offset..span.offset + span.total_len];
                hasher.update(span.box_type);
                hasher.update((raw.len() as u64).to_be_bytes());
                hasher.update(raw);
                hashed_box_count += 1;
                total_hashed_bytes += raw.len() as u64;
            }
            hex_encode(&hasher.finalize())
        }
    };

    if hashed_box_count == 0 {
        return Err(C2paError::InvalidBmffContainer {
            reason: "all boxes were excluded; at least one box must be hashed".to_owned(),
        });
    }

    Ok(BmffHashV3Assertion {
        label: "c2pa.hash.bmff.v3".to_owned(),
        alg,
        exclusions,
        hash_hex,
        hashed_box_count,
        total_hashed_bytes,
    })
}

/// Embeds a serialized C2PA manifest inside a top-level ISO-BMFF `uuid` box (with
/// `C2PA_JUMBF_UUID`) immediately after the `ftyp` box.
pub fn embed_c2pa_uuid_box(container: &[u8], manifest_bytes: &[u8]) -> C2paResult<Vec<u8>> {
    let boxes = parse_top_level_boxes(container)?;
    let ftyp = boxes
        .iter()
        .find(|b| b.box_type == *b"ftyp")
        .ok_or_else(|| C2paError::MissingRequiredBox {
            box_type: "ftyp".to_owned(),
        })?;
    let insert_at = ftyp.offset + ftyp.total_len;

    let uuid_box_len = 8usize
        .checked_add(16)
        .and_then(|n| n.checked_add(manifest_bytes.len()))
        .ok_or_else(|| C2paError::InvalidBmffContainer {
            reason: "embedded C2PA uuid box overflows usize".to_owned(),
        })?;
    let uuid_box_size_u32 = u32::try_from(uuid_box_len).map_err(|_| {
        C2paError::InvalidBmffContainer {
            reason: "embedded C2PA uuid box exceeds 4 GiB 32-bit box size".to_owned(),
        }
    })?;

    let out_len = container.len().checked_add(uuid_box_len).ok_or_else(|| {
        C2paError::InvalidBmffContainer {
            reason: "combined BMFF container length overflows usize".to_owned(),
        }
    })?;
    let mut output = Vec::with_capacity(out_len);
    output.extend_from_slice(&container[..insert_at]);
    output.extend_from_slice(&uuid_box_size_u32.to_be_bytes());
    output.extend_from_slice(b"uuid");
    output.extend_from_slice(&C2PA_JUMBF_UUID);
    output.extend_from_slice(manifest_bytes);
    output.extend_from_slice(&container[insert_at..]);
    Ok(output)
}

/// Extracts the embedded C2PA manifest payload from the first `uuid` box matching
/// `C2PA_JUMBF_UUID`, if present.
pub fn extract_c2pa_uuid_box(container: &[u8]) -> C2paResult<Option<Vec<u8>>> {
    let boxes = parse_top_level_boxes(container)?;
    let mut found: Option<Vec<u8>> = None;
    for span in &boxes {
        if span.box_type == *b"uuid" {
            let payload = span.payload(container);
            if payload.len() >= 16 && payload[..16] == C2PA_JUMBF_UUID {
                if found.is_some() {
                    return Err(C2paError::InvalidBmffContainer {
                        reason: "duplicate C2PA JUMBF uuid boxes detected".to_owned(),
                    });
                }
                found = Some(payload[16..].to_vec());
            }
        }
    }
    Ok(found)
}

fn is_box_excluded(span: &BmffBoxSpan, container: &[u8], exclusions: &[BmffExclusion]) -> bool {
    let path = format!("/{}", span.fourcc_str());
    for rule in exclusions {
        if rule.xpath != path {
            continue;
        }
        match &rule.uuid_hex {
            None => return true,
            Some(expected_hex) if span.box_type == *b"uuid" => {
                let payload = span.payload(container);
                if payload.len() >= 16 && hex_encode(&payload[..16]).eq_ignore_ascii_case(expected_hex)
                {
                    return true;
                }
            }
            Some(_) => {}
        }
    }
    false
}

/// Lowercase hexadecimal encoder used across BMFF digests and key fingerprints.
#[must_use]
pub fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

/// Lowercase/uppercase hexadecimal decoder returning `None` on odd length or invalid digits.
#[must_use]
pub fn hex_decode(input: &str) -> Option<Vec<u8>> {
    if !input.len().is_multiple_of(2) {
        return None;
    }
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for &[hi_byte, lo_byte] in bytes.as_chunks::<2>().0 {
        let hi = from_hex_digit(hi_byte)?;
        let lo = from_hex_digit(lo_byte)?;
        out.push((hi << 4) | lo);
    }
    Some(out)
}

const fn from_hex_digit(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}
