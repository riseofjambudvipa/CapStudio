// SPDX-License-Identifier: Apache-2.0

//! Cross-platform `typed-path` Zip-Slip and path-portability guard for `.capstudio`
//! project archives and `ADR-005` Ultra-HD Emoji Packs.

use serde::{Deserialize, Deserializer, Serialize};
use typed_path::{Utf8UnixComponent, Utf8UnixPath, Utf8WindowsComponent, Utf8WindowsPath};

use crate::error::{PackagingError, PackagingResult};

const WINDOWS_RESERVED_NAMES: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// A validated, canonical forward-slash UTF-8 relative path safe for extraction on
/// Windows, macOS, Linux, Android, iOS, and Web OPFS.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct NormalizedArchivePath(String);

impl<'de> Deserialize<'de> for NormalizedArchivePath {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw).map_err(serde::de::Error::custom)
    }
}

impl NormalizedArchivePath {
    /// Parses and validates `raw` against both Unix and Windows `typed-path` semantics,
    /// blocking Zip-Slip traversal, drive prefixes, UNC paths, NUL bytes, and Windows
    /// reserved device names.
    pub fn parse(raw: &str) -> PackagingResult<Self> {
        if raw.is_empty() {
            return Err(PackagingError::InvalidArchivePath {
                path: raw.to_owned(),
                reason: "archive path cannot be empty".to_owned(),
            });
        }
        if raw.contains('\0') {
            return Err(PackagingError::ZipSlipDetected {
                path: raw.to_owned(),
                reason: "NUL byte forbidden in archive path".to_owned(),
            });
        }

        // Check Windows path semantics first (catches drive letters, UNC prefixes, backslashes).
        let win_path = Utf8WindowsPath::new(raw);
        let mut segments: Vec<String> = Vec::new();
        for comp in win_path.components() {
            match comp {
                Utf8WindowsComponent::Prefix(_) | Utf8WindowsComponent::RootDir => {
                    return Err(PackagingError::ZipSlipDetected {
                        path: raw.to_owned(),
                        reason: "absolute path, UNC path, or drive prefix is forbidden".to_owned(),
                    });
                }
                Utf8WindowsComponent::ParentDir => {
                    return Err(PackagingError::ZipSlipDetected {
                        path: raw.to_owned(),
                        reason: "parent directory (`..`) traversal is forbidden".to_owned(),
                    });
                }
                Utf8WindowsComponent::CurDir => {
                    return Err(PackagingError::InvalidArchivePath {
                        path: raw.to_owned(),
                        reason: "dot (`.`) path segment is forbidden; use canonical relative paths"
                            .to_owned(),
                    });
                }
                Utf8WindowsComponent::Normal(seg) => {
                    validate_segment(raw, seg)?;
                    segments.push(seg.to_owned());
                }
            }
        }

        if segments.is_empty() {
            return Err(PackagingError::InvalidArchivePath {
                path: raw.to_owned(),
                reason: "archive path must contain at least one normal segment".to_owned(),
            });
        }

        let canonical = segments.join("/");

        // Double-check the canonicalized forward-slash path under Unix typed-path semantics.
        let unix_path = Utf8UnixPath::new(&canonical);
        for comp in unix_path.components() {
            match comp {
                Utf8UnixComponent::Normal(_) => {}
                Utf8UnixComponent::RootDir | Utf8UnixComponent::ParentDir => {
                    return Err(PackagingError::ZipSlipDetected {
                        path: raw.to_owned(),
                        reason: "canonical path failed Unix Zip-Slip verification".to_owned(),
                    });
                }
                Utf8UnixComponent::CurDir => {
                    return Err(PackagingError::InvalidArchivePath {
                        path: raw.to_owned(),
                        reason: "canonical path cannot contain `.`".to_owned(),
                    });
                }
            }
        }

        Ok(Self(canonical))
    }

    /// Returns the canonical forward-slash UTF-8 path string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn validate_segment(full_path: &str, segment: &str) -> PackagingResult<()> {
    if segment.is_empty() {
        return Err(PackagingError::InvalidArchivePath {
            path: full_path.to_owned(),
            reason: "empty path segment is forbidden".to_owned(),
        });
    }
    if segment.ends_with('.') || segment.ends_with(' ') {
        return Err(PackagingError::InvalidArchivePath {
            path: full_path.to_owned(),
            reason: format!("segment `{segment}` cannot end with a dot or space"),
        });
    }
    if segment.chars().any(|c| {
        c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*')
    }) {
        return Err(PackagingError::InvalidArchivePath {
            path: full_path.to_owned(),
            reason: format!("segment `{segment}` contains cross-platform forbidden characters"),
        });
    }
    let stem = segment.split('.').next().unwrap_or(segment);
    if WINDOWS_RESERVED_NAMES
        .iter()
        .any(|reserved| reserved.eq_ignore_ascii_case(stem))
    {
        return Err(PackagingError::InvalidArchivePath {
            path: full_path.to_owned(),
            reason: format!("segment `{segment}` uses a Windows reserved device name"),
        });
    }
    Ok(())
}
