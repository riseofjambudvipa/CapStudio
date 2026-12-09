# 📚 CapStudio Master Documentation Library (`v1.3.1`)

Welcome to the official engineering, architecture, localization, audio, security, and user documentation suite for **CapStudio — 100% Offline AI Caption Studio & Video Editor**.

## 🗂️ Complete Documentation Directory (19 Guides)

### 1. Core System Architecture (`docs/ARCHITECTURE/`)
1. [**System Architecture & 6-Platform Engine**](ARCHITECTURE/SYSTEM_ARCHITECTURE.md) — End-to-end overview of `lib/core/`, `lib/features/`, Riverpod state mixins, and native bridges (C++ FFI, Android JNI, iOS Swift, Web WASM).
2. [**Database, Schemas & `.capstudio` Project Bundles**](ARCHITECTURE/DATABASE_AND_BUNDLES.md) — Isar NoSQL database schemas (`Project`, `WordSchema`, `VideoSegmentSchema`), Web IndexedDB persistence, and portable `.capstudio` archives.
3. [**FFmpeg Export Engine, ASS Filtergraphs & GPU Hardware Acceleration**](ARCHITECTURE/FFMPEG_EXPORT_AND_GPU_PIPELINE.md) — Full-window `ExportProjectStudioScreen`, hardware GPU encoders (`NVENC`, `VideoToolbox`, `AMF`, `QSV`, `MediaCodec`), and `.ass` vector subtitle rendering.
4. [**Whisper Speech-to-Text (STT) & Voice Activity Detection (VAD)**](ARCHITECTURE/WHISPER_STT_AND_VAD_ENGINE.md) — On-device `whisper.cpp` inference, AVX2/No-AVX/ARM64 binary selection, VAD silence gating, and inline Captions STT Studio.

### 2. Emoji Engine, 153 CLDR Languages & Typography (`docs/EMOJI_AND_LOCALIZATION/`)
5. [**153-Language Emoji Architecture (`emoji_base.json` & `assets/emojis/langs/`)**](EMOJI_AND_LOCALIZATION/EMOJI_153_LANGUAGES_ARCHITECTURE.md) — Deep dive into `emoji_base.json` (4,498 emojis), `locales_manifest.json` (153 CLDR locales), parent locale inheritance, `EmojiService`, `AssetManifest`, and `EmojiPickerDialog`.
6. [**UI Localization (12 Languages) & Offline Typography Guide (`232` Families)**](EMOJI_AND_LOCALIZATION/UI_LOCALIZATION_AND_FONTS_GUIDE.md) — ARB localization parity (`app_*.arb`), `FontService` script detection, and bundled offline designer, studio, & multi-script fonts.

### 3. Audio DSP & Studio SFX (`docs/AUDIO_AND_SFX/`)
7. [**Audio DSP, Mastering & Studio SFX Library (`44` WAV + `9` MP3)**](AUDIO_AND_SFX/AUDIO_DSP_AND_44_SFX_LIBRARY.md) — Polyphonic `AudioService`, procedural WAV synthesis (`AudioSynthesizer`), studio MP3 triggers, `SfxMappingUtils`, Studio Sound denoising, and BGM sidechain ducking.

### 4. Creator Studio, Styles & AI Workflows (`docs/CREATOR_STUDIO/`)
8. [**AI Tools, Magic Clips, Faceless Videos & Viral Workflows**](CREATOR_STUDIO/AI_TOOLS_AND_VIRAL_WORKFLOWS.md) — Magic Clips, Faceless Video Creator, Talking Avatar Studio, Localize Video, Hook Title Studio, B-Roll & Camera Zoom overlay engine, and 16 Content Tools.
9. [**Styles Panel, 120 Kinetic Presets, Brand Kits & Plugins**](CREATOR_STUDIO/STYLES_PRESETS_AND_PLUGINS.md) — Transparent searchable `StylePanel` (`120` native templates, `StyleCardPreview`), `StyleCustomizerView`, `CustomThemeStudioView`, Brand Kits, `.cappreset` sharing, and `.capplugin` extensions.

### 5. AI Agent & MCP Protocol (`docs/AI_AGENT_ARCHITECTURE/`)
10. [**AI Agent & Creator Intelligence Overview**](AI_AGENT_ARCHITECTURE/OVERVIEW.md)
11. [**Creator-Facing Video AI Features**](AI_AGENT_ARCHITECTURE/CREATOR_AI_FEATURES.md)
12. [**Model Context Protocol (MCP) Server Specification**](AI_AGENT_ARCHITECTURE/MCP_SERVER_SPECIFICATION.md)
13. [**Self-Improving Autonomous Developer Agent**](AI_AGENT_ARCHITECTURE/SELF_IMPROVING_DEV_AGENT.md)
14. [**WebAssembly (Wasm) & Cross-Platform Build Guide**](AI_AGENT_ARCHITECTURE/WASM_AND_CROSS_PLATFORM_GUIDE.md)

### 6. Security, Audit, Packaging & Sustainability
15. [**Security & Privacy Architecture**](SECURITY_AND_PRIVACY/SECURITY_ARCHITECTURE.md) — Zero-telemetry guarantee, MCP API-key & CORS hardening, Zip Slip/Bomb protection, SHA-256 fail-closed verification, and PII scrubbing.
16. [**Testing, Static Analysis & Multi-Platform CI/CD Guide**](DEVELOPMENT/TESTING_AND_CI_CD_GUIDE.md) — Running `flutter analyze`, `flutter test`, mock fixtures, and GitHub Actions workflows.
17. [**Master Architectural Audit & Defect Register (`#001–#3600`)**](AUDIT/audit.md)
18. [**Installation & Code Signing Guide (All 6 Platforms)**](STORE/INSTALLATION_AND_SIGNING_GUIDE.md)
19. [**Open-Source Sustainability & Distribution Strategy**](Monetization/MONETIZATION.md)
