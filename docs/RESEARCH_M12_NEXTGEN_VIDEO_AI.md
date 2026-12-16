<!-- SPDX-License-Identifier: Apache-2.0 -->
# CapStudio — Deep 2026 Video Architecture & Zero-GPL AI Research (M12)

> **Date:** 2026-12-16 | **Scope:** Linebender Vello Sparse Strips (`vello_cpu`/`vello_gpu`/`glifo`/`parley`/`fontique`), Zero-GPL Browser Export (`WebGPU` + `WebCodecs` + `OPFS`), Zero-GPL Rust Software/Hardware AV1 & H.264 Encoding, and Commercial-Safe `<150 MiB` On-Device TTS & Lip-Sync.
> **License Firewall:** Strictly `Apache-2.0`, `MIT`, `BSD-2-Clause`, `BSD-3-Clause` / `BSD-3-Clause-Clear`, `OFL-1.1`, `Unicode-3.0`, and `CC0-1.0` (Zero-GPL, Zero-LGPL, Zero-AGPL, Zero-NC).

---

## 1. Linebender Vello Sparse Strips (2026 Status & Caption Migration)

Linebender has pivoted production 2D rendering from the experimental compute-centric `vello` crate to the **Sparse Strips** family (`vello_cpu`, `vello_gpu` — renamed from `vello_hybrid` in Oct 2026 — and shared `glifo` text rendering), paired with `parley` + `fontique` for Unicode/shaping/fallback.

| Crate | Verified 2026 Version | License | MSRV | Role & 2026 Maturity | Primary Source |
|---|---|---|---|---|---|
| `vello_cpu` | `0.5.0` (Dec 2026) | `Apache-2.0 OR MIT` | `1.89` | CPU-only Sparse Strips (`aarch64`/`x86`/`WASM SIMD`, `u8_pipeline` speed / `f32_pipeline` quality). Broadly usable; complex filter graphs panic and filters are unsupported in MT mode. | [crates.io/vello_cpu](https://crates.io/crates/vello_cpu) |
| `vello_gpu` | `0.5.0` (Dec 2026) | `Apache-2.0 OR MIT` | `1.89` | CPU path/tile/strip prep + GPU rasterization/compositing. Native `webgl` (GLSL) + `wgpu` backends **without compute shaders**. Early-stage; lags `vello_cpu` on full parity. | [crates.io/vello_gpu](https://crates.io/crates/vello_gpu) |
| `glifo` | `0.6.0` (Dec 2026) | `Apache-2.0 OR MIT` | `1.89` | Shared glyph-run, atlas caching, COLRv0/v1, `sbix` bitmap, emboldening, and underline/strikethrough engine inside `linebender/vello`. | [linebender/vello releases](https://github.com/linebender/vello/releases) |
| `parley` | `0.14.0` (Dec 2026) | `Apache-2.0 OR MIT` (`parley_emoji`: `MIT`) | `1.96` | Rich text layout (line breaking, bidi, shaping via `HarfRust`, outlines via `Skrifa`, Unicode via `ICU4X`). | [crates.io/parley](https://crates.io/crates/parley) |
| `fontique` | `0.14.0` (Dec 2026) | `Apache-2.0 OR MIT` | `1.96` | System font enumeration, mmap lazy loading, and script/emoji fallback (`fontconfig-dlopen` avoids hard Linux link). | [crates.io/fontique](https://crates.io/crates/fontique) |

**License Firewall Verdict:** **PASS (`Apache-2.0 OR MIT`)**. Note toolchain constraint: `parley`/`fontique 0.14.0` require Rust `1.96+`.

### WebGL2 / GLES3 Compatibility (No Compute Shaders)
Unlike the original compute-centric `vello` crate, `vello_gpu` preprocesses paths, tiles, and compact sparse strips on the CPU, then submits draw calls to the GPU for rasterization and blending. This removes the compute-shader requirement completely, enabling native **WebGL2** (via `vello_gpu`'s `webgl` GLSL backend) and **GLES3 / low-end mobile GPUs** (via `wgpu` without compute), while keeping a bit-compatible fallback to `vello_cpu` on headless CI or driver-blacklisted devices.

### 1:1 Migration Blueprint: Replacing Flutter `CustomPainter` Captions
1. **Unify Layout in Rust (`capstudio-captions`):** Replace Dart `TextPainter` metrics with `parley 0.14` + `fontique 0.14` (loading CapStudio's 5 bundled OFL fonts + user `.ttf`/`.otf` + CLDR emoji fallback). Cache `parley::Layout` per caption cue; invalidate only on style/text edits.
2. **Encode Kinetic Scene (`glifo 0.6`):** Map CapStudio's 120 kinetic caption presets (word highlight pills, stroke/shadow passes, per-word scale/spring keyframes) into a backend-agnostic `vello_common` / `glifo` command list.
3. **Dual-Backend 1:1 Parity:**
   - **Interactive Preview (60fps):** Render via `vello_gpu` directly into the M10 `ExternalTextureTarget` (`wgpu` on Desktop/Mobile, WebGL2/WebGPU on Web).
   - **Deterministic Export & Headless CI:** Render via `vello_cpu` (`u8_pipeline` for speed, `f32_pipeline` for golden snapshot tests) when GPU is unavailable, eliminating Dart-vs-Rust text wrapping and kerning drift.
4. **Retire Dart `CustomPainter`:** Keep Flutter strictly for gesture hit-testing, selection handles, and safe-zone guides; remove duplicate caption stroke/pill painting from `CaptionOverlay`.

---

## 2. Zero-GPL Browser Export (`WebGPU` + `WebCodecs` + `OPFS`) in 2026

CapStudio Web can eliminate `FFmpeg.wasm` (LGPL/GPL + 30 MB binary + slow software x264) by combining GPU compositing, browser-native hardware codecs, pure-Rust MP4 muxing, and disk-backed OPFS streaming.

### Pipeline Architecture
1. **Composite:** `wgpu` (WebGPU, with `vello_gpu` WebGL2 fallback) renders composited video + kinetic captions to an `OffscreenCanvas` inside a Dedicated Web Worker.
2. **Encode (`web-sys` / `web-codecs`):** Wrap frames in `VideoFrame` and feed `web_sys::VideoEncoder` (H.264 `avc1.4d0034` or AV1 `av01.*`) and `web_sys::AudioEncoder` (AAC/Opus). Ergonomic Rust channel wrapper: `web-codecs 0.3.10` (`MIT OR Apache-2.0`, [lib.rs/web-codecs](https://lib.rs/crates/web-codecs), requires `--cfg=web_sys_unstable_apis`). Always probe `VideoEncoder::is_config_supported()` before locking a codec string.
3. **Mux (Zero-GPL Pure Rust):** Feed `EncodedVideoChunk` / `EncodedAudioChunk` bytes into **`shiguredo_mp4 2026.5.0`** (`Apache-2.0`, `no_std`, [crates.io/shiguredo_mp4](https://crates.io/crates/shiguredo_mp4)) using `Fmp4SegmentMuxer` or standard MP4 box streaming.
4. **Disk-Backed Sink (`OPFS`):** Stream muxed chunks directly to the Origin Private File System via `FileSystemFileHandle::createSyncAccessHandle()` ([MDN](https://developer.mozilla.org/en-US/docs/Web/API/FileSystemFileHandle/createSyncAccessHandle)) inside the Worker. This avoids holding 1–4 GB 4K exports in JS/WASM heap; on completion, expose the OPFS `File` handle as a downloadable Blob URL.

### 2026 Browser Support & Header Constraints

| Browser (Dec 2026) | WebCodecs (`VideoEncoder` + `AudioEncoder`) | OPFS `createSyncAccessHandle` | Known Gaps & CapStudio Guardrail |
|---|---|---|---|
| **Chrome / Edge** (`94+`, 2026: `157–162`) | Full HW + SW | Baseline (HTTPS + Worker) | Primary full-speed export target (WebGPU + WebCodecs). |
| **Safari macOS / iOS** (`26.0+`–`27.2+`) | Full HW + SW (`26.0+`) | Baseline (HTTPS + Worker) | **Safari `16.4–18.7` is video-only** (`AudioEncoder` undefined): feature-detect `AudioEncoder` and fall back to pure-WASM PCM/Opus mux or prompt upgrade. |
| **Firefox Desktop** (`130+`, 2026: `160–164`) | Full (`130+` desktop) | Baseline (HTTPS + Worker) | **Firefox for Android** still lacks WebCodecs (`VideoEncoder` undefined): degrade gracefully to cloud/desktop export notice or WASM AV1 (`rav1e`) for short clips. |

*Primary compatibility sources:* [Can I use: WebCodecs](https://caniuse.com/webcodecs), [MDN WebCodecs API](https://developer.mozilla.org/en-US/docs/Web/API/WebCodecs_API), [TestMu AI 2026 Matrix](https://www.testmuai.com/learning-hub/webcodecs-browser-support/).

**COOP / COEP Isolation Rules:**
- **WebCodecs, WebGPU, and OPFS do NOT require COOP/COEP** — single-threaded WASM SIMD inside a Dedicated Worker exports cleanly even when embedded or fetching third-party stock media without CORP headers.
- **Multi-threaded WASM (`SharedArrayBuffer` + atomics, e.g., multi-threaded `vello_cpu` or ONNX Runtime Web threads)** strictly requires `Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy: require-corp` (or `credentialless`) so `self.crossOriginIsolated === true`. CapStudio Web must check `crossOriginIsolated` at startup and fall back to single-threaded WASM SIMD rather than crashing on `SharedArrayBuffer` `TypeError`.

---

## 3. Zero-GPL Software & Hardware AV1 / H.264 Encoding in Rust (2026)

CapStudio permanently bans `x264` and `x265` (GPLv2). Every encoder must pass both the **copyright license firewall** and **patent-indemnity audit**.

| Encoder / Backend | Verified 2026 Crate / Version | License | Patent / Legal Pitfall | Firewall Verdict |
|---|---|---|---|---|
| **Apple VideoToolbox** (macOS/iOS) | `videotoolbox` ([docs.rs](https://docs.rs/videotoolbox)) / `media-codec-video-toolbox 0.2.1` | `MIT` / `Apache-2.0` (OS framework) | H.264/HEVC patent royalties covered by Apple OS. Emits AVCC length-prefixed NALUs ready for `shiguredo_mp4`. | **PASS (Primary Apple)** |
| **Android AMediaCodec** | `ndk` (`API 21+`, x86 `API 28+`) | `MIT OR Apache-2.0` (OS NDK) | Patent coverage via OEM/OS; hardware codec caps vary by SoC (probe via `MediaCodecList`). | **PASS (Primary Android)** |
| **Windows Media Foundation** | `windows` (`IMFSinkWriter` / MFT) | `MIT OR Apache-2.0` (OS API) | Built-in H.264/AAC covered by Microsoft; HEVC/AV1 require Microsoft Store Video Extensions. | **PASS (Primary Windows)** |
| **Linux VA-API** | `cros-libva` / `libva` | `BSD-3-Clause` / `MIT` | **Distro Mesa trap:** Fedora/RHEL strip patent-encumbered H.264/HEVC VA-API encode from stock Mesa. Must probe entrypoints at runtime. | **PASS (Primary Linux w/ probe)** |
| **SVT-AV1 (SW)** | `shiguredo_svt_av1 2026.2.0` ([crates.io](https://crates.io/crates/shiguredo_svt_av1/security)), upstream `4.1.0` | `BSD-3-Clause-Clear` + AOMedia Patent License 1.0 | `BSD-3-Clause-Clear` grants no patents outside AOMedia 1.0; requires C/CMake build (`shiguredo_cmake`). Fastest zero-GPL CPU AV1. | **PASS (Primary SW AV1)** |
| **rav1e (SW)** | `rav1e 0.8.1` ([crates.io](https://crates.io/crates/rav1e)) | `BSD-2-Clause` + AOMedia PATENTS | Pure Rust (optional NASM); memory-safe and royalty-free, but slower than SVT-AV1 at 4K. Ideal for CI & pure-Rust fallback. | **PASS (Safe Fallback AV1)** |
| **OpenH264 (SW)** | `openh264 0.9.10` (Nov 2026, [crates.io](https://crates.io/crates/openh264)) | `BSD-2-Clause` (Cisco + wrapper) | **CRITICAL PATENT TRAP:** Default `source` feature compiles C locally and **forfeits Cisco's MPEG-LA patent coverage**. ONLY `libloading` with Cisco's unmodified, end-user-downloaded prebuilt binary carries Cisco's patent grant (requires verbatim Cisco EULA notice). Baseline profile limits quality; 50k+ LOC C attack surface. | **CONDITIONAL (`libloading` ONLY; ban `source` in release)** |

### Recommended 6-Platform Encoder Fallback Matrix
1. **Tier 1 (Zero-Copy Hardware):** VideoToolbox (macOS/iOS) · Media Foundation (Windows) · AMediaCodec (Android) · VA-API (Linux, after runtime entrypoint probe) · WebCodecs (Web).
2. **Tier 2 (Royalty-Free Software AV1):** `shiguredo_svt_av1` (Desktop x64/ARM64 speed preset 8–10) → `rav1e` (pure-Rust / WASM / CI deterministic fallback).
3. **Tier 3 (Opt-In Software H.264):** `openh264` with `default-features = false, features = ["libloading"]` — prompts user on Linux/headless machines lacking VA-API H.264 to fetch Cisco's official SHA-256-verified binary directly from Cisco, displaying the mandatory Cisco BSD binary notice.

---

## 4. Commercial-Safe On-Device TTS & Lip-Sync (`< 150 MiB` ONNX) in 2026

A recurring 2025–2026 **license laundering trap** in open-weight TTS is shipping `Apache-2.0` or `MIT` neural weights behind a Python pipeline that silently links **`espeak-ng` (`GPL-3.0-or-later`)** for grapheme-to-phoneme (G2P) conversion. CapStudio enforces strict binary + dependency isolation.

### 4.1 On-Device TTS Audit (`< 150 MiB` Quantized ONNX Budget)

| Model | Weights License | Quantized ONNX Size | Languages & Quality | Hidden License / Budget Trap | Firewall Verdict |
|---|---|---|---|---|---|
| **Kokoro-82M v1.0** ([HF ONNX](https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX)) | `Apache-2.0` | **`88.6 MB` (`q8`)** (`163 MB` fp16, `326 MB` fp32) | 8 langs (`EN, ES, FR, HI, IT, PT, JA, ZH`); top-tier 24 kHz naturalness. | **RED-FLAG G2P TRAP:** `pip install kokoro` / `misaki[en]` bundles `phonemizer-fork` + `libespeak-ng` (`GPL-3.0-or-later`, [kokoro#247](https://github.com/hexgrad/kokoro/issues/247)). | **CONDITIONAL PASS** — Run `q8` ONNX in Rust `ort` with **pure-permissive G2P** (Apache-2.0 Misaki lexicons + permissive neural/CMUdict fallback; **strip `espeak-ng` completely**). |
| **KittenTTS v0.8** ([GitHub](https://github.com/KittenML/KittenTTS), [HF ONNX](https://huggingface.co/onnx-community/KittenTTS-Mini-v0.8-ONNX)) | `Apache-2.0` | **`25 MB`** (`nano-int8`, 15M) · **`41 MB`** (`micro`, 40M) · **`78.3 MB`** (`mini`, 80M) | English; ~5× real-time on CPU; tiny mobile/web footprint. | **RED-FLAG G2P TRAP:** Python wrapper pulls `misaki[en]` → `espeak-ng` (`GPL-3.0-or-later`, [KittenTTS#95](https://github.com/KittenML/KittenTTS/issues/95)). | **CONDITIONAL PASS** — Best ultra-lightweight (`25–78 MB`) mobile/web TTS **only** via Rust `ort` + zero-GPL G2P. |
| **Qwen3-TTS (`0.6B` / `1.7B`)** ([GitHub](https://github.com/QwenLM/Qwen3-TTS)) | `Apache-2.0` | `~3 GB` BF16 (`0.6B`); even `int4` + 12Hz tokenizer exceeds `300+ MB` | 10 langs, 3s zero-shot voice cloning, expressive steering, sub-RT on M1 CPU ([pure-C engine](https://github.com/gabriele-mastrapasqua/qwen3-tts)). | **BUDGET FAIL (`> 150 MiB`):** Too large for default mobile/web bundle; safe license. | **LICENSE PASS / OPTIONAL PRO PACK** — Offer as opt-in Desktop Pro voice-cloning download, not core `<150 MiB` tier. |
| **Piper TTS** ([PyPI](https://pypi.org/project/piper-tts/1.3.0/), [rhasspy#93](https://github.com/rhasspy/piper/issues/93)) | **`GPL-3.0-or-later`** (engine since Jul 2025; archived repo was MIT) | `15–65 MB` per voice ONNX | 53+ languages; fast CPU VITS. | **HARD RED-FLAG (GPLv3 + NC voices):** Active Home Assistant `piper-tts` relicensed to `GPL-3.0-or-later` due to embedded `espeak-ng`; many voice cards carry `CC-BY-NC`. | **REJECT / BANNED** — Never link or bundle in CapStudio. |

### 4.2 Commercial-Safe Viseme & Lip-Sync Engine Audit

| Engine / Approach | License | Footprint & Runtime | CapStudio Fit & Red Flags | Firewall Verdict |
|---|---|---|---|---|
| **Direct TTS Phoneme-to-Viseme (In-Engine)** | `Apache-2.0` (CapStudio Rust) | `0 MB` (`< 50 LOC` Rust lookup) | Kokoro/KittenTTS G2P already produces IPA phonemes + duration frames → map directly to 15 Oculus / Preston Blair visemes with zero latency. | **PASS (Primary for TTS Avatars)** |
| **MFCC Pure-DSP Audio-to-Viseme** (inspired by `HeadAudio` / `wLipSync` / `uLipSync`) | `MIT` ([2026 Audit](https://talking-avatar.dev/alternatives/10-best-open-source-lip-sync-alternatives-2026)) | **`< 1 MB`** (pure Rust `rustfft` + Gaussian/profile classifier) | Works on any recorded microphone audio in real time (0-server, 6-platform, 15 Oculus visemes); ideal for 2D/3D stickman & cartoon avatars. | **PASS (Primary for Live/Mic Audio)** |
| **Rhubarb Lip Sync** ([LICENSE.md](https://github.com/DanielSWolf/rhubarb-lip-sync/blob/master/LICENSE.md)) | `MIT` (all deps MIT/BSD) | Native C++ batch CLI (~15 MB) | Gold-standard offline 2D cartoon visemes (A–H, X), but batch-only and C++ Pocketsphinx weight. Reference benchmark only. | **PASS (Reference / Optional)** |
| **MuseTalk / LatentSync 1.6** ([LTX 2026 Audit](https://ltx.io/blog/open-source-lip-sync-models)) | MuseTalk: `MIT`; LatentSync: `Apache-2.0` + `OpenRAIL++` | Photoreal video models (`8–18 GB` VRAM) | Out of `<150 MiB` on-device CPU/mobile budget; LatentSync weights carry OpenRAIL++ use restrictions. | **OUT OF BUDGET (Cloud/GPU Only)** |
| **Wav2Lip** | **Non-Commercial / Research-Only** (LRS2 dataset) | ~150 MB | **HARD RED-FLAG:** Commercial use strictly prohibited. | **REJECT / BANNED** |

---

## 5. Actionable Milestone 12 Backlog (5 Work Items)

1. **`M12.1` — Vello Sparse Strips Caption Renderer (`capstudio-render` + `capstudio-captions`):** Upgrade workspace MSRV to Rust `1.96+`, integrate `parley 0.14` + `fontique 0.14` + `glifo 0.6` + `vello_gpu 0.5` / `vello_cpu 0.5`, and retire Flutter `CustomPainter` caption drawing for 1:1 preview=export parity across WebGL2/GLES3/wgpu/CPU.
2. **`M12.2` — Zero-GPL Browser Export Worker (`capstudio-web`):** Implement Dedicated Web Worker pipeline (`wgpu`/`vello_gpu` → `VideoEncoder`/`AudioEncoder` via `web-sys` → `shiguredo_mp4 2026.5` → OPFS `createSyncAccessHandle`), with `AudioEncoder` / Firefox-Android capability probes and `crossOriginIsolated` single-thread fallback.
3. **`M12.3` — 6-Platform Hardware-First Encoder Trait (`capstudio-export`):** Wire `VideoEncoderBackend` across VideoToolbox, MediaFoundation, AMediaCodec, and VA-API (runtime probe), backed by `shiguredo_svt_av1` + `rav1e 0.8.1` for royalty-free SW AV1 and opt-in `openh264 0.9.10` (`libloading` only, CI lint banning `source` feature).
4. **`M12.4` — Zero-GPL On-Device TTS Engine (`capstudio-ai-tts`):** Build pure-Rust permissive G2P (Apache-2.0 Misaki lexicons + CMUdict/neural OOV fallback, CI check blocking `espeak-ng`/`piper-tts`) driving `Kokoro-82M-v1.0-ONNX (q8, 88.6 MB)` on desktop and `KittenTTS-Nano-0.8-int8 (25 MB)` on mobile/web via `ort`; add optional Pro pack hook for `Qwen3-TTS-0.6B`.
5. **`M12.5` — Pure-Rust Zero-Latency Viseme Lip-Sync (`capstudio-audio::viseme`):** Implement deterministic IPA-to-viseme mapping (for TTS tracks) plus an `<1 MB` MFCC DSP classifier (`rustfft`, 15 Oculus visemes) for recorded voiceovers, feeding CapStudio's 2D/3D avatar rigs with zero external ML dependencies.
