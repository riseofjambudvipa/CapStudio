// SPDX-License-Identifier: Apache-2.0

//! Typed errors for the CapStudio Pro Creator Template Engine and kinetic caption presets.

use thiserror::Error;

/// Result alias for `capstudio-templates` operations.
pub type TemplateResult<T> = Result<T, TemplateError>;

/// Failures raised while validating template inputs, compiling layered scenes, or
/// scheduling Captiono-style sound-synced kinetic caption cues.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum TemplateError {
    /// Required template slot was omitted from the render request.
    #[error("template `{template}` requires slot `{slot}`")]
    MissingRequiredSlot { template: String, slot: String },

    /// Provided slot value failed type, URL, or `#RRGGBB` color validation.
    #[error("invalid value for slot `{slot}`: {reason}")]
    InvalidSlotValue { slot: String, reason: String },

    /// Canvas dimensions, frame rate, or duration were out of valid bounds.
    #[error("invalid template canvas or duration: {reason}")]
    InvalidCanvas { reason: String },

    /// Word-level caption timestamps were empty, inverted, or overlapping.
    #[error("invalid caption timing: {reason}")]
    InvalidCaptionTiming { reason: String },
}
