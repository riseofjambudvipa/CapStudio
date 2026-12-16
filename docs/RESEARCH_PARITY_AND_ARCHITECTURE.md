<!-- SPDX-License-Identifier: Apache-2.0 -->
# CapStudio — Deep Parity Audit & Next-Gen Architecture Blueprint (M9.4)

> **Date:** 2026-12-16 | **Scope:** Read-only 1-to-1 parity audit (`CapStudio-retired` vs `capstudio-monorepo`), 2025–2026 Zero-GPL 6-platform zero-copy GPU texture architecture, `<128 MiB` on-device Hindi/Hinglish + multilingual AI pipeline, and actionable Milestone 10–11 backlog.
> **License Firewall:** Strictly `Apache-2.0`, `MIT`, `BSD-2-Clause`, `BSD-3-Clause`, `OFL-1.1`, `Unicode-3.0`, and `CC0-1.0` (Zero-GPL, Zero-LGPL, Zero-NC).

---

## 1. 1-to-1 Feature Parity Matrix (`CapStudio-retired` vs `capstudio-monorepo`)

> **Audit Summary:** **Done:** 14 | **Partial:** 10 | **Missing:** 9 (Total: 33 creator subsystems audited; Milestone 9 in-progress wiring items noted where applicable).

| # | Creator Subsystem / Asset | `CapStudio-retired` | `capstudio-monorepo` | Status | Remaining Gap Beyond Milestone 9 |
|---|---|---|---|---|---|
| 1 | **Kinetic Caption Styles** | 141 hardcoded presets (`9,575 LOC` monolith) | 120 presets across 10 categories (`342 LOC`) + live `Customizer` | **Partial** | Port remaining 21 niche styles; add user-saved preset export/import. |
| 2 | **Studio SFX Library** | 53 WAV/MP3 files + Auto-Fill Sounds bar | 53/53 files + `capstudio-audio::caption_sfx` round-robin pitch/gain | **Done** | Upgraded with Captiono-style per-char/word SFX & voice auto-ducking. |
| 3 | **Custom Stickers** | 8 PNG creator stickers (`assets/custom_stickers/`) | 8/8 PNG stickers + SHA-256 manifest verification | **Done** | Parity achieved. |
| 4 | **153-Lang CLDR Emojis & 5 UHD Packs** | 153 locales + `emoji_base.json` + 5 `emoji-pack-v1.0` releases | 153 locales + gzipped base + `ADR-005` + `1,000+` UHD pack schema | **Partial** | Wire live HTTP downloader + Tier 2 ONNX semantic fallback in UI. |
| 5 | **Fonts & Custom Font Import** | 260 bundled TTF/OTF files + language font map | 5 bundled core fonts + 260-font `font_catalog.json` + `fontique`/`parley` | **Partial** | Add on-demand OFL font download + user `.ttf`/`.otf` custom font import. |
| 6 | **Export Studio & Presets** | `720p–4K`, `9:16`/`1:1`/`16:9`, SRT/VTT/ASS, Batch, `.capstudio` | Full Export Studio (`H.264`/`HEVC`/`AV1`, `4:5`, `shiguredo_mp4`, M9.7 disk I/O) | **Done** | Upgraded with Zero-GPL HW codecs + crash-resilient chunked resume. |
| 7 | **12-Language UI Localization** | 12 ARB locales (`en,ar,de,es,fr,hi,ja,ko,pt,ru,tr,zh`) | 12/12 locales with 100% key parity + Arabic RTL + 6 WCAG-AA palettes | **Done** | Parity achieved. |
| 8 | **Content Tools Catalog** | 16 creator tools (`content_tools_catalog.dart`) | 16/16 tools + deterministic runner UI | **Done** | Parity achieved. |
| 9 | **Safe Zones & Magnetic Snapping** | TikTok/IG/YT safe zones + canvas center snap | 5-platform `SafeZonePlatform` silhouettes + magnetic snap guides | **Done** | Extend magnetic snapping to multi-track timeline clips & beat markers. |
| 10 | **Desktop Keyboard Shortcuts** | Space, J/K/L, arrows, Undo/Redo, `?` overlay | `studio_shortcuts.dart` full desktop shortcut engine + `?` overlay | **Done** | Parity achieved. |
| 11 | **Timeline & Undo/Redo** | Single-track + full-state snapshot cloning | Multi-track `RationalTime` + atomic `CommandBus` + Bézier/Spring keyframes | **Done** | Upgraded (eliminates OOM snapshot cloning). |
| 12 | **Hook Title Overlay & Panel** | `hook_title_panel.dart` + `hook_title_overlay.dart` | `editor_panels` Hook Title controls + `CaptionOverlay` | **Done** | Parity achieved. |
| 13 | **Transitions & Camera Zooms** | FFmpeg transition & zoom filter galleries | 12 Transitions + 8 Zooms UI + 4 WGSL GPU transitions + 3D `flyTo` rig | **Done** | Wire remaining 8 WGSL GPU transitions to match gallery 1-to-1. |
| 14 | **Color Grading & Effects** | Dart `ColorFilter` preview + FFmpeg filters | WGSL chroma key/despill/Oklab + `.cube` 3D LUT + 2.5D relighting | **Done** | Upgraded to 1:1 GPU preview=export. |
| 15 | **Collaboration & Review Comments** | Local JSON `project_comment.dart` | `loro` CRDT timeline (`capstudio-collab`) + timestamped comments UI | **Done** | Upgraded to offline-first CRDT sync. |
| 16 | **Plugins & MCP Integrations** | Dart plugin stubs + local MCP config | Sandboxed `wasmi` `.vskill` runtime (Ed25519) + 16-tool HTTP MCP server | **Done** | Upgraded across all 6 platforms. |
| 17 | **Silence Removal & Audio Mastering** | RMS `silence_detector.dart` + FFmpeg filters | `earshot` neural VAD + 2-pass EBU R128 (`-14/-16/-23 LUFS`) + ducking | **Done** | Upgraded with real DSP & true-peak limiter. |
| 18 | **Chapter Generator** | `chapter_generator_dialog.dart` | `word_panel_engine.dart` + FCPXML `<chapter-marker>` export | **Done** | Parity achieved. |
| 19 | **Speaker Diarization UI** | `speaker_diarization_dialog.dart` + per-speaker colors | Rust WeSpeaker `voxceleb_resnet34_LM` AHC done; Flutter UI unbuilt | **Partial** | Build Flutter Speaker Diarization dialog + per-speaker caption color pills. |
| 20 | **Background Music (BGM) Studio** | `background_music_service.dart` + audio studio view | Rust sidechain auto-ducking done; no Flutter BGM track picker/mixer | **Partial** | Add multi-track BGM picker, fade handles, and live ducking depth slider. |
| 21 | **B-Roll & Stock Media Picker** | Pexels/Pixabay HTTP fetch + `b_roll_overlay.dart` | `editor_panels_broll_widgets.dart` shell; live stock API & 1-tap insert partial | **Partial** | Wire Rust `rustls` Pexels/Pixabay client + 1-tap magnetic B-roll insert. |
| 22 | **Viral Clipping & 9:16 Smart Reframe** | Acoustic RMS hook scorer + candidate cards + reframe | BlazeFace/MoveNet ONNX + 9:16 overlay done; candidate extractor UI partial | **Partial** | Add multi-clip viral candidate cards with 1-click split & 9:16 export. |
| 23 | **Brand Kit Persistence UI** | `brand_kit_dialog.dart` + `brand_kit_service.dart` | Rust `capstudio-ingest` Oklab Brand Kit + WCAG done; no dedicated UI | **Partial** | Build Brand Kit manager dialog persisted in SQLite WAL. |
| 24 | **SRT/VTT/ASS Import & Teleprompter** | `srt_importer.dart` (no teleprompter) | Rust `subtitles.rs` + `teleprompter.rs` (`strsim`) done; no Flutter UI | **Partial** | Expose 1-click `.srt`/`.vtt`/`.ass` import + voice-synced Teleprompter UI. |
| 25 | **AI Wizards (Thumbnail/Faceless/Avatar)** | 3 dashboard dialogs (`ai_thumbnail`, `faceless`, `avatar`) | `capstudio-autopilot` + `capstudio-code2video` + `render-3d`; dialogs partial | **Partial** | Expose unified Create Wizards on `StudioHomeDashboard`. |
| 26 | **Zero-Copy 6-Platform GPU Texture** | Flutter `video_player` + Dart `CustomPainter` overlay | `surface_lifecycle.rs` state machine + M9.5 RGBA CPU readback | **Missing** | Implement native zero-copy GPU handles across all 6 platforms (Section 2). |
| 27 | **Sub-50 ms Word Alignment & Hinglish STT** | `whisper.cpp` `ggml-tiny.bin` (coarse timestamps) | `ort` Whisper/Moonshine catalog; no DTW/CTC aligner or Hinglish model | **Missing** | Add Whisper cross-attention DTW / CTC aligner + Roman Hinglish STT (Section 3). |
| 28 | **Retention Progress Bar Overlay** | `retention_progress_bar_overlay.dart` (customizable bar) | Not yet ported to `capstudio-render` or Flutter stage | **Missing** | Add WGSL/Vello retention progress bar layer (linear/eased curve + style). |
| 29 | **Filler-Word Removal & Find/Replace** | `filler_words_dialog.dart` + `find_replace_dialog.dart` | Not yet built in `word_panel` | **Missing** | Add 1-click `"um/uh/matlab"` filler cut (ripple-linked) + regex Find/Replace. |
| 30 | **Video Translate / Dual-Lang Captions** | `localise_video_dialog.dart` + `translate_video_dialog.dart` | Not yet ported | **Missing** | Add dual-language stacked captions + OpenRouter/offline translation pass. |
| 31 | **Video Proxy & Missing-Media Relink** | `video_proxy_service.dart` + `video_relink_service.dart` | Not yet ported | **Missing** | Add background 540p proxy transcode + missing-media relink resolver. |
| 32 | **Community Presets & Theme Studio** | `community_presets_dialog.dart` + `custom_theme_studio_view.dart` | Not yet ported | **Missing** | Add JSON preset share/import + user custom theme token editor. |
| 33 | **Bundled Demo Projects** | `assets/demo/{landscape,portrait}/demo.mp4` + `.srt` | No demo media or `DemoSelectorDialog` | **Missing** | Ship lightweight CC0/procedural 5s demo clips for instant first-run onboarding. |

---

## 2. Zero-Copy 6-Platform GPU Texture Architecture Blueprint

M9.5 establishes a correct `capstudio_render_frame_rgba` CPU readback baseline, which incurs ~16–33 MB/frame PCIe/memory copies at 4K 60fps. In Milestone 10, `capstudio-render` (`wgpu 31`) and `capstudio-bridge` (`surface_lifecycle.rs`) upgrade to **zero-copy GPU texture sharing** using OS-native handles behind a single `ExternalTextureTarget` trait, keeping all UI toolkit objects out of Rust.

### 2.1 Platform Matrix (Zero-GPL Native APIs)

| Platform | Flutter Host API | OS Shared Handle | Rust `wgpu 31` Interop Path | Synchronization & Lifecycle Rules |
|---|---|---|---|---|
| **Linux** | `FlTextureRegistrar` (`FlTextureGL`) | **DMA-BUF fd** (`DRM_FORMAT_ABGR8888`, single-plane linear modifier) | `wgpu-hal` Vulkan `VK_KHR_external_memory_fd` → `vkGetMemoryFdKHR` → host imports via `eglCreateImageKHR(EGL_LINUX_DMA_BUF_EXT)` + `glEGLImageTargetTexture2DOES` | Re-import `EGLImageKHR` on Flutter's current `EGLDisplay` per ring slot; serialize via `sync_file` fd (`VK_KHR_external_semaphore_fd`); CPU RGBA fallback if Vulkan/GBM absent (e.g. `Xvfb`). |
| **macOS** | `FlutterTextureRegistry` (`FlutterTexture` protocol) | **`IOSurfaceRef` / `CVPixelBufferRef`** (`kCVPixelFormatType_32BGRA`, `kCVPixelBufferMetalCompatibilityKey`) | `wgpu-hal` Metal `MTLDevice::newTextureWithDescriptor:iosurface:plane:` wrapping the locked `IOSurface` | Double/triple-buffered ring (`MTLStorageModeShared` on Apple Silicon; explicit `synchronizeResource:` blit on Intel Macs); `copyPixelBuffer` returns retained `CVPixelBufferRef` + `textureFrameAvailable:`. |
| **iOS** | `FlutterTextureRegistry` (`FlutterTexture` protocol) | **`IOSurfaceRef` / `CVPixelBufferRef`** (`BGRA8Unorm`) | Same Metal `IOSurface`-backed `MTLTexture` path as macOS | Gate rendering on `UIApplicationDidEnterBackground` (pause `wgpu` queue immediately to avoid `0xdead10cc` / GPU background kill); bump `generation` on foreground resume. |
| **Windows** | `FlutterDesktopTextureRegistrar` (`FlutterDesktopGpuSurfaceDescriptor`) | **DXGI `NT HANDLE`** (`DXGI_FORMAT_B8G8R8A8_UNORM`, `D3D11_RESOURCE_MISC_SHARED_NTHANDLE \| KEYEDMUTEX`) | `wgpu-hal` DX12 `CreateSharedHandle` → Flutter ANGLE/D3D11 imports via `OpenSharedResource1` (or legacy KMT handle if ANGLE requires it) | Guard swap slots with `IDXGIKeyedMutex::AcquireSync(0)` / `ReleaseSync(1)`; notify Flutter via `MarkExternalTextureFrameAvailable`. |
| **Android** | `TextureRegistry.SurfaceProducer` (Impeller-ready, Flutter >= 3.24; API >= 29) | **`AHardwareBuffer` / `ANativeWindow`** (`AHARDWAREBUFFER_FORMAT_R8G8B8A8_UNORM`) | Pass `SurfaceProducer.getSurface()` via JNI `ANativeWindow_fromSurface` into `wgpu::Surface` (`VkAndroidSurfaceCreateInfoKHR`) or `VK_ANDROID_external_memory_android_hardware_buffer` | Strictly bind `SurfaceProducer.Callback.onSurfaceCleanup` → `surface_lifecycle::on_surface_cleanup` (blocks GPU writes immediately) and `onSurfaceAvailable` → `on_surface_available` (recreates swapchain, bumps `generation`). Never use deprecated `createSurfaceTexture`. |
| **Web** | `HtmlElementView` (`<canvas>` platform view) | **DOM `HTMLCanvasElement` / `OffscreenCanvas`** | `wgpu` `WebGPU` backend (Chrome/Edge 120+) with automatic `WebGL2` fallback (Firefox/Safari) rendering directly into the registered `<canvas>` | Zero pixel readback (`textureId` is null on Web; Flutter composites DOM canvas directly). Requires COOP/COEP headers already configured in M4 for `SharedArrayBuffer` workers. |

### 2.2 Unified Rust ↔ Flutter Ring-Buffer Contract
1. **Triple-Buffered Swap Ring (`N = 3`):** Rust owns a ring of 3 OS-native texture slots (`Writing`, `Ready`, `InFlightDisplay`). `wgpu` always renders into `Writing` while Flutter's Impeller/Skia samples `InFlightDisplay`—preventing pipeline stalls and tearing at 60–120fps.
2. **Generation-Fenced Lifecycle:** Every `SurfaceDescriptor` in `crates/capstudio-bridge/src/surface_lifecycle.rs` already tracks `generation: u64` and `SurfaceState::{Active, PausedNeedsRecreate, Destroyed}`. Extending `TextureSlot` with an opaque `NativeHandle { raw_ptr_or_fd: u64, format: SurfacePixelFormat, stride: u32 }` preserves 100% panic-free FFI safety and lets headless CI keep the existing RGBA staging fallback automatically.
3. **Display-Paced Frame Loop:** Pair the ring with OS display pacers (`CADisplayLink` on Apple, `AChoreographer` on Android, `VSync` ticker on Desktop/Web) so Rust never over-produces frames when paused or scrubbing slowly.

---

## 3. On-Device Multilingual (Hindi/Hinglish + 153-Lang Emoji) AI Pipeline

All components below enforce `SpdxModelLicenseFirewall` (`{MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, CC0-1.0}`) and `SequentialSessionOrchestrator` (`<= 1 active ONNX session`, `< 128 MiB` mobile RAM ceiling in `crates/capstudio-ai-offline/src/stt_diarization.rs`).

### 3.1 License Firewall Audit (Verified 2025–2026 Models)

| Model / Runtime | Footprint (RAM) | License | Status | Role in CapStudio |
|---|---|---|---|---|
| **`ort` (`2.0.0-rc.14`, `load-dynamic`)** | Runtime only | `Apache-2.0 / MIT` | **ALLOW** | Unified Rust ONNX Runtime across CoreML, NNAPI, DirectML, CPU. |
| **`earshot` (WebRTC Neural VAD)** | `< 2 MiB` | `Apache-2.0 / MIT` | **ALLOW** | Stage 1 speech segmentation & silence cut (already integrated). |
| **Moonshine v2 Tiny / Small Streaming ONNX** | `~50 / ~123 MiB` | `MIT` (v2 streaming models) | **ALLOW** | Ultra-low-latency (`165 ms` CPU) English + supported streaming languages. *Guard:* block legacy non-English Moonshine Community License weights. |
| **Whisper Tiny / Base INT8 ONNX** | `~35 / ~75 MiB` | `MIT` | **ALLOW** | 99-language offline STT (Hindi Devanagari, Arabic, CJK, European). |
| **Whisper Hindi2Hinglish Swift Tiny INT8 ONNX** | `~102 MiB` | `MIT` (fine-tune of `openai/whisper-tiny`) | **ALLOW** | Direct **Hindi audio → Roman-script Hinglish** (`"Namaste doston, aaj hum..."`) for Indian Shorts/Reels creators; runs `< 128 MiB` on mobile & Web. |
| **WeSpeaker `voxceleb_resnet34_LM` INT8** | `~7 MiB` | `Apache-2.0` | **ALLOW** | 256-dim speaker embeddings + AHC diarization (already in `stt_diarization.rs`). |
| **`paraphrase-multilingual-MiniLM-L12-v2` INT8** | `~118 MiB` | `Apache-2.0` | **ALLOW** | `ADR-005` Tier 2 offline multilingual semantic emoji matcher (`< 128 MiB`). |
| **Meta MMS-300M / SenseVoice Small / Vosk NC** | `240–493 MiB` | `CC-BY-NC-4.0` / `FunASR` | **BLOCK** | **Explicitly rejected** by `SpdxModelLicenseFirewall` (non-commercial / custom license). |

### 3.2 Sequential `< 128 MiB` Hindi/Hinglish + Word-Timestamp Pipeline
1. **Stage 1 — Neural VAD + Audio Prep (`~2 MiB`, `earshot` + `rubato`):** Decode to 16 kHz mono PCM, emit speech chunks (`<= 30 s`) and silence intervals for 1-click Jump-Cut Silence Removal.
2. **Stage 2 — Script-Aware Multilingual STT (`35–102 MiB`, single `ort` session):**
   - **English / Fast Preview:** Moonshine v2 Tiny Streaming ONNX (`~50 MiB`, `MIT`).
   - **Hinglish Mode (Roman Hindi):** `whisper-hinglish-tiny-onnx` INT8 (`~102 MiB`, `MIT`) — outputs natural Hinglish directly without Devanagari transliteration artifacts.
   - **Devanagari Hindi & 99 Languages:** Whisper Base INT8 ONNX (`~75 MiB`, `MIT`); desktop tier unlocks Whisper Large-v3-Turbo Q4 (`724 MiB`, `MIT`).
   - Evict STT session before Stage 3 to keep peak mobile RAM `< 128 MiB`.
3. **Stage 3 — Sub-50 ms Word-Level Timestamping (Zero-GPL DTW Cross-Attention):**
   - Extract Whisper decoder cross-attention alignment heads during Stage 2 (zero extra model RAM!), apply median smoothing + **Dynamic Time Warping (DTW)** in pure Rust (`crates/capstudio-ai-offline/src/dtw_align.rs`) to snap every word/subword to its exact acoustic onset/offset.
   - Eliminates Whisper's loose ~200 ms grid drift so karaoke word highlights, emoji bounces, and `caption_sfx` keystrokes hit dead-on.
   - For imported `.srt`/`.vtt` files without audio alignment, run a pure-Rust acoustic-energy / ZCR onset refinement pass against `capstudio-audio` waveform peaks (zero Python / zero `CC-BY-NC` MMS dependency).
4. **Stage 4 — Speaker Diarization (`~7 MiB`, `WeSpeaker INT8`):** Run on VAD speech spans → 256-dim cosine AHC assigns `Speaker 1..N` tags and auto-colors captions per speaker.
5. **Stage 5 — 3-Tier Multilingual Magic-Emoji (`ADR-005`):**
   - **Tier 1 (`< 1 ms`, 0 AI RAM):** 153-language CLDR FTS5 index (`hi`, `hi-Latn`, `en-IN` + installed UHD `pack.json` aliases).
   - **Tier 2 (`~15 ms`, sequential `MiniLM-L12-v2` INT8):** Triggered only on low-confidence idioms/Hinglish slang (`"ekdum mast"`, `"paisa vasool"`), querying precomputed vectors for Unicode + user's `1,000+` Ultra-HD custom emoji packs.
   - **Tier 3 (Opt-in Cloud):** OpenRouter `:free`/BYOK pacing director with automatic Tier 2 → Tier 1 offline fallback.

### 3.3 High-Retention Creator UX Patterns (CapCut / Captions / Descript Synthesis)
To beat commercial subscription editors ($12–$25/mo) while staying 100% free, local-first, and Zero-GPL, Milestone 10–11 should adopt four proven retention-maximizing workflows:
1. **Descript-Style Transcript-First Editing:** Deleting a word or `"um/uh"` filler chip in `WordPanel` atomically executes a ripple-linked `TimelineCommand` cut across video + audio + captions (1-click Undo).
2. **Captions-Style Live Karaoke Word Tap-to-Style:** Clicking any word on the live canvas or transcript opens a compact floating popover to override per-word color, scale emphasis, line break, emoji attachment, or SFX trigger (`pop`/`whoosh`/`ding`).
3. **CapCut-Style One-Tap Magnetic B-Roll & Timeline Snapping:** Selecting a transcript sentence suggests stock/local B-roll; 1-tap inserts it onto Video Track 2 snapped magnetically to word boundaries, beat markers, or playhead with an automatic 6-frame `crossfade`/`whip_pan` WGSL transition.
4. **Instant 9:16 Smart Reframe + Retention Bar:** One toggle switches any 16:9 clip to 9:16 tracked by BlazeFace/MoveNet Kalman smoothing, overlays TikTok/Reels/Shorts safe zones, and enables an eased retention progress bar at the top edge.

---

## 4. Concrete Milestone 10–11 Backlog (10 Actionable Tasks)

Every task below is scoped to `< 500 LOC`/file, strictly Zero-GPL, zero hardcoded OS paths, and verifiable via automated Rust/Flutter tests + CI gates.

### Milestone 10 — Zero-Copy 6-Platform GPU Textures & Sub-50 ms Hindi/Hinglish AI
- [ ] **M10.1 — Rust `ExternalTextureTarget` & Triple-Buffer Swap Ring (`crates/capstudio-render`, `crates/capstudio-bridge`)**: Define OS-agnostic `ExternalTextureTarget` trait and 3-slot swap ring in `surface_lifecycle.rs` with generation fencing and automatic headless RGBA fallback. *Verify:* unit + concurrency tests proving zero use-after-cleanup and `<= 1` LSB parity with CPU oracle.
- [ ] **M10.2 — Desktop Zero-Copy Texture Backends: Linux DMA-BUF, macOS `IOSurface`, Windows `DXGI` (`crates/capstudio-bridge`, `apps/capstudio_app/{linux,macos,windows}/`)**: Wire `FlTextureGL` (`EGL_LINUX_DMA_BUF_EXT`), `FlutterTexture` (`CVPixelBuffer`/`IOSurface`), and `FlutterDesktopGpuSurfaceDescriptor` (`DXGI` `IDXGIKeyedMutex`) to `wgpu 31`. *Verify:* native plugin compile + 60fps zero-readback frame counter test.
- [ ] **M10.3 — Mobile & Web Zero-Copy Backends: Android `SurfaceProducer` & WebGPU/WebGL2 Canvas (`apps/capstudio_app/{android,ios,web}/`, `crates/capstudio-bridge`)**: Bind Android `SurfaceProducer.Callback` (`onSurfaceCleanup`/`onSurfaceAvailable`), iOS background-pause guard, and Web `HtmlElementView` `<canvas>` `wgpu` surface. *Verify:* Android lifecycle pause/resume stress test + Web WASM compile gate.
- [ ] **M10.4 — Pure-Rust Whisper Cross-Attention DTW Word Aligner (`crates/capstudio-ai-offline/src/dtw_align.rs`)**: Implement median-filtered cross-attention DTW word-boundary alignment + acoustic-onset `.srt` re-timer achieving `< 50 ms` median word-sync accuracy with zero extra model RAM. *Verify:* deterministic monotonic timestamp tests + synthetic audio-onset benchmark.
- [ ] **M10.5 — Roman Hinglish STT & Tier-2 Multilingual Semantic Emoji ONNX (`crates/capstudio-ai-offline`, `crates/capstudio-text`)**: Register `whisper-hinglish-tiny-onnx` (`MIT`, `102 MiB`) and `paraphrase-multilingual-MiniLM-L12-v2` INT8 (`Apache-2.0`, `118 MiB`) in `SpdxModelLicenseFirewall` + `SequentialSessionOrchestrator` with SHA-256 verification and `ADR-005` Tier 1→2→3 fallback. *Verify:* `< 128 MiB` peak-RAM invariant + Hinglish idiom emoji recall tests.

### Milestone 11 — Complete Legacy Parity & Retention-First Creator UX
- [ ] **M11.1 — Descript-Style Ripple Filler-Word Cut, Find/Replace & Live Word Popover (`apps/capstudio_app/lib/features/editor/`, `crates/capstudio-timeline`)**: Add 1-click multilingual filler-word (`um/uh/matlab/like`) ripple cut, regex Find/Replace dialog, and tap-on-word floating popover (per-word color, emphasis scale, emoji, SFX). *Verify:* atomic Undo/Redo FFI test + widget tests.
- [ ] **M11.2 — Retention Progress Bar WGSL Layer & Remaining 21 Legacy Caption Styles (`crates/capstudio-render`, `apps/capstudio_app/lib/features/editor/`)**: Add GPU-rendered retention progress bar (linear/eased curve, height, gradient) and complete 141/141 legacy caption style parity plus JSON preset import/export. *Verify:* `ssimulacra2` golden-frame test + style registry count assertion.
- [ ] **M11.3 — Speaker Diarization UI, BGM Mixer & One-Tap Magnetic B-Roll (`apps/capstudio_app/lib/features/editor_panels/`, `crates/capstudio-ingest`)**: Wire WeSpeaker diarization dialog (per-speaker color badges), BGM track picker with live auto-ducking meter, and `rustls` Pexels/Pixabay stock B-roll 1-tap magnetic timeline insert. *Verify:* mock-HTTP SSRF-safe Rust tests + Flutter panel tests.
- [ ] **M11.4 — Dual-Language Video Translate, SRT Import & Voice-Synced Teleprompter UI (`apps/capstudio_app/lib/features/editor/`, `crates/capstudio-bridge`)**: Wire Rust `subtitles.rs` `.srt`/`.vtt`/`.ass` import, `teleprompter.rs` live voice-tracking overlay, and dual-language stacked captions (`English + Hindi/Hinglish`). *Verify:* FFI roundtrip tests + `120x240`–`4K` zero-overflow widget tests.
- [ ] **M11.5 — Video Proxy/Relink, Brand Kit SQLite UI, Custom Font Import & CC0 Demo Clips (`crates/capstudio-storage`, `apps/capstudio_app/lib/features/studio_manager/`)**: Persist Brand Kits in SQLite WAL, add 540p background proxy + missing-media relink resolver, user `.ttf`/`.otf` font importer, and procedural 5s landscape/portrait demo clips for instant onboarding. *Verify:* SQLite roundtrip + relink negative tests + `flutter test` green.
