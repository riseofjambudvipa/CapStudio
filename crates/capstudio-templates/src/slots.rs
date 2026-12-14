// SPDX-License-Identifier: Apache-2.0

//! Typed slot validation helpers for the CapStudio Pro Creator Template Engine.

use serde::{Deserialize, Serialize};

use crate::engine::TemplateCompileRequest;
use crate::error::{TemplateError, TemplateResult};

/// Typed slot values supplied by creators or the autonomous autopilot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TemplateSlotValue {
    /// Plain UTF-8 text (headline, quote, CTA).
    Text(String),
    /// Relative asset/media reference path or ID.
    MediaRef(String),
    /// Hex color (`#RRGGBB`).
    ColorHex(String),
    /// Ordered list of bullet strings.
    BulletList(Vec<String>),
    /// Public HTTPS URL (for `PasteALinkPromo`).
    HttpsUrl(String),
}

pub(crate) fn require_text(req: &TemplateCompileRequest, slot: &str) -> TemplateResult<String> {
    match req.slots.get(slot) {
        Some(TemplateSlotValue::Text(v)) if !v.trim().is_empty() => Ok(v.trim().to_owned()),
        Some(_) => Err(TemplateError::InvalidSlotValue {
            slot: slot.to_owned(),
            reason: "expected non-empty Text slot".to_owned(),
        }),
        None => Err(TemplateError::MissingRequiredSlot {
            template: req.template.slug().to_owned(),
            slot: slot.to_owned(),
        }),
    }
}

pub(crate) fn require_media_ref(
    req: &TemplateCompileRequest,
    slot: &str,
) -> TemplateResult<String> {
    match req.slots.get(slot) {
        Some(TemplateSlotValue::MediaRef(v)) if !v.trim().is_empty() && !v.contains("..") => {
            Ok(v.trim().to_owned())
        }
        Some(_) => Err(TemplateError::InvalidSlotValue {
            slot: slot.to_owned(),
            reason: "expected safe non-empty MediaRef without `..`".to_owned(),
        }),
        None => Err(TemplateError::MissingRequiredSlot {
            template: req.template.slug().to_owned(),
            slot: slot.to_owned(),
        }),
    }
}

pub(crate) fn require_bullet_list(
    req: &TemplateCompileRequest,
    slot: &str,
) -> TemplateResult<Vec<String>> {
    match req.slots.get(slot) {
        Some(TemplateSlotValue::BulletList(items))
            if !items.is_empty() && items.iter().all(|s| !s.trim().is_empty()) =>
        {
            Ok(items.clone())
        }
        Some(_) => Err(TemplateError::InvalidSlotValue {
            slot: slot.to_owned(),
            reason: "expected non-empty BulletList with non-empty items".to_owned(),
        }),
        None => Err(TemplateError::MissingRequiredSlot {
            template: req.template.slug().to_owned(),
            slot: slot.to_owned(),
        }),
    }
}

pub(crate) fn require_https_url(
    req: &TemplateCompileRequest,
    slot: &str,
) -> TemplateResult<String> {
    match req.slots.get(slot) {
        Some(TemplateSlotValue::HttpsUrl(url))
            if url.starts_with("https://")
                && url.len() > 10
                && !url.contains(char::is_whitespace) =>
        {
            Ok(url.clone())
        }
        Some(_) => Err(TemplateError::InvalidSlotValue {
            slot: slot.to_owned(),
            reason: "expected a valid https:// URL without whitespace".to_owned(),
        }),
        None => Err(TemplateError::MissingRequiredSlot {
            template: req.template.slug().to_owned(),
            slot: slot.to_owned(),
        }),
    }
}

pub(crate) fn optional_color_hex(
    req: &TemplateCompileRequest,
    slot: &str,
    default: &str,
) -> TemplateResult<String> {
    match req.slots.get(slot) {
        None => Ok(default.to_owned()),
        Some(TemplateSlotValue::ColorHex(hex))
            if hex.len() == 7
                && hex.starts_with('#')
                && hex[1..].bytes().all(|b| b.is_ascii_hexdigit()) =>
        {
            Ok(hex.to_uppercase())
        }
        Some(_) => Err(TemplateError::InvalidSlotValue {
            slot: slot.to_owned(),
            reason: "expected #RRGGBB hex color".to_owned(),
        }),
    }
}
