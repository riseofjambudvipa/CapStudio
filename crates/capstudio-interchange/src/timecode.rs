// SPDX-License-Identifier: Apache-2.0

//! Exact rational timebases and SMPTE ST 12-1 Drop-Frame / Non-Drop-Frame timecode math.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::error::{InterchangeError, Result};

/// Exact rational frame rate (`numerator / denominator` frames per second).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Timebase {
    /// Frames per `denominator` seconds (e.g., `30000` for 29.97 fps, `24` for 24 fps).
    pub numerator: u32,
    /// Denominator in seconds (e.g., `1001` for NTSC fractional rates, `1` for integer rates).
    pub denominator: u32,
}

impl Timebase {
    /// 23.976 fps (`24000/1001`) — strictly Non-Drop-Frame per SMPTE ST 12-1.
    pub const FPS_23_976: Self = Self {
        numerator: 24_000,
        denominator: 1_001,
    };
    /// 24 fps (`24/1`) — Non-Drop-Frame.
    pub const FPS_24: Self = Self {
        numerator: 24,
        denominator: 1,
    };
    /// 25 fps (`25/1`) — PAL / EBU Non-Drop-Frame.
    pub const FPS_25: Self = Self {
        numerator: 25,
        denominator: 1,
    };
    /// 29.97 fps (`30000/1001`) — NTSC, supports Drop-Frame and Non-Drop-Frame.
    pub const FPS_29_97: Self = Self {
        numerator: 30_000,
        denominator: 1_001,
    };
    /// 30 fps (`30/1`) — Non-Drop-Frame.
    pub const FPS_30: Self = Self {
        numerator: 30,
        denominator: 1,
    };
    /// 50 fps (`50/1`) — Non-Drop-Frame.
    pub const FPS_50: Self = Self {
        numerator: 50,
        denominator: 1,
    };
    /// 59.94 fps (`60000/1001`) — NTSC high frame rate, supports Drop-Frame and Non-Drop-Frame.
    pub const FPS_59_94: Self = Self {
        numerator: 60_000,
        denominator: 1_001,
    };
    /// 60 fps (`60/1`) — Non-Drop-Frame.
    pub const FPS_60: Self = Self {
        numerator: 60,
        denominator: 1,
    };

    /// Constructs a validated, reduced rational timebase.
    pub fn new(numerator: u32, denominator: u32) -> Result<Self> {
        if numerator == 0 || denominator == 0 {
            return Err(InterchangeError::InvalidTimebase {
                numerator,
                denominator,
            });
        }
        let g = gcd_u32(numerator, denominator);
        Ok(Self {
            numerator: numerator / g,
            denominator: denominator / g,
        })
    }

    /// Returns the reduced form of this timebase.
    #[must_use]
    pub fn reduced(self) -> Self {
        if self.numerator == 0 || self.denominator == 0 {
            return self;
        }
        let g = gcd_u32(self.numerator, self.denominator);
        Self {
            numerator: self.numerator / g,
            denominator: self.denominator / g,
        }
    }

    /// Floating-point frames per second (`numerator / denominator`).
    #[must_use]
    pub fn as_f64(self) -> f64 {
        f64::from(self.numerator) / f64::from(self.denominator)
    }

    /// Nominal integer frames per second rounded to the nearest integer (e.g., 29.97 -> 30).
    #[must_use]
    pub fn nominal_fps(self) -> u32 {
        self.as_f64().round() as u32
    }

    /// Returns `true` iff SMPTE ST 12-1 Drop-Frame counting is valid for this timebase.
    ///
    /// Only `30000/1001` (29.97) and `60000/1001` (59.94) support Drop-Frame.
    /// `24000/1001` (23.976) and all integer rates return `false`.
    #[must_use]
    pub fn supports_drop_frame(self) -> bool {
        let r = self.reduced();
        matches!(
            (r.numerator, r.denominator),
            (30_000, 1_001) | (60_000, 1_001)
        )
    }

    /// Number of frame labels dropped at the start of every non-10th minute in Drop-Frame mode.
    #[must_use]
    pub fn drop_frames_per_minute(self) -> u64 {
        let r = self.reduced();
        match (r.numerator, r.denominator) {
            (30_000, 1_001) => 2,
            (60_000, 1_001) => 4,
            _ => 0,
        }
    }

    /// Total number of frames in one 24-hour SMPTE rollover period.
    pub fn frames_per_24h(self, drop_frame: bool) -> Result<u64> {
        if drop_frame {
            if !self.supports_drop_frame() {
                return Err(InterchangeError::UnsupportedDropFrame {
                    timebase: self.to_string(),
                });
            }
            let fps = u64::from(self.nominal_fps());
            let drop = self.drop_frames_per_minute();
            let frames_per_10min = 10 * 60 * fps - 9 * drop;
            Ok(24 * 6 * frames_per_10min)
        } else {
            let fps = u64::from(self.nominal_fps());
            if fps == 0 {
                return Err(InterchangeError::InvalidTimebase {
                    numerator: self.numerator,
                    denominator: self.denominator,
                });
            }
            Ok(24 * 3_600 * fps)
        }
    }

    /// Formats the reciprocal frame duration in FCPXML rational-seconds syntax (e.g. `1001/30000s`).
    #[must_use]
    pub fn fcpxml_frame_duration(self) -> String {
        let r = self.reduced();
        format!("{}/{}s", r.denominator, r.numerator)
    }

    /// Parses an FCPXML `frameDuration` attribute (e.g. `1001/30000s`, `1/24s`) into a [`Timebase`].
    pub fn from_fcpxml_frame_duration(raw: &str) -> Result<Self> {
        let trimmed = raw.trim().strip_suffix('s').ok_or_else(|| {
            InterchangeError::InvalidRationalTime(format!(
                "missing trailing 's' in frameDuration: {raw}"
            ))
        })?;
        let (dur_num, dur_den) = if let Some((a, b)) = trimmed.split_once('/') {
            let n: u32 = a
                .parse()
                .map_err(|_| InterchangeError::InvalidRationalTime(raw.to_owned()))?;
            let d: u32 = b
                .parse()
                .map_err(|_| InterchangeError::InvalidRationalTime(raw.to_owned()))?;
            (n, d)
        } else {
            let n: u32 = trimmed
                .parse()
                .map_err(|_| InterchangeError::InvalidRationalTime(raw.to_owned()))?;
            (n, 1)
        };
        // Reciprocal of frame duration (dur_num / dur_den seconds per frame) is dur_den / dur_num fps.
        Self::new(dur_den, dur_num)
    }
}

impl fmt::Display for Timebase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.denominator == 1 {
            write!(f, "{}", self.numerator)
        } else {
            write!(f, "{}/{}", self.numerator, self.denominator)
        }
    }
}

/// SMPTE ST 12-1 timecode value (`HH:MM:SS;FF` for Drop-Frame, `HH:MM:SS:FF` for Non-Drop-Frame).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Timecode {
    pub hours: u8,
    pub minutes: u8,
    pub seconds: u8,
    pub frames: u8,
    pub timebase: Timebase,
    pub drop_frame: bool,
}

impl Timecode {
    /// Constructs a validated SMPTE ST 12-1 timecode.
    pub fn new(
        hours: u8,
        minutes: u8,
        seconds: u8,
        frames: u8,
        timebase: Timebase,
        drop_frame: bool,
    ) -> Result<Self> {
        if timebase.numerator == 0 || timebase.denominator == 0 {
            return Err(InterchangeError::InvalidTimebase {
                numerator: timebase.numerator,
                denominator: timebase.denominator,
            });
        }
        if drop_frame && !timebase.supports_drop_frame() {
            return Err(InterchangeError::UnsupportedDropFrame {
                timebase: timebase.to_string(),
            });
        }
        if hours >= 24 {
            return Err(InterchangeError::InvalidTimecodeComponent {
                field: "hours",
                value: u64::from(hours),
                max: 23,
            });
        }
        if minutes >= 60 {
            return Err(InterchangeError::InvalidTimecodeComponent {
                field: "minutes",
                value: u64::from(minutes),
                max: 59,
            });
        }
        if seconds >= 60 {
            return Err(InterchangeError::InvalidTimecodeComponent {
                field: "seconds",
                value: u64::from(seconds),
                max: 59,
            });
        }
        let max_frame = timebase.nominal_fps().saturating_sub(1);
        if u32::from(frames) > max_frame {
            return Err(InterchangeError::InvalidTimecodeComponent {
                field: "frames",
                value: u64::from(frames),
                max: u64::from(max_frame),
            });
        }
        if drop_frame
            && seconds == 0
            && !minutes.is_multiple_of(10)
            && u64::from(frames) < timebase.drop_frames_per_minute()
        {
            return Err(InterchangeError::DroppedFrameNumber {
                timecode: format!("{hours:02}:{minutes:02}:{seconds:02};{frames:02}"),
            });
        }
        Ok(Self {
            hours,
            minutes,
            seconds,
            frames,
            timebase: timebase.reduced(),
            drop_frame,
        })
    }

    /// Converts a zero-based frame index to a SMPTE ST 12-1 timecode with 24-hour rollover.
    pub fn from_frames(frame: u64, timebase: Timebase, drop_frame: bool) -> Result<Self> {
        if timebase.numerator == 0 || timebase.denominator == 0 {
            return Err(InterchangeError::InvalidTimebase {
                numerator: timebase.numerator,
                denominator: timebase.denominator,
            });
        }
        if drop_frame && !timebase.supports_drop_frame() {
            return Err(InterchangeError::UnsupportedDropFrame {
                timebase: timebase.to_string(),
            });
        }

        let rollover = timebase.frames_per_24h(drop_frame)?;
        let fps = u64::from(timebase.nominal_fps());
        if rollover == 0 || fps == 0 {
            return Err(InterchangeError::InvalidTimebase {
                numerator: timebase.numerator,
                denominator: timebase.denominator,
            });
        }
        let f = frame % rollover;

        let adjusted = if drop_frame {
            let drop = timebase.drop_frames_per_minute();
            let frames_per_10min = 10 * 60 * fps - 9 * drop;
            let frames_per_min_dropped = 60 * fps - drop;
            let d = f / frames_per_10min;
            let m = f % frames_per_10min;
            let extra_drops = if m < drop {
                0
            } else {
                ((m - drop) / frames_per_min_dropped) * drop
            };
            f + 9 * drop * d + extra_drops
        } else {
            f
        };

        let frames = (adjusted % fps) as u8;
        let total_seconds = adjusted / fps;
        let seconds = (total_seconds % 60) as u8;
        let total_minutes = total_seconds / 60;
        let minutes = (total_minutes % 60) as u8;
        let hours = (total_minutes / 60) as u8;

        Self::new(hours, minutes, seconds, frames, timebase, drop_frame)
    }

    /// Converts this timecode back to a zero-based frame count within the 24-hour cycle.
    #[must_use]
    pub fn to_frames(self) -> u64 {
        let fps = u64::from(self.timebase.nominal_fps());
        let total_minutes = u64::from(self.hours) * 60 + u64::from(self.minutes);
        let nominal =
            (total_minutes * 60 + u64::from(self.seconds)) * fps + u64::from(self.frames);
        if self.drop_frame {
            let drop = self.timebase.drop_frames_per_minute();
            let dropped = drop * (total_minutes - total_minutes / 10);
            nominal - dropped
        } else {
            nominal
        }
    }

    /// Parses a SMPTE ST 12-1 string (`HH:MM:SS;FF` for DF or `HH:MM:SS:FF` for NDF).
    pub fn parse(input: &str, timebase: Timebase) -> Result<Self> {
        let bytes = input.as_bytes();
        if bytes.len() != 11
            || bytes[2] != b':'
            || bytes[5] != b':'
            || (bytes[8] != b':' && bytes[8] != b';')
        {
            return Err(InterchangeError::InvalidTimecodeFormat(input.to_owned()));
        }
        let drop_frame = bytes[8] == b';';
        let hours = parse_two_digits(&input[0..2], input)?;
        let minutes = parse_two_digits(&input[3..5], input)?;
        let seconds = parse_two_digits(&input[6..8], input)?;
        let frames = parse_two_digits(&input[9..11], input)?;
        Self::new(hours, minutes, seconds, frames, timebase, drop_frame)
    }
}

impl fmt::Display for Timecode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sep = if self.drop_frame { ';' } else { ':' };
        write!(
            f,
            "{:02}:{:02}:{:02}{}{:02}",
            self.hours, self.minutes, self.seconds, sep, self.frames
        )
    }
}

fn parse_two_digits(slice: &str, full: &str) -> Result<u8> {
    if !slice.bytes().all(|b| b.is_ascii_digit()) {
        return Err(InterchangeError::InvalidTimecodeFormat(full.to_owned()));
    }
    slice
        .parse::<u8>()
        .map_err(|_| InterchangeError::InvalidTimecodeFormat(full.to_owned()))
}

fn gcd_u32(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}
