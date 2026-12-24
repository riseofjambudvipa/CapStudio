// SPDX-License-Identifier: Apache-2.0

//! Private FIPS 180-4 SHA-1, SHA-256, Base64, constant-time equality, and path guards for IMF (`M26.5`).

use sha2::{Digest, Sha256};

use crate::error::{InterchangeError, Result};

const B64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Computes a clean-room NIST FIPS 180-4 SHA-1 digest over `data`.
#[must_use]
pub fn sha1_digest(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x6745_2301, 0xEFCD_AB89, 0x98BA_DCFE, 0x1032_5476, 0xC3D2_E1F0];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut padded = Vec::with_capacity((data.len() + 9).div_ceil(64) * 64);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());
    let mut w = [0u32; 80];
    for chunk in padded.as_chunks::<64>().0 {
        for (i, word) in chunk.as_chunks::<4>().0.iter().enumerate() {
            w[i] = u32::from_be_bytes(*word);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A82_7999u32),
                20..=39 => (b ^ c ^ d, 0x6ED9_EBA1u32),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDCu32),
                _ => (b ^ c ^ d, 0xCA62_C1D6u32),
            };
            let t = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = t;
        }
        h = [
            h[0].wrapping_add(a),
            h[1].wrapping_add(b),
            h[2].wrapping_add(c),
            h[3].wrapping_add(d),
            h[4].wrapping_add(e),
        ];
    }
    let mut out = [0u8; 20];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// Computes a SHA-256 digest over `data` via workspace-locked `sha2`.
#[must_use]
pub fn sha256_digest(data: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let mut out = [0u8; 32];
    out.copy_from_slice(&hasher.finalize());
    out
}

/// Encodes raw bytes to standard Base64 with `=` padding.
#[must_use]
pub fn base64_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for ch in bytes.chunks(3) {
        let n = (u32::from(ch[0]) << 16)
            | (ch.get(1).copied().map_or(0, u32::from) << 8)
            | ch.get(2).copied().map_or(0, u32::from);
        out.push(B64_TABLE[((n >> 18) & 0x3F) as usize] as char);
        out.push(B64_TABLE[((n >> 12) & 0x3F) as usize] as char);
        out.push(if ch.len() > 1 { B64_TABLE[((n >> 6) & 0x3F) as usize] as char } else { '=' });
        out.push(if ch.len() > 2 { B64_TABLE[(n & 0x3F) as usize] as char } else { '=' });
    }
    out
}

fn b64_val(b: u8) -> Result<u32> {
    match b {
        b'A'..=b'Z' => Ok(u32::from(b - b'A')),
        b'a'..=b'z' => Ok(u32::from(b - b'a') + 26),
        b'0'..=b'9' => Ok(u32::from(b - b'0') + 52),
        b'+' => Ok(62),
        b'/' => Ok(63),
        _ => Err(InterchangeError::ImfParse("invalid Base64 character".to_owned())),
    }
}

/// Decodes standard Base64 with strict alphabet and padding validation.
pub fn base64_decode(input: &str) -> Result<Vec<u8>> {
    let raw: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if raw.is_empty() {
        return Ok(Vec::new());
    }
    if !raw.len().is_multiple_of(4) {
        return Err(InterchangeError::ImfParse("invalid Base64 length".to_owned()));
    }
    let mut out = Vec::with_capacity(raw.len() / 4 * 3);
    let chunks = raw.as_chunks::<4>().0;
    for (ci, ch) in chunks.iter().enumerate() {
        let is_last = ci + 1 == chunks.len();
        let pad = usize::from(ch[2] == b'=') + usize::from(ch[3] == b'=');
        if (pad > 0 && !is_last) || (ch[2] == b'=' && ch[3] != b'=') {
            return Err(InterchangeError::ImfParse("invalid Base64 padding".to_owned()));
        }
        let (v0, v1) = (b64_val(ch[0])?, b64_val(ch[1])?);
        let v2 = if ch[2] == b'=' { 0 } else { b64_val(ch[2])? };
        let v3 = if ch[3] == b'=' { 0 } else { b64_val(ch[3])? };
        if (pad == 1 && (v2 & 0x03) != 0) || (pad == 2 && (v1 & 0x0F) != 0) {
            return Err(InterchangeError::ImfParse("non-zero Base64 padding bits".to_owned()));
        }
        let n = (v0 << 18) | (v1 << 12) | (v2 << 6) | v3;
        out.push(((n >> 16) & 0xFF) as u8);
        if pad < 2 {
            out.push(((n >> 8) & 0xFF) as u8);
        }
        if pad == 0 {
            out.push((n & 0xFF) as u8);
        }
    }
    Ok(out)
}

/// Constant-time byte slice equality check for digest comparisons.
#[must_use]
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b.iter()).fold(0u8, |acc, (&x, &y)| acc | (x ^ y)) == 0
}

/// Validates a strict POSIX relative IMF path, rejecting traversal and control vectors.
pub fn validate_imf_relative_path(path: &str) -> Result<()> {
    let sec = |msg: &str| InterchangeError::ImfSecurity(format!("unsafe IMF path '{path}': {msg}"));
    if path.is_empty() {
        return Err(sec("empty path"));
    }
    if path.starts_with('/') {
        return Err(sec("leading slash forbidden"));
    }
    if path.contains('\\') {
        return Err(sec("backslash forbidden"));
    }
    if path.bytes().any(|b| b == 0 || b < 0x20 || b == 0x7F) {
        return Err(sec("NUL or control char forbidden"));
    }
    let b = path.as_bytes();
    if b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':' {
        return Err(sec("drive prefix forbidden"));
    }
    let low = path.to_ascii_lowercase();
    if low.contains("%2e") || low.contains("%2f") || low.contains("%5c") {
        return Err(sec("percent-encoded traversal forbidden"));
    }
    if path.split('/').any(|seg| seg.is_empty() || seg == "." || seg == "..") {
        return Err(sec("empty, '.', or '..' segment forbidden"));
    }
    Ok(())
}
