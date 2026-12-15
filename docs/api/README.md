# CapStudio Software API Specification

Every subsystem in CapStudio communicates through typed, serializable contracts rooted in `capstudio-api`.

## Layer 1 — Core Contracts (`capstudio-api`)
- **`RationalTime`**: Canonical reduced rational (`num: i64, den: i64`, `den > 0`). Exact NTSC (`60000/1001`, `30000/1001`, `24000/1001`) and integer frame math with checked arithmetic round-trip invariants, zero floating-point drift across multi-hour timelines, and `< ±15 ms` A/V sync alignment (`44.1`/`48 kHz`).
- **`TimelineCommand`**: Serializable enum (`AddTrack`, `AddClip`, `MoveClip`, `TrimClip`, `SplitClip`, `RemoveClip`, `BeginGroup`, `CommitGroup`, `Undo`, `Redo`). Permits exact abutting clip adjacency while rejecting 1-tick overlaps on the same track, nested groups, and out-of-bounds splits; executing a new mutation after `Undo` invalidates the redo branch (`HistoryEmpty`).
- **`CommandBus` Trait**: Single entry point shared by Flutter UI, headless `capstudio-cli`, MCP server, and AI agents.
- **`LlmProvider` Trait**: Uniform chat/tool-calling contract implemented by `OpenRouterProvider` (`:free` + BYOK) and loopback-only `LocalOpenAiCompatibleProvider`.
- **`SecretRedactor` Trait**: Mandatory pre-flight scrubber stripping API keys, Bearer tokens, emails, and cross-platform home paths before any outbound cloud request.

## Boundary & Interop Contracts
- **Flutter↔Rust FFI (`capstudio-bridge`)**: Compiled `cdylib`/`staticlib` exporting panic-safe `capstudio_*` C-ABI symbols (timeline commands, MP4 export/probe, RGBA frame render, waveform peaks, async export jobs, Milestone 7 Pro NLE curves/LUTs/mastering/reframe), Android `SurfaceProducerRegistry` pause/resume generation guard, and 6-platform `OsPlatformAdapter` checks (Android 16 KB/API 36, Web OPFS COOP/COEP, `50 MiB` `ImageCache` ceiling).
- **Offline-First CRDT & Pro NLE Interchange (`capstudio-collab`, `capstudio-interchange`)**: `loro 1.21.1` `LoroTree` collaborative timeline sync (binary delta export/import, nested compound clips, 500-edit convergence) and pure-Rust SMPTE ST 12-1 Drop-Frame/NDF timecode + bidirectional OpenTimelineIO (`.otio`) & FCPXML 1.11 interchange.
- **Sandboxed WASM Plugins & `#![no_std]` SDK (`capstudio-plugin-wasm`, `capstudio-plugin-sdk`)**: Zero-JIT `wasmi 2.0.6` sandbox enforcing SHA-256 verification, deterministic fuel traps, 64 MiB `ResourceLimiter`, and deny-by-default zero-network/zero-FS host imports paired with the zero-dependency `#![no_std]` guest ABI (`VskillDescriptor`, `CapabilityFlag`, `PluginStatus`, `capstudio::log_metric`).
- **Automated Quality & Memory Gates (`capstudio-qa`)**: Perceptual visual regression (`ssimulacra2 0.5.1` + `image-compare 0.5.0` `rgba_hybrid_compare`), ITU-R BT.1359 5-pulse flash/beep A/V sync analyzer (`< 15.0 ms` skew, `<= ±2.0 ms` 10 s drift), and feature-gated `dhat 0.3.3` zero-leak heap gate (`curr_blocks == 0`).
- **Hardened Localhost MCP (`capstudio-mcp`)**: `2026-07-28` live loopback `127.0.0.1` `POST`-only JSON-RPC HTTP/1.1 server (16 studio tools), RFC 6902 `json-patch` dry-run diff preview (zero mutation until user approval), and Ed25519 `.vskill` signature verification.
- **Portable Packaging & Emoji Packs (`capstudio-packaging`)**: Bit-exact deterministic `.capstudio` archive manifests and `ADR-005` Ultra-HD Emoji Pack verifier (`pack.json`, SHA-256 integrity, `typed-path` cross-platform Zip-Slip protection).
- **Opt-In Anonymous Diagnostics (`capstudio-diagnostics`)**: `ADR-004` zero-silent-telemetry `BugReportBuilder` and `DiagnosticRedactor` requiring explicit user opt-in before generating a capped pre-filled GitHub Issue URL or local Markdown export.
- **Provenance & Publishing (`capstudio-c2pa`, `capstudio-upload-youtube`, `capstudio-upload-social`)**: C2PA 2.4/2.5 `c2pa.hash.bmff.v3` Ed25519 Content Credentials, YouTube Data API v3 resumable uploader (`containsSyntheticMedia`), and 5-platform social adapters enforcing mandatory human approval gates.
