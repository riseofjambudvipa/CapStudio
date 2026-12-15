// SPDX-License-Identifier: Apache-2.0

//! Typed error definitions for RSS/Atom trend ingestion, deduplication, and hook scoring.

use thiserror::Error;

/// Result alias for all `capstudio-trends` operations.
pub type TrendsResult<T> = Result<T, TrendsError>;

/// Errors returned by feed parsing, URL safety checks, HTTP fetch, scoring, or topic queueing.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum TrendsError {
    /// Feed document is empty or contains no valid RSS `<item>` or Atom `<entry>` nodes.
    #[error("invalid RSS/Atom feed XML: {reason}")]
    InvalidFeedXml {
        /// Reason XML parsing failed.
        reason: &'static str,
    },

    /// Signal URL uses a forbidden scheme or points to a private/loopback network host.
    #[error("unsafe or private signal URL blocked: '{url}'")]
    UnsafeSignalUrl {
        /// Rejected URL.
        url: String,
    },

    /// Hook scoring weights or deduplication thresholds are invalid.
    #[error("invalid trend engine configuration: {reason}")]
    InvalidConfig {
        /// Reason configuration validation failed.
        reason: &'static str,
    },

    /// Topic title is empty after trimming.
    #[error("topic title must not be empty")]
    EmptyTopicTitle,

    /// HTTP/HTTPS (`rustls`) transport or response limit failure while fetching a live feed.
    #[error("feed HTTP transport error: {detail}")]
    HttpTransport {
        /// Sanitized transport failure detail.
        detail: String,
    },
}
