// SPDX-License-Identifier: Apache-2.0

//! Milestone 39.4C — 2026 platform delivery, CICP color, loudness, and HLS/CMAF ABR validator.

use serde::{Deserialize, Serialize};

use crate::error::PublishResult;

/// Target delivery platform profile for 2026 publishing audits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeliveryPlatform2026 {
    /// YouTube 4K HDR VOD (Fast Start `moov` first, no edit lists, HDR CICP).
    YouTube4kHdr,
    /// YouTube Live ingest (rejects AV1 HDR Live).
    YouTubeLive,
    /// TikTok vertical delivery (file size, width, and bitrate caps).
    TikTok,
    /// Instagram Reels delivery (file size, width, and bitrate caps).
    InstagramReels,
    /// LinkedIn video delivery (file size, width, and bitrate caps).
    LinkedIn,
    /// EBU R 128 broadcast loudness (`-23.0 ± 0.2 LUFS`, `<= -1.0 dBTP`).
    BroadcastEbuR128,
    /// ATSC A/85 broadcast loudness (`-24.0 ± 2.0 LKFS`, `<= -2.0 dBTP`).
    BroadcastAtscA85,
}

/// ISO/IEC 23091-2 CICP color metadata tags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CicpColorTag {
    /// Colour primaries code (`9` = BT.2020, `1` = BT.709).
    pub primaries: u8,
    /// Transfer characteristics code (`16` = PQ, `18` = HLG, `1` = BT.709).
    pub transfer: u8,
    /// Matrix coefficients code (`9` = BT.2020 NCL, `1` = BT.709).
    pub matrix: u8,
    /// Bit depth per channel (`8` or `10`).
    pub bit_depth: u8,
    /// Full-range flag (`false` for broadcast limited range).
    pub full_range: bool,
}

/// Single adaptive-bitrate (ABR) ladder rung measured for HLS/CMAF compliance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AbrLadderRung {
    /// Video frame width in pixels.
    pub width: u32,
    /// Video frame height in pixels.
    pub height: u32,
    /// Frame rate in frames per second.
    pub fps: f32,
    /// Declared `AVERAGE-BANDWIDTH` in bits per second.
    pub declared_avg_bps: u64,
    /// Measured average bitrate in bits per second.
    pub measured_avg_bps: u64,
    /// Measured peak segment bitrate in bits per second.
    pub measured_peak_bps: u64,
    /// Keyframe (IDR) interval in seconds.
    pub keyframe_interval_sec: f32,
    /// Media segment duration in seconds.
    pub segment_duration_sec: f32,
}

/// Input bundle for [`audit_delivery_2026`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeliveryAuditInput {
    /// Target publishing platform profile.
    pub platform: DeliveryPlatform2026,
    /// Video codec name (e.g., `"hevc"`, `"av1"`, `"h264"`).
    pub codec: String,
    /// `true` when MP4 `moov` box precedes `mdat` (Fast Start).
    pub container_moov_first: bool,
    /// `true` when MP4 edit lists (`edts`/`elst`) are present.
    pub has_edit_lists: bool,
    /// Encoded file size in bytes.
    pub file_size_bytes: u64,
    /// Stream CICP color metadata.
    pub cicp: CicpColorTag,
    /// Integrated loudness in LUFS / LKFS.
    pub integrated_lufs: f32,
    /// Maximum true peak in dBTP.
    pub true_peak_dbtp: f32,
    /// Optional ABR ladder rungs to audit against Apple HLS/CMAF rules.
    pub ladder: Vec<AbrLadderRung>,
}

/// Audit outcome returned by [`audit_delivery_2026`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliveryAuditReport {
    /// `true` when zero violations were found.
    pub passed: bool,
    /// Human-readable violation messages (empty when `passed`).
    pub violations: Vec<String>,
}

fn is_valid_hdr_cicp(c: CicpColorTag) -> bool {
    c.primaries == 9
        && (c.transfer == 16 || c.transfer == 18)
        && c.matrix == 9
        && c.bit_depth >= 10
}

fn audit_cicp_mismatch(c: CicpColorTag, violations: &mut Vec<String>) {
    if c.primaries == 9 && c.transfer == 1 && c.matrix == 9 {
        violations.push("mismatched CICP 9/1/9 (BT.2020 primaries with BT.709 transfer)".to_owned());
    }
}

fn audit_abr_ladder(ladder: &[AbrLadderRung], violations: &mut Vec<String>) {
    for (idx, rung) in ladder.iter().enumerate() {
        if rung.declared_avg_bps == 0 || rung.measured_avg_bps == 0 {
            violations.push(format!("ABR rung {idx}: bitrate must be non-zero"));
            continue;
        }
        let declared = rung.declared_avg_bps as f64;
        let measured = rung.measured_avg_bps as f64;
        let deviation = (measured - declared).abs() / declared;
        if deviation > 0.10 {
            violations.push(format!(
                "ABR rung {idx}: measured_avg_bps ({}) deviates by {:.1}% from declared_avg_bps ({}) (max ±10%)",
                rung.measured_avg_bps,
                deviation * 100.0,
                rung.declared_avg_bps
            ));
        }
        if rung.measured_peak_bps > rung.measured_avg_bps.saturating_mul(2) {
            violations.push(format!(
                "ABR rung {idx}: measured_peak_bps ({}) exceeds 200% of measured_avg_bps ({})",
                rung.measured_peak_bps, rung.measured_avg_bps
            ));
        }
        if !rung.segment_duration_sec.is_finite() || !rung.keyframe_interval_sec.is_finite() {
            violations.push(format!(
                "ABR rung {idx}: segment_duration_sec and keyframe_interval_sec must be finite"
            ));
        } else if rung.segment_duration_sec > 0.0
            && rung.keyframe_interval_sec > rung.segment_duration_sec + 1e-3
        {
            violations.push(format!(
                "ABR rung {idx}: keyframe_interval_sec ({}) exceeds segment_duration_sec ({})",
                rung.keyframe_interval_sec, rung.segment_duration_sec
            ));
        }
    }
}

fn check_social_caps(
    input: &DeliveryAuditInput,
    label: &str,
    max_bytes: u64,
    max_width: u32,
    max_avg_bps: u64,
    violations: &mut Vec<String>,
) {
    if input.file_size_bytes > max_bytes {
        violations.push(format!(
            "{label}: file_size_bytes ({}) exceeds limit ({max_bytes})",
            input.file_size_bytes
        ));
    }
    for (idx, rung) in input.ladder.iter().enumerate() {
        if rung.width > max_width {
            violations.push(format!(
                "{label}: rung {idx} width ({}) exceeds limit ({max_width})",
                rung.width
            ));
        }
        if rung.measured_avg_bps > max_avg_bps {
            violations.push(format!(
                "{label}: rung {idx} measured_avg_bps ({}) exceeds limit ({max_avg_bps})",
                rung.measured_avg_bps
            ));
        }
    }
}

/// Audits an export bundle against 2026 platform delivery, CICP, loudness, and HLS/CMAF specs.
pub fn audit_delivery_2026(input: &DeliveryAuditInput) -> PublishResult<DeliveryAuditReport> {
    let mut violations = Vec::new();
    let codec_lower = input.codec.to_ascii_lowercase();

    audit_cicp_mismatch(input.cicp, &mut violations);

    match input.platform {
        DeliveryPlatform2026::YouTube4kHdr => {
            if !input.container_moov_first {
                violations.push("YouTube 4K HDR requires Fast Start (moov box first)".to_owned());
            }
            if input.has_edit_lists {
                violations.push("YouTube 4K HDR forbids MP4 edit lists (edts/elst)".to_owned());
            }
            if !is_valid_hdr_cicp(input.cicp) {
                violations.push(
                    "YouTube 4K HDR requires 10-bit CICP 9/16/9 (PQ) or 9/18/9 (HLG)".to_owned(),
                );
            }
        }
        DeliveryPlatform2026::YouTubeLive => {
            let is_hdr = input.cicp.transfer == 16 || input.cicp.transfer == 18;
            if codec_lower.contains("av1") && is_hdr {
                violations.push("YouTube Live rejects AV1 HDR streams".to_owned());
            }
        }
        DeliveryPlatform2026::TikTok => {
            check_social_caps(input, "TikTok", 500 * 1024 * 1024, 1080, 15_000_000, &mut violations);
        }
        DeliveryPlatform2026::InstagramReels => {
            check_social_caps(input, "InstagramReels", 1024 * 1024 * 1024, 1080, 15_000_000, &mut violations);
        }
        DeliveryPlatform2026::LinkedIn => {
            check_social_caps(input, "LinkedIn", 5 * 1024 * 1024 * 1024, 4096, 30_000_000, &mut violations);
        }
        DeliveryPlatform2026::BroadcastEbuR128 => {
            if !input.integrated_lufs.is_finite() || (input.integrated_lufs - (-23.0)).abs() > 0.2 {
                violations.push(format!("EBU R128 integrated loudness ({:.2} LUFS) outside -23.0 ± 0.2 LUFS", input.integrated_lufs));
            }
            if !input.true_peak_dbtp.is_finite() || input.true_peak_dbtp > -1.0 {
                violations.push(format!("EBU R128 true peak ({:.2} dBTP) exceeds -1.0 dBTP", input.true_peak_dbtp));
            }
        }
        DeliveryPlatform2026::BroadcastAtscA85 => {
            if !input.integrated_lufs.is_finite() || (input.integrated_lufs - (-24.0)).abs() > 2.0 {
                violations.push(format!("ATSC A/85 integrated loudness ({:.2} LKFS) outside -24.0 ± 2.0 LKFS", input.integrated_lufs));
            }
            if !input.true_peak_dbtp.is_finite() || input.true_peak_dbtp > -2.0 {
                violations.push(format!("ATSC A/85 true peak ({:.2} dBTP) exceeds -2.0 dBTP", input.true_peak_dbtp));
            }
        }
    }

    audit_abr_ladder(&input.ladder, &mut violations);

    Ok(DeliveryAuditReport { passed: violations.is_empty(), violations })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_rung() -> AbrLadderRung {
        AbrLadderRung {
            width: 1080,
            height: 1920,
            fps: 30.0,
            declared_avg_bps: 8_000_000,
            measured_avg_bps: 8_200_000,
            measured_peak_bps: 14_000_000,
            keyframe_interval_sec: 2.0,
            segment_duration_sec: 2.0,
        }
    }

    #[test]
    fn youtube_hdr_fast_start_cicp_and_live_av1_rules() {
        let valid_hdr = DeliveryAuditInput {
            platform: DeliveryPlatform2026::YouTube4kHdr,
            codec: "hevc".to_owned(),
            container_moov_first: true,
            has_edit_lists: false,
            file_size_bytes: 100_000_000,
            cicp: CicpColorTag {
                primaries: 9,
                transfer: 16,
                matrix: 9,
                bit_depth: 10,
                full_range: false,
            },
            integrated_lufs: -14.0,
            true_peak_dbtp: -1.0,
            ladder: vec![sample_rung()],
        };
        assert!(audit_delivery_2026(&valid_hdr).expect("audit").passed);

        let mut bad_cicp = valid_hdr.clone();
        bad_cicp.cicp.transfer = 1;
        bad_cicp.container_moov_first = false;
        bad_cicp.has_edit_lists = true;
        let r = audit_delivery_2026(&bad_cicp).expect("audit bad");
        assert!(!r.passed);
        assert!(r.violations.len() >= 3);

        let mut av1_live = valid_hdr;
        av1_live.platform = DeliveryPlatform2026::YouTubeLive;
        av1_live.codec = "av1".to_owned();
        assert!(!audit_delivery_2026(&av1_live).expect("audit live").passed);
    }

    #[test]
    fn broadcast_loudness_and_abr_ladder_checks() {
        let ebu = DeliveryAuditInput {
            platform: DeliveryPlatform2026::BroadcastEbuR128,
            codec: "h264".to_owned(),
            container_moov_first: true,
            has_edit_lists: false,
            file_size_bytes: 50_000_000,
            cicp: CicpColorTag {
                primaries: 1,
                transfer: 1,
                matrix: 1,
                bit_depth: 8,
                full_range: false,
            },
            integrated_lufs: -23.1,
            true_peak_dbtp: -1.2,
            ladder: vec![sample_rung()],
        };
        assert!(audit_delivery_2026(&ebu).expect("ebu").passed);

        let mut bad_atsc = ebu;
        bad_atsc.platform = DeliveryPlatform2026::BroadcastAtscA85;
        bad_atsc.true_peak_dbtp = -1.5;
        bad_atsc.ladder[0].measured_avg_bps = 10_000_000;
        bad_atsc.ladder[0].measured_peak_bps = 25_000_000;
        let r = audit_delivery_2026(&bad_atsc).expect("atsc");
        assert!(!r.passed);
        assert_eq!(r.violations.len(), 3);
    }
}
