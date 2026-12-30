// SPDX-License-Identifier: Apache-2.0

//! Local Audience Retention CSV Heatmap importer (zero network calls, zero silent telemetry).

use serde::{Deserialize, Serialize};

use crate::error::{PublishError, PublishResult};

/// A single timestamped audience retention sample.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RetentionPoint {
    pub timestamp_sec: f64,
    /// Percentage of viewers watching at `timestamp_sec` (`0.0..=200.0`, >100% indicates replays).
    pub retention_pct: f64,
}

/// Detected steep audience drop-off segment for timeline red-zone highlighting.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DropOffMarker {
    pub start_sec: f64,
    pub end_sec: f64,
    /// Positive percentage-point drop (`from_pct - to_pct`).
    pub drop_pct: f64,
}

/// Parsed local retention curve and computed heatmap diagnostics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RetentionHeatmap {
    pub points: Vec<RetentionPoint>,
    pub average_retention_pct: f64,
    pub peak_retention_pct: f64,
    pub drop_offs: Vec<DropOffMarker>,
}

impl RetentionHeatmap {
    /// Parses a local two-column CSV (`timestamp_sec,retention_pct`) with optional header row
    /// and flags consecutive drops exceeding `drop_threshold_pct`.
    pub fn from_csv(csv_text: &str, drop_threshold_pct: f64) -> PublishResult<Self> {
        if !drop_threshold_pct.is_finite() || drop_threshold_pct <= 0.0 {
            return Err(PublishError::InvalidRetentionCsv {
                line: 0,
                reason: "drop_threshold_pct must be finite and positive".to_owned(),
            });
        }

        const MAX_RETENTION_CSV_BYTES: usize = 8 * 1024 * 1024;
        const MAX_RETENTION_ROWS: usize = 100_000;
        if csv_text.len() > MAX_RETENTION_CSV_BYTES {
            return Err(PublishError::InvalidRetentionCsv {
                line: 0,
                reason: "retention CSV exceeds 8 MiB size limit".to_owned(),
            });
        }
        let mut points = Vec::new();
        let mut prev_ts: Option<f64> = None;

        for (idx, raw_line) in csv_text.lines().enumerate() {
            if points.len() >= MAX_RETENTION_ROWS {
                return Err(PublishError::InvalidRetentionCsv {
                    line: idx + 1,
                    reason: "retention CSV exceeds maximum row limit (100000)".to_owned(),
                });
            }
            let line_no = idx + 1;
            let trimmed = raw_line.trim();
            if trimmed.is_empty() {
                continue;
            }

            let mut parts = trimmed.split(',');
            let first = parts.next().map(str::trim).unwrap_or_default();
            let second = parts.next().map(str::trim).unwrap_or_default();
            if parts.next().is_some() {
                return Err(PublishError::InvalidRetentionCsv {
                    line: line_no,
                    reason: "expected exactly 2 comma-separated columns".to_owned(),
                });
            }

            // Skip header row if the first non-empty line is non-numeric text.
            if points.is_empty() && first.parse::<f64>().is_err() && second.parse::<f64>().is_err() {
                continue;
            }

            let timestamp_sec = first.parse::<f64>().map_err(|_| PublishError::InvalidRetentionCsv {
                line: line_no,
                reason: format!("invalid timestamp '{first}'"),
            })?;
            let retention_pct =
                second.parse::<f64>().map_err(|_| PublishError::InvalidRetentionCsv {
                    line: line_no,
                    reason: format!("invalid retention percentage '{second}'"),
                })?;

            if !timestamp_sec.is_finite() || timestamp_sec < 0.0 {
                return Err(PublishError::InvalidRetentionCsv {
                    line: line_no,
                    reason: "timestamp must be finite and >= 0".to_owned(),
                });
            }
            if let Some(prev) = prev_ts
                && timestamp_sec <= prev
            {
                return Err(PublishError::InvalidRetentionCsv {
                    line: line_no,
                    reason: "timestamps must be strictly increasing".to_owned(),
                });
            }
            if !retention_pct.is_finite() || !(0.0..=200.0).contains(&retention_pct) {
                return Err(PublishError::InvalidRetentionCsv {
                    line: line_no,
                    reason: "retention_pct must be within 0.0..=200.0".to_owned(),
                });
            }

            prev_ts = Some(timestamp_sec);
            points.push(RetentionPoint {
                timestamp_sec,
                retention_pct,
            });
        }

        if points.len() < 2 {
            return Err(PublishError::InvalidRetentionCsv {
                line: 0,
                reason: "at least 2 valid retention data rows are required".to_owned(),
            });
        }

        let sum: f64 = points.iter().map(|p| p.retention_pct).sum();
        let average_retention_pct = sum / points.len() as f64;
        let peak_retention_pct = points
            .iter()
            .map(|p| p.retention_pct)
            .fold(0.0_f64, f64::max);

        let mut drop_offs = Vec::new();
        for pair in points.windows(2) {
            let delta = pair[0].retention_pct - pair[1].retention_pct;
            if delta >= drop_threshold_pct {
                drop_offs.push(DropOffMarker {
                    start_sec: pair[0].timestamp_sec,
                    end_sec: pair[1].timestamp_sec,
                    drop_pct: delta,
                });
            }
        }

        Ok(Self {
            points,
            average_retention_pct,
            peak_retention_pct,
            drop_offs,
        })
    }
}
