// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

//! Live localhost HTTP/1.1 JSON-RPC 2.0 MCP server (`127.0.0.1`-only, zero extra dependencies).

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use subtle::ConstantTimeEq;

use crate::error::{McpError, McpResult};
use crate::security::{
    MCP_PROTOCOL_VERSION, McpHttpRequestMeta, McpSecurityPolicy, validate_localhost_request,
};

mod rpc_dispatch;

use self::rpc_dispatch::dispatch_json_rpc;

/// Maximum HTTP request body size accepted by the localhost MCP server (1 MiB).
pub const MAX_MCP_HTTP_BODY_BYTES: usize = 1024 * 1024;

const MAX_HEADER_COUNT: usize = 64;
const MAX_HEADER_BYTES: usize = 16 * 1024;
const INTERNAL_GUARD_BEARER: &str = "capstudio_internal_loopback_guard_token_0000";

/// Descriptor for a single CapStudio tool exposed via MCP `tools/list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpToolDescriptor {
    /// Dot-namespaced CapStudio tool identifier (e.g. `"timeline.add_track"`).
    pub name: String,
    /// Human-readable summary of what the tool does.
    pub description: String,
    /// JSON Schema describing the tool's expected `arguments` object.
    #[serde(rename = "inputSchema")]
    pub input_schema: Value,
}

fn tool_desc(name: &str, description: &str, input_schema: Value) -> McpToolDescriptor {
    McpToolDescriptor {
        name: name.to_string(),
        description: description.to_string(),
        input_schema,
    }
}

/// Returns all 25 CapStudio MCP studio tools exposed by the localhost MCP server.
pub fn capstudio_mcp_tools() -> Vec<McpToolDescriptor> {
    let empty = || json!({"type": "object", "properties": {}});
    vec![
        tool_desc("timeline.add_track", "Append a video, audio, or caption track to the active timeline.", json!({"type": "object", "properties": {"name": {"type": "string"}, "kind": {"type": "string"}}})),
        tool_desc("timeline.add_clip", "Insert a media clip onto a target timeline track at a frame offset.", json!({"type": "object", "properties": {"track_id": {"type": "string"}, "asset_id": {"type": "string"}, "start_frame": {"type": "integer"}}})),
        tool_desc("timeline.split_clip", "Split an existing timeline clip non-destructively at the given frame.", json!({"type": "object", "properties": {"clip_id": {"type": "string"}, "split_frame": {"type": "integer"}}})),
        tool_desc("timeline.undo", "Undo the most recent timeline edit operation.", empty()),
        tool_desc("timeline.redo", "Redo the most recently undone timeline edit operation.", empty()),
        tool_desc("captions.generate", "Generate timed word-level captions from the primary dialogue track.", json!({"type": "object", "properties": {"language": {"type": "string"}}})),
        tool_desc("captions.style_apply", "Apply a kinetic caption preset style to the active caption track.", json!({"type": "object", "properties": {"preset": {"type": "string"}}})),
        tool_desc("audio.normalize_lufs", "Normalize master audio loudness to a target integrated LUFS level.", json!({"type": "object", "properties": {"target_lufs": {"type": "number"}}})),
        tool_desc("audio.remove_silence", "Detect and trim silent pauses below a decibel threshold.", json!({"type": "object", "properties": {"threshold_db": {"type": "number"}}})),
        tool_desc("video.auto_reframe", "Reframe video clips for a target aspect ratio (e.g. 9:16 or 16:9).", json!({"type": "object", "properties": {"aspect_ratio": {"type": "string"}}})),
        tool_desc("render.preview_frame", "Render a single preview frame at a specified timestamp.", json!({"type": "object", "properties": {"frame": {"type": "integer"}}})),
        tool_desc("export.mp4", "Export the active timeline to an H.264/AAC MP4 deliverable.", json!({"type": "object", "properties": {"output_path": {"type": "string"}, "preset": {"type": "string"}}})),
        tool_desc("project.save_bundle", "Save the current project state and manifest as a portable bundle.", json!({"type": "object", "properties": {"bundle_path": {"type": "string"}}})),
        tool_desc("ai.dry_run_patch", "Simulate an RFC 6902 JSON Patch against project state without mutating it.", json!({"type": "object", "properties": {"state": {"type": "object"}, "patch": {"type": "array"}}, "required": ["patch"]})),
        tool_desc("skills.list", "List verified Ed25519-signed .vskill automation bundles loaded in this session.", empty()),
        tool_desc("diagnostics.redacted_report", "Generate a secret-redacted diagnostic report for troubleshooting.", empty()),
        crate::semantic_search_tool::semantic_search_tool_descriptor(),
        crate::dubbing_lipsync_tool::dubbing_lipsync_tool_descriptor(),
        crate::neural_stem_tool::neural_stem_tool_descriptor(),
        crate::gaussian_splat_tool::gaussian_splat_tool_descriptor(),
        crate::realtime_speech_tool::realtime_speech_tool_descriptor(),
        crate::cine_focus_tool::cine_focus_tool_descriptor(),
        crate::prompt_mask_tool::prompt_mask_tool_descriptor(),
        crate::neural_stem_six_tool::neural_stem_six_tool_descriptor(),
        crate::semantic_broll_tool::semantic_broll_tool_descriptor(),
        crate::nextgen_onnx_tool::nextgen_onnx_tool_descriptor(),
        crate::mask_composite_tool::mask_composite_tool_descriptor(),
        crate::render_3d_relight_tool::render_3d_relight_tool_descriptor(),
        crate::realtime_diarized_tool::realtime_diarized_tool_descriptor(),
        crate::dubbing_timeline_tool::dubbing_timeline_tool_descriptor(),
    ]
}

/// Security guard enforcing loopback `Host`/`Origin` DNS-rebinding checks, `POST`-only,
/// `Mcp-Session-Id` constant-time validation, and bounded JSON payloads.
#[derive(Debug, Clone)]
pub struct LocalhostMcpGuard {
    policy: McpSecurityPolicy,
    session_id: String,
}

impl LocalhostMcpGuard {
    /// Creates a new guard pinned to `bound_port` and `session_id`.
    pub fn new(bound_port: u16, session_id: String, max_body_bytes: usize) -> McpResult<Self> {
        if session_id.trim().is_empty()
            || session_id.bytes().any(|b| b.is_ascii_control())
        {
            return Err(McpError::InvalidArgument(
                "session_id must be non-empty without control characters".to_string(),
            ));
        }
        let policy = McpSecurityPolicy {
            bearer_token: INTERNAL_GUARD_BEARER.to_string(),
            allowed_ports: vec![bound_port],
            max_body_bytes,
        };
        policy.validate()?;
        Ok(Self { policy, session_id })
    }

    /// Returns the expected `Mcp-Session-Id` value.
    pub fn session_id(&self) -> &str {
        &self.session_id
    }

    /// Validates an incoming HTTP request against DNS-rebinding, origin, method, and session rules.
    pub fn validate(&self, req: &ParsedHttpRequest) -> McpResult<()> {
        let internal_auth = format!("Bearer {}", self.policy.bearer_token);
        let protocol = req.header("mcp-protocol-version").unwrap_or(MCP_PROTOCOL_VERSION);
        let meta = McpHttpRequestMeta {
            method: &req.method,
            host: req.header("host"),
            origin: req.header("origin"),
            authorization: Some(&internal_auth),
            protocol_version: Some(protocol),
            content_type: req.header("content-type"),
            body_bytes: req.body.len(),
        };
        validate_localhost_request(&self.policy, &meta)?;

        let provided = req.header("mcp-session-id").unwrap_or_default().trim().as_bytes();
        let expected = self.session_id.as_bytes();
        if provided.len() != expected.len() || !bool::from(provided.ct_eq(expected)) {
            return Err(McpError::Unauthorized("missing or invalid Mcp-Session-Id header".to_string()));
        }
        Ok(())
    }
}

/// Parsed HTTP/1.1 request received on the localhost TCP socket.
#[derive(Debug, Clone)]
pub struct ParsedHttpRequest {
    /// HTTP method (e.g. `"POST"`).
    pub method: String,
    /// Request target path (e.g. `"/mcp"`).
    pub path: String,
    /// Lowercased HTTP header map.
    pub headers: HashMap<String, String>,
    /// Raw request body bytes.
    pub body: Vec<u8>,
}

impl ParsedHttpRequest {
    /// Looks up a header value case-insensitively.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(&name.to_ascii_lowercase()).map(String::as_str)
    }
}

/// Live localhost HTTP/1.1 JSON-RPC 2.0 MCP server bound strictly to `127.0.0.1`.
pub struct LocalMcpHttpServer {
    listener: TcpListener,
    local_addr: SocketAddr,
    guard: Arc<LocalhostMcpGuard>,
    studio_state: Arc<Mutex<Value>>,
}

/// Stoppable handle returned by [`LocalMcpHttpServer::spawn`].
pub struct LocalMcpServerHandle {
    local_addr: SocketAddr,
    stop: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
}

impl LocalMcpServerHandle {
    /// Returns the bound `127.0.0.1:<port>` socket address.
    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }

    /// Signals graceful shutdown and waits for the server thread to exit.
    pub fn stop(mut self) {
        self.stop_inner();
    }

    fn stop_inner(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(handle) = self.join.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for LocalMcpServerHandle {
    fn drop(&mut self) {
        self.stop_inner();
    }
}

impl LocalMcpHttpServer {
    /// Binds a new localhost-only TCP listener strictly on `127.0.0.1:<port>`.
    pub fn bind_loopback(port: u16, session_id: String) -> McpResult<Self> {
        let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
        let listener = TcpListener::bind(addr)
            .map_err(|err| McpError::InvalidArgument(format!("failed to bind {addr}: {err}")))?;
        let local_addr = listener
            .local_addr()
            .map_err(|err| McpError::InvalidArgument(format!("failed to read local_addr: {err}")))?;
        if !local_addr.ip().is_loopback() {
            return Err(McpError::ForbiddenHost(local_addr.to_string()));
        }
        let guard = Arc::new(LocalhostMcpGuard::new(
            local_addr.port(),
            session_id,
            MAX_MCP_HTTP_BODY_BYTES,
        )?);
        let studio_state = Arc::new(Mutex::new(json!({
            "project": "capstudio_session",
            "fps": 30,
            "tracks": [],
            "clips": []
        })));
        Ok(Self { listener, local_addr, guard, studio_state })
    }

    /// Returns the bound loopback socket address (`127.0.0.1:<port>`).
    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }

    /// Returns the active session ID enforced via `Mcp-Session-Id`.
    pub fn session_id(&self) -> &str {
        self.guard.session_id()
    }

    /// Accepts and handles exactly one HTTP/1.1 connection synchronously (for deterministic tests).
    pub fn serve_one(&self) -> McpResult<()> {
        let (stream, _) = self
            .listener
            .accept()
            .map_err(|err| McpError::InvalidPayload(format!("accept failed: {err}")))?;
        handle_connection(stream, &self.guard, &self.studio_state);
        Ok(())
    }

    /// Spawns a background accept loop and returns a stoppable handle with graceful shutdown.
    pub fn spawn(self) -> McpResult<LocalMcpServerHandle> {
        self.listener
            .set_nonblocking(true)
            .map_err(|err| McpError::InvalidArgument(format!("set_nonblocking failed: {err}")))?;
        let local_addr = self.local_addr;
        let stop = Arc::new(AtomicBool::new(false));
        let stop_bg = Arc::clone(&stop);
        let (listener, guard, state) = (self.listener, self.guard, self.studio_state);

        let join = thread::spawn(move || {
            while !stop_bg.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let _ = stream.set_nonblocking(false);
                        handle_connection(stream, &guard, &state);
                    }
                    Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });
        Ok(LocalMcpServerHandle { local_addr, stop, join: Some(join) })
    }
}

enum ParseOutcome {
    Ok(ParsedHttpRequest),
    Error(u16, &'static str, String),
}

fn handle_connection(mut stream: TcpStream, guard: &LocalhostMcpGuard, state: &Mutex<Value>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));

    let req = match read_http_request(&mut stream) {
        ParseOutcome::Ok(req) => req,
        ParseOutcome::Error(code, reason, msg) => {
            let _ = write_http_response(&mut stream, code, reason, &json!({"error": msg}).to_string(), None);
            return;
        }
    };

    if let Err(err) = guard.validate(&req) {
        let (code, reason) = map_guard_error(&err);
        let _ = write_http_response(&mut stream, code, reason, &json!({"error": err.to_string()}).to_string(), None);
        return;
    }

    let body = dispatch_json_rpc(&req.body, state).to_string();
    let _ = write_http_response(&mut stream, 200, "OK", &body, Some(guard.session_id()));
}

fn map_guard_error(err: &McpError) -> (u16, &'static str) {
    match err {
        McpError::MethodNotAllowed(_) => (405, "Method Not Allowed"),
        McpError::ForbiddenHost(_) | McpError::ForbiddenOrigin(_) | McpError::Unauthorized(_) => {
            (403, "Forbidden")
        }
        _ => (400, "Bad Request"),
    }
}

fn read_bounded_line(reader: &mut BufReader<&mut TcpStream>, remaining: usize) -> std::io::Result<Option<String>> {
    let mut line = String::new();
    let cap = (remaining + 1) as u64;
    let n = reader.by_ref().take(cap).read_line(&mut line)?;
    if n == 0 {
        return Ok(None);
    }
    if n > remaining {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "header line exceeds limit"));
    }
    Ok(Some(line))
}

fn refresh_deadline(stream: &TcpStream, deadline: Instant) -> Result<(), ParseOutcome> {
    let rem = deadline.checked_duration_since(Instant::now()).filter(|d| !d.is_zero())
        .ok_or_else(|| ParseOutcome::Error(408, "Request Timeout", "HTTP request exceeded deadline".to_string()))?;
    let _ = stream.set_read_timeout(Some(rem));
    Ok(())
}

fn read_http_request(stream: &mut TcpStream) -> ParseOutcome {
    let deadline = Instant::now() + Duration::from_secs(5);
    if let Err(err) = refresh_deadline(stream, deadline) { return err; }
    let mut reader = BufReader::new(stream);
    let req_line = match read_bounded_line(&mut reader, MAX_HEADER_BYTES) {
        Ok(None) => return ParseOutcome::Error(400, "Bad Request", "empty HTTP request".to_string()),
        Ok(Some(line)) => line,
        Err(err) => return ParseOutcome::Error(400, "Bad Request", format!("read failed: {err}")),
    };

    let clean_req_line = req_line.trim_end_matches(['\r', '\n']);
    if clean_req_line.bytes().any(|b| b.is_ascii_control()) {
        return ParseOutcome::Error(400, "Bad Request", "control character in HTTP request line".to_string());
    }
    let mut parts = clean_req_line.split_whitespace();
    let (Some(method), Some(path), Some(version), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return ParseOutcome::Error(400, "Bad Request", "malformed HTTP request line".to_string());
    };
    if !version.starts_with("HTTP/1.") {
        return ParseOutcome::Error(400, "Bad Request", "unsupported HTTP version".to_string());
    }

    let mut headers = HashMap::new();
    let mut header_bytes = req_line.len();
    loop {
        if let Err(err) = refresh_deadline(reader.get_ref(), deadline) { return err; }
        let remaining = MAX_HEADER_BYTES.saturating_sub(header_bytes);
        let line = match read_bounded_line(&mut reader, remaining) {
            Ok(None) => break,
            Ok(Some(l)) => {
                header_bytes += l.len();
                if header_bytes > MAX_HEADER_BYTES || headers.len() >= MAX_HEADER_COUNT {
                    return ParseOutcome::Error(400, "Bad Request", "HTTP headers too large".to_string());
                }
                l
            }
            Err(_) => return ParseOutcome::Error(400, "Bad Request", "HTTP headers too large".to_string()),
        };
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            break;
        }
        if trimmed.bytes().any(|b| b.is_ascii_control() && b != b'\t') {
            return ParseOutcome::Error(400, "Bad Request", "control character in HTTP header".to_string());
        }
        let Some((k, v)) = trimmed.split_once(':') else {
            return ParseOutcome::Error(400, "Bad Request", "malformed HTTP header".to_string());
        };
        let key = k.trim().to_ascii_lowercase();
        if key == "transfer-encoding" {
            return ParseOutcome::Error(400, "Bad Request", "Transfer-Encoding is not supported".to_string());
        }
        if headers.contains_key(&key) {
            return ParseOutcome::Error(400, "Bad Request", format!("duplicate HTTP header `{key}`"));
        }
        headers.insert(key, v.trim().to_string());
    }

    let content_length = match headers.get("content-length") {
        Some(raw) if raw.is_empty() || !raw.bytes().all(|b| b.is_ascii_digit()) => {
            return ParseOutcome::Error(400, "Bad Request", "invalid Content-Length".to_string());
        }
        Some(raw) => match raw.parse::<usize>() {
            Ok(len) if len > MAX_MCP_HTTP_BODY_BYTES => {
                return ParseOutcome::Error(
                    413,
                    "Payload Too Large",
                    format!("Content-Length {len} exceeds {MAX_MCP_HTTP_BODY_BYTES} byte limit"),
                );
            }
            Ok(len) => len,
            Err(_) => return ParseOutcome::Error(400, "Bad Request", "invalid Content-Length".to_string()),
        },
        None => 0,
    };

    let mut body = vec![0_u8; content_length];
    if content_length > 0 {
        if let Err(err) = refresh_deadline(reader.get_ref(), deadline) { return err; }
        if let Err(err) = reader.read_exact(&mut body) {
            return ParseOutcome::Error(400, "Bad Request", format!("incomplete body: {err}"));
        }
    }

    ParseOutcome::Ok(ParsedHttpRequest {
        method: method.to_string(),
        path: path.to_string(),
        headers,
        body,
    })
}

fn write_http_response(
    stream: &mut TcpStream,
    status_code: u16,
    reason: &str,
    body: &str,
    session_id: Option<&str>,
) -> std::io::Result<()> {
    let mut resp = format!(
        "HTTP/1.1 {status_code} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n",
        body.len()
    );
    if let Some(sid) = session_id {
        resp.push_str(&format!("Mcp-Session-Id: {sid}\r\n"));
    }
    resp.push_str("\r\n");
    resp.push_str(body);
    stream.write_all(resp.as_bytes())?;
    stream.flush()
}
