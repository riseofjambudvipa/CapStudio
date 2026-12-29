<p align="center">
  <img src="apps/capstudio_app/assets/logo/capstudio_logo.png" alt="CapStudio Logo" width="140" />
</p>

<h1 align="center">CapStudio</h1>

<p align="center">
  <strong>Local-First, Zero-GPL, 6-Platform Pro Video, Audio & AI Creator Studio</strong><br/>
  Built with a 34-crate Rust engine + Flutter 3.50.3 UI — 1:1 GPU Preview = Export, 158 C-ABI FFI endpoints, 74 Creator Tools, 141 Caption Styles, and zero silent telemetry.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/version-0.1.0-blue" alt="Version 0.1.0" />
  <img src="https://img.shields.io/badge/license-Apache--2.0-green" alt="License Apache-2.0" />
  <img src="https://img.shields.io/badge/Zero--GPL-cargo--deny%20enforced-brightgreen" alt="Zero-GPL" />
  <img src="https://img.shields.io/badge/Rust-34%20crates%20%7C%20158%20C--ABI-orange" alt="Rust Engine" />
  <img src="https://img.shields.io/badge/Flutter-3.50.3%20%7C%206%20Platforms-02569B" alt="Flutter 6 Platforms" />
</p>

---

## Why CapStudio?

CapStudio is engineered from the ground up as a **commercial-safe, Apache-2.0, Zero-GPL** creative studio where every frame, waveform, caption, and AI workflow runs locally first across desktop, mobile, and web—without subscriptions, cloud lock-in, or background telemetry.

- **Pro NLE & 1:1 GPU Rendering**: Exact `RationalTime` timeline math (zero NTSC drift), `wgpu` + `naga`-validated WGSL compute shaders, tetrahedral 3D `.cube`/`.clf` LUTs, ACES 2.0 / HDR BT.2446-1 tone mapping, temporal denoise, optical-flow retiming, rolling-shutter rectification, and blender-free 3D/VFX compositing.
- **Broadcast Audio & Captions**: Pure-Rust `symphonia` + `ebur128` 2-pass mastering, Dugan gain-sharing automixer, spectral de-reverb/de-esser, ADM EAR `7.1.4 -> 2.0` downmix QC, **141 kinetic caption presets**, 12 UI locales (including Arabic RTL), and **153-language offline CLDR emoji search**.
- **Offline-First AI & Autonomous Creator Tools**: **74 Creator Tools**, Whisper STT + DTW alignment + neural VAD + cosine AHC diarization, retention-curve pacing repair, podcast multi-cam auto-director, lip-sync visemes, and BYOK OpenRouter / loopback-only local LLM support with mandatory `SecretRedactor` scrubbing.
- **Pro Interchange & Provenance**: Bidirectional OpenTimelineIO (`.otio`), FCPXML 1.11, CMX3600 EDL, ALE, IMF, BWF/iXML, ADM/AXML, Loro `1.0` CRDT frame-accurate review sync, and **C2PA 2.5** Ed25519 Content Credentials.
- **Sandboxed Extensibility & Agentic MCP**: Zero-JIT `wasmi` WASM `.vskill` plugin sandbox (fuel + 64 MiB memory + SHA-256 + Ed25519 verified) and hardened loopback `127.0.0.1` MCP (`2026-07-28`) with RFC 6902 dry-run diff previews before any mutation.
- **Privacy & Security Hardened**: Strict zero-silent-telemetry (`ADR-004`), SSRF/IPv6/CGNAT/userinfo blocking, Zip-Slip protection, zero ignored `cargo-deny` advisories, and `dhat` zero-leak heap CI gates.

---

## Architecture Overview

```mermaid
flowchart TB
    subgraph L5["Layer 5 — Cross-Platform UI & CLI"]
        UI["Flutter 3.50.3 App (Android · iOS · macOS · Windows · Linux · Web/Wasm)"]
        CLI["capstudio-cli (Headless Render · QA · Bench · C2PA · Interchange)"]
    end

    subgraph L4["Layer 4 — Bridge, AI, Plugins & Automation"]
        FFI["capstudio-bridge (158 Panic-Safe C-ABI Symbols / Conditional Web Fallback)"]
        AI["capstudio-ai-offline · capstudio-ai-provider · capstudio-autopilot"]
        EXT["capstudio-mcp (Loopback) · capstudio-plugin-wasm (wasmi) · capstudio-qa"]
    end

    subgraph L3["Layer 3 — GPU Rendering, Shaders, VFX & Typography"]
        REN["capstudio-render · capstudio-shaders (naga WGSL) · capstudio-vfx · capstudio-render-3d"]
        TXT["capstudio-text (fontique + 153 CLDR) · capstudio-templates · capstudio-code2video"]
    end

    subgraph L2["Layer 2 — Deterministic Timeline, Media, Audio & Storage"]
        TL["capstudio-timeline · capstudio-collab (Loro CRDT) · capstudio-graph (petgraph + rhai)"]
        IO["capstudio-container (MP4/HW) · capstudio-audio (DSP) · capstudio-interchange · capstudio-storage (SQLite WAL)"]
    end

    subgraph L1["Layer 1 — Pure Contracts"]
        API["capstudio-api (RationalTime · TimelineCommand · CommandBus · LlmProvider · SecretRedactor)"]
    end

    UI --> FFI
    CLI --> AI & EXT & REN & IO
    FFI --> AI & EXT & REN & TL & IO
    AI & EXT --> REN & TL
    REN & TXT --> TL & IO
    TL & IO --> API
```

---

## 6-Platform Support Matrix

| Platform | Target Architecture | Native Bridge / Runtime | Release Artifact |
|---|---|---|---|
| **Android** | `arm64-v8a` / `armeabi-v7a` (16 KB page aligned, API 36) | `libcapstudio_bridge.so` (`dart:ffi`) | Release APK & AAB |
| **iOS** | `arm64` (iOS 15+) | Static `libcapstudio_bridge.a` (`DynamicLibrary.process()`) | `Runner.app` / IPA |
| **macOS** | `arm64` & `x86_64` | `libcapstudio_bridge.dylib` (`dart:ffi`) | `CapStudio.app` |
| **Windows** | `x86_64` (plus ARM64 core check) | `capstudio_bridge.dll` (`dart:ffi`) | Windows Release Bundle |
| **Linux** | `x86_64` (GTK3) | `libcapstudio_bridge.so` (`dart:ffi`) | Linux GTK Bundle |
| **Web** | JS + Wasm-ready (`COOP`/`COEP` OPFS) | Pure-Dart conditional Web runtime (`dart.library.js_interop`) | Static Web Release Bundle |

---

## Quickstart & Local Verification

### Prerequisites
- **Rust** stable toolchain (`cargo`, `clippy`, `rustfmt`)
- **Flutter `3.50.3`** (Dart `3.14.3`)
- **Python 3.10+** (for architecture & security gate scripts)

### Build, Test & Verify

```bash
# 1. Build & test the 34-crate Rust workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings

# 2. Verify Zero-GPL license & vulnerability firewall
cargo deny check

# 3. Verify Flutter 3.50.3 analysis, tests, and Web release build
cd apps/capstudio_app
flutter pub get
dart analyze --fatal-infos --fatal-warnings .
flutter test
flutter build web --release

# 4. Run repository governance & security scanners
cd ../..
python3 tools/capstudio-arch-guard.py
python3 tools/capstudio-security-bug-hunter.py
```

---

## Documentation Hub

| Document | Purpose |
|---|---|
| [docs/README.md](docs/README.md) | Master index of all architecture, ADR, research, and QA guides |
| [docs/architecture/README.md](docs/architecture/README.md) | 5-layer architecture, invariants, and subsystem boundaries |
| [docs/api/README.md](docs/api/README.md) | Core contracts and full `158/158` C-ABI FFI endpoint registry |
| [docs/modules/README.md](docs/modules/README.md) | Complete registry of all 34 Rust crates and Flutter modules |
| [apps/capstudio_app/README.md](apps/capstudio_app/README.md) | Flutter 3.50.3 cross-platform app guide |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Development workflow, coding invariants, and PR gates |
| [SECURITY.md](SECURITY.md) | Security architecture, threat model, and vulnerability disclosure |
| [PRIVACY_POLICY.md](PRIVACY_POLICY.md) | Local-first privacy guarantee and platform permissions matrix |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | Community standards (Contributor Covenant v2.1) |
| [CREDITS.md](CREDITS.md) | Zero-GPL third-party libraries and asset attributions |
| [CHANGELOG.md](CHANGELOG.md) | Milestone-by-milestone engineering changelog |

---

## License

CapStudio is licensed under the **Apache License 2.0** (`SPDX-License-Identifier: Apache-2.0`). See [LICENSE](LICENSE) for full terms.
