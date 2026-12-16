# CapStudio — Engineering Roadmap & Subsystem Ownership

> Authoritative subsystem roadmap for CapStudio. Every engineering contribution MUST stay scoped to its target crate or feature module, follow Big-Tech domain naming (zero AI-meta names like `wave_`, `batch_`, `lane_`, `team_`, `schedule_`, `w_`), enforce zero hardcoded OS paths (Linux/Windows/macOS portability), keep versions frozen unless explicitly bumped, pass all build/QA/visual gates, and keep documentation synchronized.

## Non-Negotiable Engineering Standards
- **Active Monorepo:** Current repository root (resolved dynamically; legacy archive is strictly read-only).
- **Official Name & License:** `CapStudio` under single `Apache-2.0` (`LICENSE` + `NOTICE` + `deny.toml`).
- **Latest-Only & Zero-Warning Policy:** `cargo clippy --workspace --all-targets -- -D warnings` and `flutter analyze --fatal-infos --fatal-warnings` MUST return 0 issues.
- **Real Verification (No Fake Green Tests):** Positive + negative invariant tests, live CLI/binary smoke checks, and Flutter visual/golden screenshot checks (`120x240` to `4K`).
- **Zero Silent Telemetry:** Opt-in user-reviewed redacted GitHub Issue diagnostic export only (`ADR-004`).

## Milestone 1 — Core Foundation (Completed)
- [x] `crates/capstudio-api` — `RationalTime`, `TimelineCommand`, `CommandBus`, `LlmProvider`, `SecretRedactor`.
- [x] `crates/capstudio-timeline` — Exact rational timeline engine + atomic grouped Undo/Redo transactions.
- [x] `crates/capstudio-ai-provider` — `OpenRouterProvider` (`:free` + BYOK), `LocalOpenAiCompatibleProvider` (loopback fail-safe), `LocalSecretRedactor`.
- [x] `crates/capstudio-cli` — Headless CLI exercising live CommandBus and ProviderRegistry.
- [x] `apps/capstudio_app` — Flutter 3.50.3 6-platform UI shell (`package:material_ui`, `50 MiB` `ImageCache`, `120x240dp`–`4K` overflow verified).

## Milestone 2 — Storage, Media, GPU & Diagnostics (Completed)
- [x] `crates/capstudio-storage` — Single SQLite WAL project database, schema migrations, atomic save/load.
- [x] `crates/capstudio-graph` — Incremental evaluation graph (`petgraph`) & sandboxed `rhai` (`compact_str`) expressions.
- [x] `crates/capstudio-container` — Zero-GPL MP4/fMP4 (`shiguredo_mp4`) & crash-resilient chunked export resume.
- [x] `crates/capstudio-audio` — Zero-GPL Audio DSP (`ebur128`, J/L-cut cosine crossfade, beat/plosive snap, and **Captiono-style sound-synced caption SFX**: per-character/per-word humanized typewriter/mechanical-keystroke/pop/whoosh triggers with round-robin pitch/gain micro-variation and voice auto-ducking).
- [x] `crates/capstudio-render` — 1:1 GPU Preview = Export compositor (`wgpu` + `vello` + `MemoryHints::MemoryUsage`).
- [x] `crates/capstudio-shaders` — WGSL shader registry, chroma key + despill + light-wrap, Oklab color match, 2.5D relighting.
- [x] `crates/capstudio-text` — System fonts (`fontique`/`parley`, Devanagari/RTL/COLR v1), `kurbo` SVG stroke-draw, 153-language offline Unicode CLDR + custom Ultra-HD Emoji Pack index (`ADR-005`).
- [x] `crates/capstudio-ingest` — Pure-Rust Evidence Wall PDF (`hayro`), zero-Chromium link metadata, Oklab Brand-Kit + WCAG contrast.
- [x] `crates/capstudio-ai-offline` — Quantized ONNX runtime adapters (ASR/TTS/matting + multilingual semantic emoji fallback per `ADR-005`) & `strsim` voice-synced teleprompter tracker.
- [x] `crates/capstudio-mcp` — Hardened localhost MCP (`2026-07-28`), `json-patch` dry-run diff, `.vskill` Ed25519 verification.
- [x] `crates/capstudio-diagnostics` — Opt-in redacted anonymous bug report builder & pre-filled GitHub Issue URL exporter (`ADR-004`).

## Milestone 3 — VFX, Publishing & 6-Platform Flutter Features (Completed)
- [x] `crates/capstudio-vfx` — Blender-free 3D cutaway/roundfolk scene nodes & pure-Rust L1 video stabilizer.
- [x] `crates/capstudio-publish` — Platform safe-zone masks, cross-post validators, local Retention CSV heatmap.
- [x] `crates/capstudio-bridge` — Typed Flutter↔Rust FFI bridge & OS platform adapters.
- [x] `apps/capstudio_app/lib/features/timeline` — 120fps `RepaintBoundary` playhead, micro-screen timeline UI, and live sound-synced caption style preview gallery.
- [x] `apps/capstudio_app/lib/features/ai_studio` — OpenRouter `:free`/BYOK setup, dry-run diff preview, 1-click Undo AI Turn.
- [x] `apps/capstudio_app/lib/features/diagnostics` — Opt-in "Send Anonymous Bug Report to GitHub" preview dialog.

## Milestone 4 — Autonomous Creator Autopilot, Code-to-Video Skills & Multi-Platform Delivery (Completed)
- [x] `crates/capstudio-skills` — `.vskill` / `SKILL.md` / `Motion.md` runtime loader, Ed25519 signature verifier, and AI Code-to-Video generator bridge.
- [x] `crates/capstudio-code2video` — Pure-Rust deterministic Code-to-Video scene compiler (procedural motion, kinetic typography, animated charts, stickman/roundfolk, WGSL effects).
- [x] `crates/capstudio-trends` — Autonomous topic & trend discovery engine (RSS/Atom, web signals, hook/angle scorer, zero-duplicate topic queue).
- [x] `crates/capstudio-autopilot` — End-to-end autonomous pipeline: Topic -> Script -> Storyboard -> Code-to-Video -> Voice/Captions -> Render -> Thumbnail -> C2PA.
- [x] `crates/capstudio-notify` — User delivery & approval adapters (Telegram Bot API preview + approve/reject flow, Discord/Webhook, local desktop/mobile alerts).
- [x] `crates/capstudio-upload-youtube` — Official YouTube Data API v3 resumable uploader with `containsSyntheticMedia` compliance and thumbnail/caption upload.
- [x] `crates/capstudio-upload-social` — Official Instagram Reels, Facebook Reels, TikTok (`is_aigc`), X, and LinkedIn publishing adapters with platform validators.
- [x] `crates/capstudio-c2pa` — C2PA 2.4/2.5 `c2pa.hash.bmff.v3` content credentials signer & verifier.
- [x] `crates/capstudio-packaging` — Portable `.capstudio` archive packager & downloadable Ultra-HD Emoji Pack installer (`pack.json`, SHA-256 + `typed-path` Zip-Slip guard).
- [x] `apps/capstudio_app/lib/features/autopilot` — Autonomous Creator Dashboard (Topics, Autopilot queue, Telegram/Social connectors, 1-click approve/publish).
- [x] `apps/capstudio_app/lib/features/code_studio` — Live Code-to-Video editor & visual preview with instant scrub and AI code-edit undo.
- [x] `crates/capstudio-templates` — Data-driven Pro Creator Template Engine (Evidence Wall, Guided Explainer, Talking Head Canvas, Giant Words Behind Subject, Paste-a-Link Promo, and **Captiono-style live sound-synced kinetic caption presets** with per-char/per-word SFX).
- [x] `crates/capstudio-render-3d` — Blender-free 3D camera rig (`flyTo` parabolic zoom), CSG cutaway/stencil clipping, and roundfolk/stickman animation nodes.
- [x] `.github/workflows/` — 6-Platform CI/CD, Android 16 KB / API 36 compliance, Apple `PrivacyInfo.xcprivacy`, Windows ARM64, and Web OPFS COOP/COEP release gates.

## Milestone 5 — Real Production Engine, Live FFI, Old CapStudio Feature Parity & Assets (Complete)
- [x] `crates/capstudio-bridge` + `apps/capstudio_app` — Live compiled Rust↔Flutter C-ABI/`dart:ffi` bridge wiring Flutter screens directly to Rust `TimelineEngine`, `Storage`, `Diagnostics`, and `ProviderRegistry` (zero mock Dart-only state).
- [x] `crates/capstudio-render` + `crates/capstudio-container` — Real `wgpu` GPU compositor pass (with headless software fallback for CI) and real MP4/fMP4 video+audio mux/demux pipeline (`shiguredo_mp4` + Zero-GPL codec hooks) to open, scrub, and export real `.mp4` files.
- [x] `crates/capstudio-ai-provider` + `crates/capstudio-mcp` + `crates/capstudio-trends` + `crates/capstudio-notify` — Real HTTP transport (`Apache-2.0`/`MIT` rustls) for live OpenRouter/Ollama inference, live RSS/Atom fetch, and live Telegram/YouTube/Social delivery with SSRF & redaction guards (`capstudio-mcp` live loopback HTTP/1.1 JSON-RPC 2.0 16-tool server completed and TCP E2E verified).
- [x] `crates/capstudio-ai-offline` — Real on-device Whisper STT WAV adapter, RMS/ZCR VAD silence removal, FFT speaker diarization, and `.srt`/`.vtt`/`.ass` subtitle importer/exporter (parity with legacy `whisper` & `srt_importer`).
- [x] `apps/capstudio_app/assets/` — Zero-GPL (`Apache-2.0`/`MIT`/`OFL`/`CC0`) asset port & manifest healer: 153-language CLDR split emoji database, offline font catalog, 54 studio SFX files, studio styles, and custom stickers with SHA-256 verification.
- [x] `apps/capstudio_app/lib/features/editor/` — Full Editor Studio UI: live preview canvas, `CaptionOverlay`, `EmojiMotionAnimator`, word CRUD + Auto-SFX bar, and adaptive `120x240`–`4K` zero-overflow layout.
- [x] `apps/capstudio_app/lib/features/editor/caption_styles/` — 120 Kinetic Caption Styles registry across 10 creator categories, searchable gallery, and Style Customizer.
- [x] `apps/capstudio_app/lib/features/editor/word_panel/` — Word-level CRUD caption editor, transcription quality cards, Auto-Fill Sounds bar, AI Custom Emoji dialog, and multilingual YouTube Chapter Generator.
- [x] `apps/capstudio_app/lib/features/editor_panels/` — Multi-track B-Roll panel, Stock Media picker, Transitions (12) & Camera Zoom (8) galleries, Hook Title panel, and WGSL/Color Effects panel.
- [x] `apps/capstudio_app/lib/features/exporter/` — Full-window Export Project Studio with Audio Mastering/Ducking card, Auto-Reframe (`16:9`/`9:16`/`1:1`/`4:5`), Subtitle export (`.srt`/`.vtt`/`.ass` + burn-in), `.capstudio` bundle import/export, and Batch Export queue sheet.
- [x] `apps/capstudio_app/lib/features/dashboard/` + `tools/` — 16-tool Viral Creator Content Tools catalog & interactive deterministic runner (`content_tools_catalog.dart`, `content_tools_screen.dart`).
- [x] `apps/capstudio_app/lib/l10n/` — 12-language UI localization (`en`, `ar`, `de`, `es`, `fr`, `hi`, `ja`, `ko`, `pt`, `ru`, `tr`, `zh`) with 100% key parity, Arabic RTL detection, and 6 WCAG-AA curated theme palettes.
- [x] `apps/capstudio_app/lib/features/studio_manager/` — Onboarding & asset recovery checklist, downloadable Emoji (5 UHD `emoji-pack-v1.0`) / Whisper / SFX Pack Manager with SHA-256 verification, `.vskill` plugin manager UI with Ed25519 + capability gates, and timestamped project collaboration comments.
- [x] `windows/` + `macos/` + `linux/` + `android/` + `ios/` + `web/` — 6-platform native runners & store readiness (Android MediaStore Scoped Storage, Apple PhotoKit + `PrivacyInfo.xcprivacy`, Web COOP/COEP WASM, Windows MSIX/InnoSetup, Linux `.deb`/AppImage, macOS DMG).

## Milestone 6 — Pro Studio Liquid Glass Parity, Real Hardware GPU/Codecs & Live Media Pipeline (Complete)
- [x] `apps/capstudio_app/lib/features/studio/` + `core/theme/studio_glass.dart` — Apple macOS Liquid Glass Wave 1: real `BackdropFilter` frosted panels, 1px specular refraction borders, elevated pill `StudioSegmentedControl`, 60fps `Ticker` live karaoke + emoji bounce preview stage, 4 aspect ratios (`9:16`/`16:9`/`1:1`/`4:5`), vertical drag caption repositioning, and `1x–4x` zoomable scrub timeline with waveform bars & Split/Delete wired to FFI.
- [x] `crates/capstudio-bridge/src/ffi_media.rs` + `crates/capstudio-container/src/probe.rs` — Live C-ABI `capstudio_export_sample_mp4_json` & `capstudio_probe_mp4_json` wiring `capstudio-render::compositor` (BT.709 `YUV420p`) and `shiguredo_mp4` AV1+Opus mux/probe with null/path-traversal guards and real E2E temp-dir MP4 roundtrip tests.
- [x] `apps/capstudio_app/lib/core/theme/` + `lib/main.dart` — Wire all 6 WCAG-AA `StudioPalettes` into `ThemeExtension<StudioGlassTheme>` with live Light/Dark & `Reduce Transparency` fallback, remove decorative fake window traffic-light dots, and ship adaptive native macOS-style `StudioTopBar` (`studio_top_bar.dart`).
- [x] `apps/capstudio_app/lib/features/studio/caption_style_cards.dart` — Replace the 12-preset shell stub with live `CaptionStyleRegistry.all` (all 120 styles across 10 categories) + integrated `Presets | Customize` panel synced directly to `EditorStudioController`.
- [x] `apps/capstudio_app/lib/features/studio/pro_studio_shell.dart` + `pro_studio_stage.dart` — Add resizable draggable sidebar/timeline splitters, 5-platform `SafeZonePlatform` silhouettes (`TikTok`/`Reels`/`Shorts`/`SMPTE`), magnetic center snap guides, and desktop keyboard shortcut engine (`Space`, `J/K/L`, `←/→`, `Cmd/Ctrl+Z/Y`, `Shift+Z`, `?` overlay).
- [x] `crates/capstudio-audio` — Real Zero-GPL audio decoding (`symphonia 0.6.1` WAV/MP3/FLAC/AAC/MP4), 16 kHz mono / 48 kHz stereo resampling (`rubato`), and multi-resolution waveform peak extraction (`min`/`max`/`rms`) for timeline rendering.
- [x] `crates/capstudio-container` — Streaming `Read+Seek`/`Write+Seek` MP4 I/O (zero full-file RAM buffering for 128 MiB budget), H.264 (`avc1`/`avcC`) + AAC (`mp4a`/`esds`) + real `av1C` Sequence Header OBU support, and real Zero-GPL video/audio codec hooks (`openh264`/`rusty_h264`, `rav1e`, `rusty-opus`).
- [x] `crates/capstudio-render` — Real `wgpu 31` headless GPU compositor & textured video layers (`LayerSource::RgbaTexture`), TV-range BT.709 YUV420p WGSL compute pass, and `capstudio-shaders` integration with `<= 1` parity against CPU oracle.
- [x] `crates/capstudio-bridge` — Media preview pixel-buffer C-ABI (`capstudio_render_frame_rgba`), waveform peaks JSON FFI, async background export job (`start`/`poll`/`cancel`), and zero-copy Flutter `SurfaceProducer` / external GPU texture lifecycle hooks.
- [x] `crates/capstudio-ai-offline` — Pure-Rust neural VAD (`earshot 2.0.0`, Apache-2.0/MIT) on arbitrary audio inputs + feature-gated `ort` (`2.0.0-rc.14` `load-dynamic`) ONNX session backing for real on-device Whisper STT word-timestamp emission.

## Milestone 7 — 6-Platform Hardware Codecs, Pro Multi-Track NLE & On-Device AI (<128 MiB) (Complete)
- [x] `crates/capstudio-container/src/hw_codec/` — Define Zero-GPL `HardwareVideoDecoder` / `HardwareVideoEncoder` traits with `RationalTime` PTS/DTS framing and Annex-B/AVCC (`avcC`), HEVC (`hvcC`), and AV1 (`av1C`) packet adapters over `shiguredo_mp4`; verify with synthetic bitstream roundtrip & negative malformed-NAL tests.
- [x] `crates/capstudio-container/src/hw_codec/apple_vt.rs` + `android_mc.rs` — Implement macOS/iOS `VideoToolbox` (`objc2-video-toolbox 0.3.2`, `objc2-core-media 0.3.2`, `objc2-core-video 0.3.2`) and Android NDK `AMediaCodec` (`ndk 0.9.0`, `ndk-sys 0.6.0`) behind `cfg` feature gates with `CVPixelBuffer`/`AHardwareBuffer` metadata handoff.
- [x] `crates/capstudio-container/src/hw_codec/win_mf.rs` + `linux_vaapi.rs` + `web_codecs.rs` — Implement Windows `Media Foundation` (`windows 0.101.0`), Linux `VA-API` (`cros-libva 0.0.13`, `BSD-3-Clause`), and Web `WebCodecs` (`web-sys 0.3.107`) hardware codec backends with automatic software fallback and Zero-GPL `deny.toml` compliance.
- [x] `crates/capstudio-timeline/src/keyframes.rs` + `crates/capstudio-api` — Add multi-track `KeyframeTrack` evaluation using `kurbo 0.13.1` cubic Bézier curves and pure-Rust O(1) analytical damped-spring physics on transform, opacity, and caption properties wired to atomic `TimelineCommand` Undo/Redo.
- [x] `crates/capstudio-shaders/src/transitions.rs` + `crates/capstudio-render` — Implement 4 linear-light WGSL GPU transitions (`crossfade`, `directional_wipe`, `zoom_blur`, `whip_pan`) on `wgpu 31` + `naga 31` with CPU oracle parity (`<= 1` LSB) and static WGSL validation tests.
- [x] `crates/capstudio-shaders/src/cube_lut.rs` + `crates/capstudio-render` — Implement zero-dependency Adobe `.cube` 1.0 3D LUT parser (`LUT_3D_SIZE` clamped `2..=65`) and WGSL `texture_3d<f32>` hardware-trilinear color grading pass with intensity blend and `<= 287 KiB` VRAM budget.
- [x] `crates/capstudio-audio/src/mastering.rs` — Implement 2-pass EBU R128 loudness normalizer (`ebur128 0.1.11`, targeting `-14`/`-16`/`-23 LUFS` and `-1.0 dBTP` via pure-Rust 5 ms lookahead true-peak limiter) plus sidechain RMS BGM auto-ducking with voice-band biquad carve.
- [x] `crates/capstudio-ai-offline/src/stt_onnx.rs` + `diarization.rs` — Extend `ort` (`load-dynamic`) with strict single-session sequential lifecycle (`<128 MiB` mobile RAM cap) supporting MIT-licensed Moonshine Tiny ONNX, Whisper-tiny/base INT8 ONNX, desktop-gated Whisper-large-v3-turbo Q4 ONNX, and Apache-2.0 WeSpeaker `voxceleb_resnet34_LM` INT8 256-dim cosine AHC speaker diarization with SHA-256 manifest enforcement.
- [x] `crates/capstudio-ai-offline/src/vision_onnx.rs` + `crates/capstudio-render` — Integrate Apache-2.0 MediaPipe Face (BlazeFace) ONNX, MoveNet Lightning ONNX, and MediaPipe Selfie Segmentation ONNX with Kalman/One-Euro temporal smoothing for 9:16 smart auto-reframe and 60fps portrait background matting.
- [x] `apps/capstudio_app/lib/features/studio/` + `crates/capstudio-bridge` — Wire Keyframe Curve Editor (Bézier/Spring handles), 3D `.cube` LUT picker, GPU Transition inspector, EBU R128 Loudness/Auto-Ducking meters, and 9:16 Auto-Reframe overlay to Rust FFI inside Apple Liquid Glass panels.

## Milestone 8 — Collaboration, Pro NLE Interchange, Sandboxed `.vskill` Plugins & Automated QA Gates (Complete)
- [x] **M8.1 — Offline-First CRDT Collaborative Timeline Core (`crates/capstudio-collab`, `crates/capstudio-api`)**: Integrate `loro = "1.16.2"` (`MIT`) behind owned FRB-safe handles modeling tracks, clips, nested compound clips (`LoroTree`), markers, and keyframes; implement delta export/import, conflict-free concurrent clip moves, and version snapshots.
- [x] **M8.2 — Exact Rational Timecode & OpenTimelineIO (`.otio`) Interchange (`crates/capstudio-interchange`)**: Implement pure-Rust rational timebase arithmetic (`30000/1001`, `24000/1001`, `60000/1001`, integer rates), SMPTE ST 12-1 Drop-Frame (`;`) / Non-Drop-Frame (`:`) conversion, and bidirectional `.otio` JSON serialization (`Timeline.1`, `Stack.1`, `Track.1`, `Clip.2`, `Transition.1`, `Marker.2`, namespaced `capstudio` metadata).
- [x] **M8.3 — FCPXML 1.11 / DaVinci Resolve Conform Exporter & Importer (`crates/capstudio-interchange`)**: Implement pure-Rust FCPXML 1.11 XML & `.fcpxmld` bundle generation/parsing using `quick-xml = "0.39.2"` (`MIT`) supporting `<resources>`, `<spine>`, positive/negative `lane` overlays, compound `<ref-clip>`, `<marker>`/`<chapter-marker>`, and explicit `<audio role="dialogue|music|effects">` stems.
- [x] **M8.4 — 6-Platform Sandboxed `.vskill` WebAssembly Plugin Runtime (`crates/capstudio-plugin-wasm`, `apps/capstudio_app`)**: Embed `wasmi = "2.0.5"` (`Apache-2.0 OR MIT`) with zero-JIT execution across Android, iOS, macOS, Windows, Linux, and Web (`wasm32`); enforce SHA-256 manifest verification, deterministic fuel metering, `ResourceLimiter` linear-memory cap (`64 MiB`), and deny-by-default zero-network/zero-FS host ABI.
- [x] **M8.5 — Reference `.vskill` Plugin SDK & Flutter Plugin Manager UI (`crates/capstudio-plugin-sdk`, `apps/capstudio_app`)**: Publish a `no_std`-compatible guest ABI crate for building `.vskill` plugins and add a Flutter Plugin Manager screen showing SHA-256 verification status, capability badges, and fuel/memory telemetry.
- [x] **M8.6 — Perceptual Visual Regression CI Gate (`crates/capstudio-qa`, `.github/workflows/qa-gates.yml`)**: Build a headless golden-frame regression runner using `ssimulacra2 = "0.5.1"` (`BSD-2-Clause`) for WGSL transitions/3D LUT/codec outputs and `image-compare = "0.5.0"` (`MIT`) `rgba_hybrid_compare` for alpha-composited captions and UHD emoji overlays.
- [x] **M8.7 — Synthetic Flash + 1 kHz Beep ITU-R BT.1359 A/V Sync & `dhat` Heap-Leak CI Gates (`crates/capstudio-qa`, `.github/workflows/qa-gates.yml`)**: Add pure-Rust synthetic 5-pulse flash + 1 kHz Hann-windowed beep generator & cross-correlation demux analyzer asserting `max(|t_audio - t_video|) < 15.0 ms` and 10 s drift `<= ±2.0 ms`, plus feature-gated `dhat = "0.3.3"` (`Apache-2.0 OR MIT`) heap-leak assertions (`curr_blocks == 0`).

## Milestone 9 — Real End-to-End FFI Wiring, File/Media I/O, SQLite Persistence & Linux UI Polish (In Progress)
- [x] **M9.1 — Linux Desktop UI Polish & Emoji Font Fallback (`apps/capstudio_app/linux/`, `lib/features/studio/`, `lib/core/theme/`)**: Fix default GTK window size (`1200x760`) & adaptive `StudioTopBar` so `Export` never clips on `1280x800`, configure Linux Emoji font fallback to eliminate `☒` tofu boxes, and fix WCAG-AA contrast on selected amber cards in Editor Studio.
- [x] **M9.2 — Complete 25+ Symbol Rust↔Flutter FFI Bridge (`apps/capstudio_app/lib/core/ffi/`)**: Bind all exported `capstudio-bridge` C-ABI symbols (engine, media probe/export, RGBA preview frame, waveform peaks, async export jobs, pro NLE, surface lifecycle) into a typed `CapStudioNativeBridge` & `CapStudioEngineService` with live FFI integration tests.
- [x] **M9.3 — Rust SQLite WAL Project Storage & Subtitle/STT C-ABI Exports (`crates/capstudio-bridge/`)**: Expose real SQLite WAL project CRUD (`save`/`load`/`list`/`delete`) via `capstudio-storage` and real `.srt`/`.vtt`/`.ass` + Whisper/VAD exports via `capstudio-ai-offline` with positive + negative Rust tests.
- [x] **M9.4 — Deep Parity & Zero-Copy Architecture Research (`docs/RESEARCH_PARITY_AND_ARCHITECTURE.md`)**: Complete read-only 1-to-1 parity audit against `/home/spark/CapStudio-retired` plus 2026 zero-copy `SurfaceProducer`/`FlTextureRegistrar` & on-device Moonshine/Whisper STT architecture research for Milestone 10.
- [x] **M9.5 — Live Preview Canvas Wired to Rust `capstudio_render_frame_rgba` (`apps/capstudio_app/lib/features/studio/`)**: Replace simulated Flutter preview stage with live RGBA frame rendering from Rust `capstudio-render` + real waveform peaks from `capstudio-audio` FFI.
- [x] **M9.6 — Real File/Media Picker & Disk Import (`apps/capstudio_app/lib/features/studio/`)**: Wire real cross-platform file selection & local path resolution (`file_picker` / `path_provider` or native dialog) to import actual MP4/MOV/WAV/MP3 files into Rust `capstudio_probe_mp4_json` and `capstudio_extract_waveform_peaks_json`.
- [x] **M9.7 — Real Disk Export Pipeline in `ExportProjectStudio` (`apps/capstudio_app/lib/features/exporter/`)**: Wire Export Studio & Batch Export UI directly to `capstudio_export_job_start`/`poll`/`cancel` and real `.srt`/`.vtt`/`.ass` disk writers with live progress & cancel support.
- [x] **M9.8 — SQLite WAL Persistence in `StudioHomeDashboard` & `EditorStudioController` (`apps/capstudio_app/lib/features/`)**: Replace ephemeral in-memory project list with live Rust SQLite WAL storage (`capstudio_project_save_json`/`load`/`list`/`delete`) surviving app restarts.
- [ ] **M9.9 — Live Linux Desktop Re-Build & Visual Screenshot Regression Verification**: Re-compile real `libcapstudio_bridge.so` + `flutter build linux --debug`, run live under `Xvfb :99`, capture all 5 screens, and verify zero clipping, zero tofu boxes, and WCAG-AA contrast.
- [ ] **M9.10 — 6-Platform GitHub Actions Live Push & Artifact Verification**: Once user confirms temp GitHub repo remote, push consolidated commit and verify all 6 platform builds (`Linux`, `Windows`, `macOS`, `Android`, `iOS`, `Web`) pass green on GitHub Actions.
