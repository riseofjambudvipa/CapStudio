<!-- SPDX-License-Identifier: Apache-2.0 -->
# CapStudio — 2026 Milestone 12 Implementation Blueprint

> **Date:** 2026-12-16 | **Target Workspace:** `/home/spark/capstudio-monorepo` (`edition = "2024"`, MSRV bump `1.95` → `1.96+` for `parley`/`fontique 0.14.0`, active toolchain `rustc 1.100.1`)
> **License Firewall:** Strictly `Apache-2.0`, `MIT`, `BSD-2-Clause`, `BSD-3-Clause`, `BSD-3-Clause-Clear` + AOMedia Patent 1.0, `OFL-1.1`, `Unicode-3.0`, `CC0-1.0`. **Zero GPL / LGPL / AGPL / NC.**
> **Companion Docs:** `docs/RESEARCH_M12_NEXTGEN_VIDEO_AI.md` · `.github/workflows/release-6-platforms.yml` · `docs/MASTER_BUILD_PLAN.md`

## 1. Verified 2026 Crate & Dependency Matrix (Zero-GPL Audited)

| Work Item | Crate / Model | Verified Version | License | MSRV | Role & Critical Guardrail |
|---|---|---|---|---|---|
| **M12.1** | `vello_cpu` | `0.5.0` (Dec 2026) | `Apache-2.0 OR MIT` | `1.89` | CPU Sparse Strips (`u8_pipeline` speed / `f32_pipeline` golden tests); no complex filters or MT filters. |
| **M12.1** | `vello_gpu` | `0.5.0` (Dec 2026) | `Apache-2.0 OR MIT` | `1.89` | Formerly `vello_hybrid`; CPU strip prep + GPU draw (`wgpu` + `webgl` GLSL, **zero compute shaders**). |
| **M12.1** | `glifo` | `0.6.0` (Dec 2026) | `Apache-2.0 OR MIT` | `1.89` | Shared Sparse Strips glyph-run, atlas cache, COLRv0/v1 & `sbix` emoji, embolden, underline/strike. |
| **M12.1** | `parley` / `fontique` | `0.14.0` (Dec 2026) | `Apache-2.0 OR MIT` | `1.96` | HarfRust shaping, bidi, ICU4X line-break, mmap system font enumeration & emoji fallback. |
| **M12.2** | `shiguredo_mp4` | `2026.5.0` | `Apache-2.0` | — | `no_std` pure-Rust MP4/fMP4 muxer (`Fmp4SegmentMuxer`) for zero-copy streaming to OPFS. |
| **M12.2** | `web-sys` / `web-codecs` | `0.3.107` / `0.3.10` | `MIT OR Apache-2.0` | — | Browser `VideoEncoder`/`AudioEncoder`/`OffscreenCanvas`/`FileSystemSyncAccessHandle` bindings. |
| **M12.3** | `shiguredo_svt_av1` | `2026.2.0` (up. `4.1.0`) | `BSD-3-Clause-Clear` | — | Tier-2 desktop SW AV1 (AOMedia Patent 1.0); requires C/CMake (`shiguredo_cmake`) on desktop CI. |
| **M12.3** | `rav1e` | `0.8.1` | `BSD-2-Clause` | — | Tier-2 pure-Rust SW AV1 fallback (AOMedia Patent 1.0); deterministic CI & WASM-safe fallback. |
| **M12.3** | `openh264` | `0.9.10` (Nov 2026) | `BSD-2-Clause` | — | Tier-3 opt-in SW H.264 **ONLY** via `libloading` + Cisco prebuilt binary (**ban `source` feature**). |
| **M12.4** | `sayd-misaki-en` | `0.1.0` | `Apache-2.0` | — | Pure-Rust English G2P ported from Misaki (`1.5 MB`, zero `espeak-ng`); avoids `loqui` LGPL-3.0 risk. |
| **M12.4** | `ort` | `2.0.0-rc.15` | `Apache-2.0 OR MIT` | `1.92` | ONNX Runtime 1.31 (`load-dynamic`, single sequential session `<150 MiB` RAM cap). |
| **M12.4** | `rustfft` | `6.4.0` | `Apache-2.0 OR MIT` | `1.61` | Pure-Rust SIMD FFT (`avx`, `sse`, `neon`, `wasm_simd`) for `<1 MB` MFCC 60fps audio-to-viseme DSP. |

---

## 2. M12.1 — Sparse-Strip Caption & Emoji Vector Rasterization

**Target Crates:** `crates/capstudio-text`, `crates/capstudio-render`, `apps/capstudio_app/lib/features/studio/`

### Exact Cargo Feature Matrix
```toml
# Workspace root Cargo.toml: bump rust-version = "1.96"
parley = { version = "0.14.0", default-features = false, features = ["std", "system", "complex-scripts"] }
fontique = { version = "0.14.0", default-features = false, features = ["std", "system", "fontconfig-dlopen"] }
glifo = { version = "0.6.0" }
vello_cpu = { version = "0.5.0", default-features = false, features = ["std", "png", "text", "u8_pipeline"] }
# Dev/QA golden snapshots add "f32_pipeline"; Desktop/Mobile add "multithreading" (omit on non-COOP/COEP wasm32)
vello_gpu = { version = "0.5.0", default-features = false, features = ["wgpu"] } # wasm32 adds "webgl"
```
- **`fontconfig-dlopen`** prevents hard `libfontconfig.so` link failures on minimal Linux containers while preserving system font discovery.
- **`complex-scripts`** enables ICU4X dictionary line/word breaking for CJK, Thai, Khmer, Lao, and Myanmar captions (Devanagari/Latin handled natively via HarfRust).
- **`png`** on `vello_cpu` is required for `sbix`/CBDT embedded PNG color emoji glyphs alongside COLRv0/v1 vector emojis in `glifo 0.6.0`.

### WebGL2 & Zero-Compute Compatibility
- `vello_gpu 0.5.0` runs path flattening, tiling, and sparse-strip scheduling on the CPU (`vello_gpu::Scene`), uploading compact strip strips to `Renderer` (`wgpu`, **no compute shaders**) or `WebGlRenderer` (GLSL WebGL2, including `OffscreenCanvas` support added in `linebender/vello#2171`).
- **Dual-Backend 1:1 Parity:** Interactive 60fps preview renders into M10's `ExternalTextureTarget` via `vello_gpu`; headless CI, software-blacklisted GPUs, and deterministic golden-frame QA (`capstudio-qa`) render via `vello_cpu` (`u8_pipeline` runtime, `f32_pipeline` snapshots).
- **Flutter Thinning:** Cache `parley::Layout` + `FontContext`/`LayoutContext` per caption cue in `capstudio-text`; retire Dart `CustomPainter` stroke/pill drawing in `CaptionOverlay`, keeping Flutter strictly for gesture hit-testing, selection handles, and safe-zone overlays.

---

## 3. M12.2 — Pure-Rust `wasm32` WebGPU + WebCodecs + OPFS Export

**Target Crates:** `crates/capstudio-container`, `crates/capstudio-render`, `apps/capstudio_app/web/`

### Chunked Streaming Worker Architecture (Zero-RAM Bloat)
1. **Dedicated Web Worker:** Hosts `wasm32-unknown-unknown` compiled with `-C target-feature=+simd128` (no `FFmpeg.wasm`).
2. **GPU Composite:** `wgpu` (WebGPU) or `vello_gpu` (`webgl` feature) renders composited video + kinetic captions directly onto an `OffscreenCanvas`.
3. **Hardware Encode (`web-sys 0.3.107` / `web-codecs 0.3.10`, `--cfg=web_sys_unstable_apis`):**
   - Probe `VideoEncoder::is_config_supported()` before locking (`avc1.4d0034` H.264 Main L5.2 → `av01.0.08M.08` AV1 fallback) and `AudioEncoder::is_config_supported()` (`mp4a.40.2` AAC-LC → `opus`).
   - Wrap `OffscreenCanvas` in `VideoFrame`, encode with `keyFrame` interval `2s`, immediately call `frame.close()` to prevent GPU texture exhaustion.
4. **Pure-Rust Streaming Mux (`shiguredo_mp4 2026.5.0`):** Feed `EncodedVideoChunk` + `EncodedAudioChunk` into `Fmp4SegmentMuxer` (or chunked MP4 box writer), flushing `moof`+`mdat` segments every 1–2s.
5. **OPFS Disk Sink:** Open `FileSystemFileHandle::createSyncAccessHandle()` inside the Worker; call `handle.write(segment_bytes, { at: offset })` sequentially so 1–4 GB 4K exports never accumulate in WASM linear memory (`4 GiB` cap). Call `flush()` + `close()`, then hand a `Blob` URL back to the main thread for download.

### 2026 Browser Matrix & Zero-COOP/COEP Path
| Browser (Dec 2026) | WebCodecs V+A | OPFS SyncHandle | Guardrail / Fallback |
|---|---|---|---|
| **Chrome / Edge** (`157–162`) | Full HW+SW | Baseline (Worker) | Primary WebGPU + WebCodecs target. |
| **Safari macOS/iOS** (`26.0+`) | Full HW+SW (`26+`) | Baseline (Worker) | Safari `16.4–18.7` lacks `AudioEncoder`: feature-detect → pure-WASM Opus/PCM mux or upgrade prompt. |
| **Firefox Desktop** (`160–164`) | Full (`130+`) | Baseline (Worker) | **Firefox Android** lacks WebCodecs: degrade to short-clip `rav1e` WASM AV1 or Desktop notice. |

- **Zero-COOP/COEP Path:** WebGPU, WebCodecs, and OPFS `createSyncAccessHandle` **do NOT require** `COOP/COEP` headers. CapStudio Web checks `self.crossOriginIsolated` at worker boot: when `false` (embedded/third-party stock media without CORP), it runs single-threaded WASM SIMD (`vello_gpu` WebGL2/WebGPU + single-threaded `vello_cpu`); when `true` (`.github/release/web/coop-coep-headers.json` active), it optionally unlocks `SharedArrayBuffer` MT workers.

---

## 4. M12.3 — Zero-GPL 3-Tier Video Encoder Routing

**Target Crates:** `crates/capstudio-container/src/hw_codec/`, `crates/capstudio-packaging`, `deny.toml`

### Deterministic 3-Tier Router (`VideoEncoderRouter`)
1. **Tier 1 — Zero-Copy OS Hardware (`HardwareVideoEncoder`):**
   - **macOS/iOS:** `objc2-video-toolbox 0.3.2` (`AVCC` NALUs, Apple OS patent indemnity).
   - **Windows:** `windows 0.101.0` Media Foundation `IMFSinkWriter` (Microsoft H.264/AAC indemnity; probe HEVC/AV1 MFTs).
   - **Android:** `ndk 0.9.0` `AMediaCodec` (runtime `MediaCodecList` probe; API 36 / 16 KB ELF page-aligned).
   - **Linux:** `cros-libva 0.0.13` (`BSD-3-Clause`) — **mandatory runtime VAEntrypointEncSlice probe** because stock Fedora/RHEL Mesa strips H.264/HEVC VA-API encode.
   - **Web:** `WebCodecs` (`VideoEncoder` via M12.2).
2. **Tier 2 — Royalty-Free Software AV1:**
   - **Primary Desktop (x64/ARM64):** `shiguredo_svt_av1 2026.2.0` (`BSD-3-Clause-Clear` + AOMedia Patent 1.0, preset `8–10`, 8-bit `YUV420p` → `av1C` OBU into `shiguredo_mp4`).
   - **Fallback / CI / WASM:** `rav1e 0.8.1` (`BSD-2-Clause` + AOMedia Patent 1.0, pure Rust, zero CMake dependency).
3. **Tier 3 — Opt-In Runtime-Loaded Software H.264 (`openh264 0.9.10`):**
   - **Cargo Guardrail:** `openh264 = { version = "0.9.10", default-features = false, features = ["libloading"] }`.
   - **Patent Firewall:** Compiling `openh264` with its default `source` feature statically links C code and **forfeits Cisco's MPEG-LA patent coverage**. CapStudio strictly bans `openh264/source` in `tools/capstudio-arch-guard.py` and CI. On Linux/headless systems lacking VA-API H.264, UI prompts the user to download Cisco's unmodified, SHA-256-verified prebuilt `.so`/`.dll`/`.dylib` directly from Cisco, displays the verbatim Cisco BSD binary EULA notice, and loads it via `libloading`.

---

## 5. M12.4 — Pure-Rust Permissive G2P, `<150 MiB` ONNX TTS & 60fps Lip-Sync

**Target Crates:** `crates/capstudio-ai-offline`, `crates/capstudio-audio`

### Zero-GPL G2P + Sequential ONNX TTS (`<150 MiB` RAM Cap)
- **License Laundering Defense:** Explicitly ban `espeak-ng` (`GPL-3.0-or-later`), `piper-tts` (`GPL-3.0-or-later` + `CC-BY-NC` voice cards), and `loqui` (flagged `LGPL-3.0` risk on Lib.rs) in `SpdxModelLicenseFirewall` + `deny.toml`.
- **Pure-Rust Permissive G2P:** Use `sayd-misaki-en 0.1.0` (`Apache-2.0`, `1.5 MB`, Misaki port) for English IPA + a pure-Rust CMUdict (`BSD-2-Clause`) & deterministic letter-to-sound OOV fallback in `capstudio-ai-offline::g2p` (extendable per-locale via Apache-2.0 rule tables for Hindi/Hinglish).
- **ONNX Runtime (`ort 2.0.0-rc.15`, `load-dynamic`):** Reuse M10's `SequentialSessionOrchestrator` so only one ONNX session resides in RAM at a time (`<150 MiB` ceiling, unloaded before STT/Vision):
  - **Desktop Default:** `Kokoro-82M-v1.0-ONNX` (`q8`, `88.6 MB`, `Apache-2.0`, 8 langs, 24 kHz).
  - **Mobile / Web Default:** `KittenTTS-Nano-0.8-int8` (`25 MB`, `Apache-2.0`, 15M) or `KittenTTS-Mini-0.8` (`78.3 MB`, `Apache-2.0`, 80M); verify per-repo weights license before enabling `KittenTTS 2` (`8.8–17 MB/lang` nano checkpoints).
  - **All weights** require fail-closed SHA-256 verification via `assets/models/manifest.json`.

### Dual-Path 60fps Lip-Sync (`crates/capstudio-audio/src/viseme.rs`)
1. **TTS Track (Zero Latency, `0 MB`):** Map IPA phoneme tokens + Kokoro/KittenTTS duration frames directly to 15 Oculus / Preston Blair visemes (`sil`, `PP`, `FF`, `TH`, `DD`, `kk`, `CH`, `SS`, `nn`, `RR`, `aa`, `E`, `I`, `O`, `U`) with 16.67 ms (60fps) linear interpolation & co-articulation smoothing.
2. **Mic / Recorded Voiceover (`<1 MB` Pure-Rust DSP):** Frame 16 kHz mono audio (`25 ms` Hann window, `16.67 ms` hop), run `rustfft 6.4.0` (`wasm_simd` enabled on `wasm32`), extract 13 MFCCs + delta energy + zero-crossing rate, and score against pre-calibrated vowel/fricative/plosive Gaussian profiles for 60fps 2D/3D avatar rigs with zero ML weights.

---

## 6. M12.5 — 6-Platform GitHub Actions Optimization & Low-Frequency Budget

**Target File:** `.github/workflows/release-6-platforms.yml`

### 2026 Runner Economics & Low-Frequency GitHub Safety Protocol
- **Public repos:** Free standard runners (unlimited). **Private repos (Free plan):** `2,000` included minutes/month with **Linux `1×`**, **Windows `2×`**, **macOS `10×`** multipliers (note: private-repo macOS runners require an active billing method even with a `$1` cap to avoid `Usage blocked`).
- **Safety Protocol Alignment:** Keep 95%+ of builds/tests local (`tools/capstudio-verify.sh` + Google Drive `.bundle` backups). Trigger `release-6-platforms.yml` **only** on consolidated milestone tags (`v*.*.*`) or targeted `workflow_dispatch` (`inputs.platform`) — never on every push or schedule.

### Concrete Workflow Optimizations for `release-6-platforms.yml`
1. **Shared Compilation Cache (`sccache` + `rust-cache`):** Add `mozilla-actions/sccache-action@v0.0.9` with `RUSTC_WRAPPER=sccache` and `SCCACHE_GHA_ENABLED=true` on `macos-desktop`, `windows-x64-arm64`, and `linux-desktop` alongside `Swatinem/rust-cache@v2` (`shared-key` per target triple + `cache-on-failure: true`), cutting cold Rust+C (`shiguredo_svt_av1`) rebuilds by ~60–75%.
2. **Prebuilt Rust CLI Tools (`taiki-e/install-action` / `cargo-binstall`):** Never `cargo install` from source in CI; install `cargo-deny`, `wasm-pack`, or `cargo-nextest` in `<5s` via `taiki-e/install-action@v2` (falls back to `cargo-binstall`).
3. **Full Flutter + Native Cache Coverage:** Keep `subosito/flutter-action@v2` (`cache: true`) and add `actions/cache@v4` for:
   - Dart pub cache (`~/.pub-cache` / `%LOCALAPPDATA%\Pub\Cache`, keyed on `apps/capstudio_app/pubspec.lock`).
   - Android Gradle (`~/.gradle/caches`, `~/.gradle/wrapper`, keyed on `*.gradle*`).
   - macOS/iOS CocoaPods (`apps/capstudio_app/{macos,ios}/Pods` + `~/Library/Caches/CocoaPods`, keyed on `Podfile.lock`).
4. **macOS `10×` Minute Protection:** Add `timeout-minutes: 25` on `macos-desktop`/`ios-mobile` (`35` on `windows-x64-arm64`, `20` on `ubuntu-latest`), and share a single `macos-latest` artifact/cache key across macOS & iOS when `inputs.platform == 'all'` to minimize 10×-billed wall time.
5. **Zero-GPL + `openh264/source` CI Preflight:** Extend `compliance-preflight` (Linux `1×`, `<30s`) to fail fast on any GPL/LGPL crate (`cargo deny check licenses`), any `openh264/source` feature activation, or any `espeak-ng`/`piper-tts` reference before spawning 6 platform runners.

---

## 7. Ready-to-Append Milestone 12 Checklist (`docs/MASTER_BUILD_PLAN.md`)

```markdown
## Milestone 12 — Sparse-Strip Vello Captions, Zero-GPL Web/AV1 Export, On-Device TTS/Lip-Sync & Fast 6-Platform CI (Planned)
- [ ] **M12.1 — Vello Sparse Strips Caption & Emoji Vector Renderer (`crates/capstudio-text`, `crates/capstudio-render`, `apps/capstudio_app`)**: Bump workspace MSRV to `1.96`, integrate `parley 0.14.0` (`complex-scripts`) + `fontique 0.14.0` (`fontconfig-dlopen`) + `glifo 0.6.0` + `vello_gpu 0.5.0` (`wgpu`/`webgl` WebGL2, zero compute) / `vello_cpu 0.5.0` (`u8_pipeline`/`f32_pipeline`, `png` emoji), and retire Flutter `CustomPainter` caption stroke/pill painting for 1:1 preview=export parity.
- [ ] **M12.2 — Pure-Rust `wasm32` WebGPU + WebCodecs + OPFS Streaming Export (`crates/capstudio-container`, `apps/capstudio_app/web/`)**: Implement Dedicated Web Worker pipeline (`wgpu`/`vello_gpu` `OffscreenCanvas` → `web-sys 0.3.107` `VideoEncoder`/`AudioEncoder` → `shiguredo_mp4 2026.5.0` `Fmp4SegmentMuxer` → OPFS `createSyncAccessHandle`) with Safari `26+`/Firefox Android probes and zero-COOP/COEP single-threaded WASM SIMD fallback.
- [ ] **M12.3 — Zero-GPL 3-Tier Video Encoder Router (`crates/capstudio-container/src/hw_codec/`, `tools/capstudio-arch-guard.py`)**: Wire `VideoEncoderRouter` across Tier-1 `HardwareVideoEncoder` (VideoToolbox, Media Foundation, AMediaCodec, VA-API runtime probe, WebCodecs) → Tier-2 `shiguredo_svt_av1 2026.2.0` (`BSD-3-Clause-Clear`) & `rav1e 0.8.1` (`BSD-2-Clause`) → Tier-3 opt-in Cisco `openh264 0.9.10` (`libloading` only, CI lint banning `source` feature).
- [ ] **M12.4 — Pure-Rust Permissive G2P, `<150 MiB` ONNX TTS & 60fps Viseme Lip-Sync (`crates/capstudio-ai-offline`, `crates/capstudio-audio`)**: Integrate `sayd-misaki-en 0.1.0` (`Apache-2.0`) + CMUdict OOV G2P (zero `espeak-ng`/`piper-tts`/`loqui`), drive `Kokoro-82M-v1.0-ONNX` (`q8`, `88.6 MB`) & `KittenTTS-Nano-0.8-int8` (`25 MB`) via `ort 2.0.0-rc.15` sequential session (`<150 MiB`), and ship IPA-to-viseme + `<1 MB` `rustfft 6.4.0` MFCC 60fps lip-sync.
- [ ] **M12.5 — 6-Platform GitHub Actions Caching & Compliance Gate Optimization (`.github/workflows/release-6-platforms.yml`)**: Add `mozilla-actions/sccache-action` (`SCCACHE_GHA_ENABLED=true`), `taiki-e/install-action` (`cargo-binstall`), pub/Gradle/CocoaPods caches, `timeout-minutes` guards for `10×` macOS runners, and fail-fast Zero-GPL + `openh264/source` preflight checks aligned with the low-frequency GitHub safety protocol.
```
