# Security & Privacy Architecture

## 1. Defense-in-Depth Controls

| Layer | Security Control | Implementation File |
| :--- | :--- | :--- |
| **Network & Telemetry** | Zero analytics, zero tracking SDKs, 100% offline core operation | `lib/main.dart`, `PRIVACY_POLICY.md` |
| **Local MCP Server** | Loopback-only (`127.0.0.1`), localhost-restricted CORS, Bearer/`X-MCP-API-Key` auth, 2 MB body cap, `_isSafeLocalPath` path-traversal block | `lib/features/integrations/data/local_mcp_server_service.dart` |
| **Archive Extraction** | Canonical path validation (`p.isWithin`) blocking Zip Slip (`..`) and null bytes (`\x00`), plus 2 GB / 10x decompression bomb limits | `lib/core/downloader/archive_extractor.dart`, `lib/core/assets/pack_download_service.dart` |
| **Binary Supply Chain** | Fail-closed SHA-256 verification against `SHA256SUMS.txt` / `.sha256` companion hashes | `lib/core/downloader/binary_verifier.dart`, `lib/core/assets/pack_download_service.dart` |
| **Subprocess Isolation** | Argument-array `Process.run` / `Process.start` (no shell string interpolation) + `{}`/`\r`/`\n` stripping in ASS subtitle scripts | `lib/features/exporter/data/ffmpeg_execution.dart`, `ass_script_builder.dart` |
| **Log Privacy (PII)** | Automatic scrubbing of `USERPROFILE`, `/Users/<name>`, and `/home/<name>` before disk logging | `lib/core/logger/logger_service.dart` |
