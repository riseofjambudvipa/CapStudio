// SPDX-License-Identifier: Apache-2.0

//! Typed error definitions for Telegram, Discord, Webhook, and local notification delivery.

use thiserror::Error;

/// Result alias for all `capstudio-notify` operations.
pub type NotifyResult<T> = Result<T, NotifyError>;

/// Errors returned while validating delivery configs, redacting secrets, or sending webhooks.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum NotifyError {
    /// Telegram bot token failed structural validation (token value is never echoed in errors).
    #[error("invalid Telegram bot token format")]
    InvalidBotToken,

    /// Target chat ID is zero or empty.
    #[error("invalid Telegram chat id")]
    InvalidChatId,

    /// Job identifier is empty, unsafe, or exceeds Telegram's 64-byte `callback_data` budget.
    #[error("invalid approval job id: {reason}")]
    InvalidJobId {
        /// Reason job ID failed validation.
        reason: &'static str,
    },

    /// Webhook URL is not HTTPS, uses a disallowed host, or targets a private/loopback address.
    #[error("unsafe or invalid webhook URL blocked")]
    UnsafeWebhookUrl,

    /// Approval callback originated from a chat ID not matching the authorized owner.
    #[error("unauthorized approver chat id")]
    UnauthorizedApprover,

    /// Callback data payload is malformed or unrecognized.
    #[error("invalid approval callback payload")]
    InvalidCallbackPayload,

    /// Notification title or body is empty.
    #[error("notification title and summary must not be empty")]
    EmptyNotificationContent,

    /// Live HTTP/HTTPS (`rustls`) delivery failed (bot tokens and webhook secrets are always scrubbed).
    #[error("notification HTTP transport error: {detail}")]
    HttpTransport {
        /// Redacted transport failure detail.
        detail: String,
    },
}
