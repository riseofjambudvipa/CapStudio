// SPDX-License-Identifier: Apache-2.0

//! Error types for font resolution, SVG stroke-draw trimming, and offline emoji indexing.

use thiserror::Error;

/// Unified result alias for `capstudio-text` operations.
pub type TextResult<T> = Result<T, TextError>;

/// Errors produced during font catalog operations, SVG `trim_path`, or emoji pack indexing.
#[derive(Debug, Error)]
pub enum TextError {
    /// SVG path `d` string could not be parsed by `kurbo`.
    #[error("invalid SVG path data: {0}")]
    InvalidSvgPath(String),

    /// Trim-path start/end/accuracy parameter was out of bounds or non-finite.
    #[error("invalid trim_path parameter: {0}")]
    InvalidTrimRange(String),

    /// Caller supplied an invalid argument or unsafe relative path.
    #[error("invalid text/emoji argument: {0}")]
    InvalidArgument(String),
}
