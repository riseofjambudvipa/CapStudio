// SPDX-License-Identifier: Apache-2.0

//! Hardened MCP `2026-07-28` localhost security middleware (`POST`-only, `Host`, `Origin`, Bearer).

use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;

use crate::error::{McpError, McpResult};

/// Required MCP protocol revision enforced on localhost JSON-RPC endpoints.
pub const MCP_PROTOCOL_VERSION: &str = "2026-07-28";

/// Minimum cryptographic length (in UTF-8 bytes) for localhost Bearer tokens.
pub const MIN_BEARER_TOKEN_BYTES: usize = 32;

/// Security policy governing the CapStudio localhost MCP bridge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpSecurityPolicy {
    /// High-entropy session bearer token (`>= 32` bytes).
    pub bearer_token: String,
    /// Explicitly bound loopback TCP ports permitted in `Host` / `Origin` headers.
    pub allowed_ports: Vec<u16>,
    /// Maximum accepted HTTP request body size in bytes.
    pub max_body_bytes: usize,
}

impl McpSecurityPolicy {
    /// Validates policy invariants before accepting any localhost traffic.
    pub fn validate(&self) -> McpResult<()> {
        if self.bearer_token.len() < MIN_BEARER_TOKEN_BYTES {
            return Err(McpError::InvalidArgument(format!(
                "bearer_token must be at least {MIN_BEARER_TOKEN_BYTES} bytes"
            )));
        }
        if self.allowed_ports.is_empty() || self.allowed_ports.contains(&0) {
            return Err(McpError::InvalidArgument(
                "allowed_ports must contain at least one non-zero port".to_string(),
            ));
        }
        if self.max_body_bytes == 0 {
            return Err(McpError::InvalidArgument(
                "max_body_bytes must be greater than zero".to_string(),
            ));
        }
        Ok(())
    }
}

/// Extracted HTTP request metadata evaluated by [`validate_localhost_request`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpHttpRequestMeta<'a> {
    /// HTTP verb (must be `"POST"`).
    pub method: &'a str,
    /// `Host` header value (e.g. `"127.0.0.1:43120"`).
    pub host: Option<&'a str>,
    /// Optional browser `Origin` header value.
    pub origin: Option<&'a str>,
    /// `Authorization` header value (`"Bearer <token>"`).
    pub authorization: Option<&'a str>,
    /// `MCP-Protocol-Version` header value (must equal [`MCP_PROTOCOL_VERSION`]).
    pub protocol_version: Option<&'a str>,
    /// `Content-Type` header value (must start with `"application/json"`).
    pub content_type: Option<&'a str>,
    /// Exact payload size in bytes.
    pub body_bytes: usize,
}

/// Validates an incoming localhost MCP HTTP request against MCP `2026-07-28` hardening rules.
///
/// Enforces:
/// 1. Strictly `POST`-only method.
/// 2. Exact `MCP-Protocol-Version: 2026-07-28`.
/// 3. Strict loopback `Host` header (`127.0.0.1`, `[::1]`, or `localhost`) on an allowed port.
/// 4. Strict loopback `Origin` check whenever `Origin` is present (blocks browser CSRF/DNS-rebinding).
/// 5. Constant-time Bearer token comparison via `subtle::ConstantTimeEq`.
/// 6. `application/json` content type and bounded payload size.
pub fn validate_localhost_request(
    policy: &McpSecurityPolicy,
    req: &McpHttpRequestMeta<'_>,
) -> McpResult<()> {
    policy.validate()?;

    if !req.method.eq_ignore_ascii_case("POST") {
        return Err(McpError::MethodNotAllowed(req.method.to_string()));
    }

    let proto = req.protocol_version.unwrap_or_default().trim();
    if proto != MCP_PROTOCOL_VERSION {
        return Err(McpError::InvalidProtocolVersion(proto.to_string()));
    }

    let host = req.host.unwrap_or_default().trim();
    if !is_allowed_loopback_host(host, &policy.allowed_ports) {
        return Err(McpError::ForbiddenHost(host.to_string()));
    }

    if let Some(origin) = req.origin {
        let trimmed_origin = origin.trim();
        if !is_allowed_loopback_origin(trimmed_origin, &policy.allowed_ports) {
            return Err(McpError::ForbiddenOrigin(trimmed_origin.to_string()));
        }
    }

    verify_bearer_header(req.authorization, &policy.bearer_token)?;

    let content_type = req.content_type.unwrap_or_default().trim().to_ascii_lowercase();
    if content_type != "application/json" && !content_type.starts_with("application/json;") {
        return Err(McpError::InvalidPayload(format!(
            "unsupported Content-Type `{content_type}` (expected application/json)"
        )));
    }

    if req.body_bytes == 0 || req.body_bytes > policy.max_body_bytes {
        return Err(McpError::InvalidPayload(format!(
            "body size {} bytes outside allowed range 1..={}",
            req.body_bytes, policy.max_body_bytes
        )));
    }

    Ok(())
}

fn verify_bearer_header(auth_header: Option<&str>, expected_token: &str) -> McpResult<()> {
    let header = auth_header
        .ok_or_else(|| McpError::Unauthorized("missing Authorization header".to_string()))?
        .trim();

    let Some(token) = header.strip_prefix("Bearer ") else {
        return Err(McpError::Unauthorized(
            "Authorization header must use Bearer scheme".to_string(),
        ));
    };

    let provided = token.as_bytes();
    let expected = expected_token.as_bytes();
    let is_match = provided.len() == expected.len() && bool::from(provided.ct_eq(expected));
    if !is_match {
        return Err(McpError::Unauthorized("bearer token mismatch".to_string()));
    }
    Ok(())
}

fn is_allowed_loopback_host(host_header: &str, allowed_ports: &[u16]) -> bool {
    let Some((host, port_str)) = split_host_port(host_header) else {
        return false;
    };
    let Ok(port) = port_str.parse::<u16>() else {
        return false;
    };
    allowed_ports.contains(&port) && is_loopback_hostname(host)
}

fn is_allowed_loopback_origin(origin: &str, allowed_ports: &[u16]) -> bool {
    let stripped = origin
        .strip_prefix("http://")
        .or_else(|| origin.strip_prefix("https://"));
    let Some(authority) = stripped else {
        return false;
    };
    if authority.contains('/') || authority.contains('@') || authority.contains('?') {
        return false;
    }
    is_allowed_loopback_host(authority, allowed_ports)
}

fn split_host_port(authority: &str) -> Option<(&str, &str)> {
    if let Some(rest) = authority.strip_prefix('[') {
        let (ipv6, port_part) = rest.split_once("]:")?;
        return Some((ipv6, port_part));
    }
    let (host, port) = authority.rsplit_once(':')?;
    if host.contains(':') {
        return None;
    }
    Some((host, port))
}

fn is_loopback_hostname(host: &str) -> bool {
    host.eq_ignore_ascii_case("localhost") || host == "127.0.0.1" || host == "::1"
}
