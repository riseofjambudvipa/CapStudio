# Security Policy

## Supported Versions

We release patches and security fixes for the active major release versions of CapStudio:

| Version | Supported          |
| ------- | ------------------ |
| 1.3.x   | :white_check_mark: |
| 1.2.x   | :white_check_mark: |
| 1.1.x   | :white_check_mark: |
| 1.0.x   | :white_check_mark: |
| < 1.0   | :x:                |

---

## Built-In Security Architecture (`v1.3.1`)

CapStudio is engineered as a **100% offline-first, privacy-preserving desktop, mobile, and web application**:
- **Zero Telemetry**: No analytics, tracking beacons, or user media uploads exist in the codebase.
- **Authenticated Local MCP Server (`127.0.0.1:56214`)**: Binds strictly to loopback `127.0.0.1`, restricts CORS to localhost origins (`http://127.0.0.1` / `http://localhost`), enforces `Authorization: Bearer <mcpApiKey>` / `X-MCP-API-Key` when configured, caps request bodies at `2 MB`, and blocks `..` path traversal.
- **Archive & Bundle Safety**: All ZIP/TAR extractors (`ArchiveExtractor`, `PackDownloadService`) enforce canonical `p.isWithin` Zip Slip prevention, null-byte rejection, and decompression bomb ceilings (`2 GB` / `50 MB` for `.capstudio` bundles).
- **Fail-Closed Binary Verification**: Downloaded Whisper and FFmpeg binaries require verified SHA-256 checksums before execution.
- **PII Log Scrubbing**: `LoggerService` automatically redacts OS home directory usernames from local log files.

See [`docs/SECURITY_AND_PRIVACY/SECURITY_ARCHITECTURE.md`](docs/SECURITY_AND_PRIVACY/SECURITY_ARCHITECTURE.md) for full technical details.

---

## Reporting a Vulnerability

1. **Do NOT open a public GitHub issue.**
2. Send an email report to `riseofjambudvipa@gmail.com` or submit a private security advisory through the **Security** tab of the [CapStudio repository](https://github.com/riseofjambudvipa/CapStudio).
3. Include reproduction steps and the affected platform (`Windows`, `macOS`, `Linux`, `Android`, `iOS`, `Web`).
