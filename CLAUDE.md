# ABSOLUTE GIT & CONTRIBUTOR RULES: READ FIRST
*(Master unified guideline and specification for all AI agents, Claude Code, Gemini, Antigravity, and human contributors)*

## 1. Commit Attribution & Author Identity
- Every git commit MUST be authored by:
  ```bash
  --author="riseofjambudvipa <riseofjambudvipa@gmail.com>"
  ```
- NEVER use generic bot names, AI assistant signatures, co-authored-by trailers, or default runner names.
- Never add robot emojis (`🤖`), "Generated with AI", or similar trailers in commit messages or pull requests.

## 2. Multi-Branch Push Rule
- CapStudio maintains synchronized development branches (`master` and `main`).
- Whenever pushing changes, ALWAYS push to both `master` and `main` in one sequential pipeline:
  ```powershell
  git push origin master; git push origin master:main
  ```
- Do NOT push temporary or dummy release tags (like `test`). Release tags are only created for official releases (e.g. `v1.1.0` or `stable`).
- In Windows PowerShell environments, use `;` to sequence commands. Do NOT use `&&` (which is unsupported in Windows PowerShell 5.1).

## 3. Strict Open Source License: GNU GPL v3.0 (GPL-3.0-only)
- CapStudio is strictly licensed under the **GNU General Public License v3.0 (`GPL-3.0-only`)**.
- It is **NOT MIT**, Apache-2.0, or BSD.
- Any new file, metadata, AppStream specification, package descriptor (`pubspec.yaml`, `debian/control`, `com.capstudio.app.metainfo.xml`), Inno Setup script (`third_party/scripts/capstudio_setup.iss`), or MSIX manifest must state `GPL-3.0-only` (or `GPL-3.0+` where applicable). AppStream metadata license uses `CC0-1.0`.
- Never rebrand or strip copyright headers. Any derivative works must remain fully free and open source under GPL-3.0.

## 4. Mandatory Documentation & Skills Synchronization (Zero Doc Drift)
- Whenever an AI agent or contributor modifies source code or workflows, you **MUST** immediately synchronize all corresponding documentation, agent skills, and READMEs in the same commit:
  - **Database schemas, models, or state mixins**: Update `.agents/skills/capstudio-architecture/SKILL.md` and `AGENTS.md`.
  - **Caption rendering, animations, or styling**: Update `.agents/skills/caption-engine/SKILL.md`.
  - **FFmpeg filters, video probes, or encoding**: Update `.agents/skills/ffmpeg-pipeline/SKILL.md`.
  - **Whisper STT, models, or FFI bindings**: Update `.agents/skills/whisper-stt/SKILL.md`.
  - **Packaging scripts, CI workflows, or installers**: Update `.agents/skills/multi-platform-ci/SKILL.md`, `.agents/skills/script-automation/SKILL.md`, `third_party/scripts/README.md`, and `README.md`.
  - **User-facing features, palettes, or platforms**: Update `README.md` and `CHANGELOG.md`.
- **Absolute Ban on Fictional or Aspirational Claims**:
  - NEVER document a file, feature, flag, or API as existing if it is not yet implemented on disk in `lib/`, `test/`, or scripts.
  - If drafting an architectural proposal or specification, it MUST be placed under `docs/` and prominently flagged with `> [!NOTE] [PLANNED / SPECIFICATION ONLY]`.
  - Avoid hardcoding static, brittle test numbers in scripts or documentation; use dynamic references to the automated test suite (`flutter test`) to prevent doc drift as tests expand.
  - Never invent or cite fake SDK versions (e.g., Flutter 99.0.0) or fake dependencies.
  - Keep font counts and palette counts exactly aligned with verified ground truth.

---

# CapStudio Master AI Instruction Manual & Architectural Reference

CapStudio is a completely offline, local-first AI caption studio and video subtitle editor built with Flutter and Dart. It runs natively across **Windows, macOS, Linux, Android, iOS, and Web (WASM)**.

## Core Pillars
1. **100% Offline & Private**: Speech-to-text inference runs locally via `whisper.cpp` (C++ FFI on desktop/mobile, Transformers.js WASM on Web). No user audio or video leaves the machine. No telemetry or cloud dependency.
2. **Deterministic Video Pipeline**: High-performance video rendering, audio extraction, hardware encoding (NVENC, VAAPI, VideoToolbox, QSV, AMF), and subtitle burning powered by static `FFmpeg` (`9.0.2` CI default).
3. **Reactive Local Storage**: Embedded NoSQL database using `Isar Community 3.3.2` with project versioning, undo/redo stacks, and schema migration.
4. **Professional Caption Engine**: Frame-accurate word-level timestamps, 120 native animated templates (`caption_styles/`), custom TTF/OTF font loading (`232` declared font families), live `CameraZoomCue` motion, and Noto/APNG animated emojis.
5. **Multi-Platform Consistency**: Single codebase built on **Flutter `3.44.0`** and **Dart `3.12.0`** targeting 6 platforms with desktop window management, mobile orientation handling, and WASM web workers.

---

## Core Development & Workflow Commands
- `flutter analyze`: Static analysis. Must pass with **zero warnings and zero errors**.
- `flutter test [path/to/test.dart]`: Run targeted unit or widget test for the modified component (fast, iterative verification).
- `flutter test`: Run full automated test suite (required for core architectural changes or final pre-release validation; see Smart Testing Protocol).
- `flutter run -d windows` / `macos` / `linux`: Launch native desktop development environment.
- `flutter run -d chrome`: Launch Web development build with CanvasKit/WASM rendering.
- `dart run build_runner build --delete-conflicting-outputs`: (Warning: overwrites hand-patched 64-bit web literals in `word.g.dart` and `project.g.dart`; do not run routinely).

---

## Repository Structure

```
CapStudio/
├── .agents/                                  # Agent workflows and specialized runbooks
│   └── skills/                               # Deep technical domain skills
│       ├── capstudio-architecture/           # Core patterns, Isar DB, initialization, themes
│       │   └── SKILL.md
│       ├── caption-engine/                   # ASS generator, animations, word timing, styles
│       │   └── SKILL.md
│       ├── ffmpeg-pipeline/                  # Probing, burning, hardware encoding, extraction
│       │   └── SKILL.md
│       ├── multi-platform-ci/                # Packaging, installers, GitHub Actions matrix
│       │   └── SKILL.md
│       ├── script-automation/                # Automation suite, dynamic path rules & script index
│       │   └── SKILL.md
│       └── whisper-stt/                      # FFI bindings, models, VAD, diarization, WASM
│           └── SKILL.md
├── .github/
│   └── workflows/
│       └── build.yml                         # Multi-platform CI/CD build & release matrix
├── android/                                  # Android native shell (AGP 8.8, NDK 28.2, CMake C++17)
├── ios/                                      # iOS native shell (Xcode 16, CocoaPods, whisper.xcframework)
├── macos/                                    # macOS native runner (Universal arm64/x86_64, Runner.xcodeproj)
├── linux/                                    # Linux desktop shell (GTK3, CMake, packaging metadata)
├── windows/                                  # Windows native runner (MSVC C++20, runner.rc, MSIX config)
├── web/                                      # Web frontend (WASM, Transformers.js, Web Workers)
│   ├── index.html                            # Web application entry point
│   ├── isar.wasm                             # WebAssembly build of Isar database
│   ├── whisper_web.js                        # Whisper web worker bridge
│   ├── ffmpeg_web.js                         # In-browser FFmpeg WASM interface
│   └── vendor/                               # Third-party pre-compiled web runtimes
│       ├── transformers.min.js               # Hugging Face Transformers.js client
│       └── ffmpeg-core.wasm                  # Static WebAssembly FFmpeg core
├── assets/                                   # Application assets and pre-bundled resources
│   ├── custom_stickers/                      # Pre-bundled graphic stickers
│   ├── demo/                                 # Demo video and sample project fixtures
│   ├── emojis/                               # 5 emoji packs (OpenMoji, Noto Static/3D, Fluent Static/3D)
│   ├── fonts/                                # Typography registry (232 pubspec font families)
│   │   ├── design/                           # 28 designer caption font files
│   │   ├── emoji/                            # Bundled NotoColorEmoji font
│   │   ├── languages/                        # 25 Google Noto localized language fonts
│   │   └── studio/                           # 206 studio typography font files
│   ├── logo/                                 # Branding assets and application icons
│   ├── models/                               # Pre-packaged whisper models (ggml-tiny.bin)
│   ├── sfx/                                  # 53 SFX assets (44 WAV + 9 MP3) + manifest JSON
│   └── studio_styles/                        # Video shadows & gradient vignette assets
├── third_party/                              # Vendored engines, sidecars, and packaging scripts
│   ├── isar_community/                       # Custom patched local Isar engine
│   ├── whisper.cpp/                          # Vendored whisper.cpp source (submodule)
│   └── scripts/                              # Platform packaging & automation scripts
│       ├── build/                            # Native build helpers (build_whisper_ios.sh, etc.)
│       ├── certificate/                      # Windows MSIX certificate generator
│       ├── emoji/                            # Emoji sprite generation, analysis, and optimization scripts
│       ├── fonts/                            # Font indexing and manifest generation scripts
│       ├── installer_assets/                 # Inno Setup Windows installer wizard branding graphics
│       ├── setup/                            # Local developer environment setup, models & audio synthesis
│       ├── update/                           # Upstream model and binary updater scripts
│       ├── web/                              # Local WASM development server with COOP/COEP headers
│       ├── capstudio_setup.iss               # Inno Setup Windows installer script
│       └── create_deb.sh                     # Debian Linux package builder
├── test/                                     # Comprehensive automated test suite (`flutter test`)
│   ├── helpers/                              # Test fixtures & utilities
│   │   ├── project_fixture.dart              # Mock Project and Word model factories
│   │   └── widget_helpers.dart               # Widget testing wrappers and mock pumps
│   ├── mocks/                                # Shared unit test mocks
│   │   └── mocks.dart                        # mocktail classes for core services
│   └── ...                                   # Automated test suite covering unit, widget, and integration
└── lib/                                      # Flutter & Dart application source
    ├── app/                                  # Application bootstrapping, routing & themes (6 files)
    │   ├── initialization_error_app.dart     # Safe fallback UI when boot sequence encounters fatal errors
    │   ├── locale_provider.dart              # App-wide localization notifier and language switching
    │   ├── routes.dart                       # GoRouter declarative navigation hierarchy
    │   ├── theme.dart                        # Central AppTheme tokens, decorations, and slider styles
    │   ├── theme_palettes.dart               # 6 curated theme palettes and ThemePalette / ThemeType enums
    │   └── theme_provider.dart               # Theme state notifier (Dark / Light / OLED / Palette switching)
    ├── l10n/                                 # Localization generated classes and ARB translation catalogs
    │   ├── app_localizations.dart            # Flutter gen-l10n generated localization delegate
    │   └── ...                               # 12 languages: en, ar, de, es, fr, hi, ja, ko, pt, ru, tr, zh
    ├── core/                                 # Cross-cutting foundational services
    │   ├── assets/                           # Asset packaging, discovery & manifest verification
    │   ├── audio/                            # Audio mastering, waveform extraction & SFX (5 files)
    │   │   ├── audio_mastering_models.dart   # Audio mastering configurations & presets
    │   │   ├── audio_service.dart            # SFX sound effect player and audio pipeline
    │   │   ├── audio_synthesizer.dart        # Procedural tone and audio synthesizer
    │   │   ├── speaker_diarization_service.dart # Multi-speaker segmentation and labeling
    │   │   └── waveform_service.dart         # Audio amplitude extraction and peak caching
    │   ├── brand/                            # Brand kit presets, custom watermarks, logos
    │   ├── collaboration/                    # Local collaborative editing & comment markers
    │   ├── database/                         # Isar database service, schemas & web fallback
    │   │   ├── schemas/                      # Database entity schemas (project.dart, word.dart)
    │   │   ├── isar_service.dart             # Database connection lifecycle, backup & auto-recovery
    │   │   └── web_db_helper.dart            # Web fallback database using IndexedDB
    │   ├── downloader/                       # Robust HTTP downloader with verification (6 files)
    │   │   ├── archive_extractor.dart        # Zip/tar extraction with path traversal safety (Zip slip)
    │   │   ├── binary_download_models.dart   # Download state, release metadata, and progress models
    │   │   ├── binary_downloader_service.dart # Resumable multi-threaded download manager
    │   │   ├── binary_verifier.dart          # SHA-256 integrity verifier and executable probe
    │   │   ├── http_file_downloader.dart     # Chunked HTTP streaming downloader
    │   │   └── manual_install_steps_helper.dart # Platform-specific fallback setup guides
    │   ├── emoji/                            # Twemoji / Noto / APNG animated emoji engine
    │   ├── ffmpeg/                           # FFmpeg binary locator, hardware probe & filter builder
    │   ├── fonts/                            # Dynamic TTF/OTF font registry & loader
    │   ├── initialization/                   # Multi-step boot orchestrator (AppInitializer.boot)
    │   ├── logger/                           # Enterprise-grade logging system (LoggerService)
    │   ├── plugins/                          # Dynamic plugin architecture & lifecycle hooks
    │   ├── project/                          # Project file serialization (.capstudio / .json bundle)
    │   ├── settings/                         # Persistent user preferences & configuration (29 keys)
    │   ├── subtitle/                         # Subtitle parsing (SRT, VTT) and ASS generation
    │   ├── utils/                            # Utility helpers and platform bridges (12 files)
    │   │   ├── app_dirs.dart                 # Centralized path resolution & disk space probe
    │   │   ├── ass_position_utils.dart       # Subtitle positioning & margin calculators
    │   │   ├── color_utils.dart              # Hex, ASS color formatting & opacity conversions
    │   │   ├── executable_validator.dart     # Binary existence and execution permissions check
    │   │   ├── native_helper.dart            # FFI platform library loader & C-string marshaling
    │   │   ├── path_migration_utils.dart     # Legacy workspace path migration helper
    │   │   ├── permission_service.dart       # Storage and microphone permission handling
    │   │   ├── platform_utils.dart           # OS detection (Windows, macOS, Linux, Android, iOS, Web)
    │   │   ├── premium_blur_dialog.dart      # Reusable frosted glass modal dialog helper
    │   │   ├── schema_clones.dart            # Deep cloning utilities for database schemas
    │   │   ├── time_format_utils.dart        # SMPTE timecode and milliseconds formatters
    │   │   └── web_wasm_bridge.dart          # Dart-to-JS WASM messaging interop
    │   ├── video/                            # Video processing, probing & viral tools (18 files)
    │   │   ├── background_music_service.dart # Background audio ducking and loop mixer
    │   │   ├── chapter_models.dart           # Video chapter models and YouTube chapter list utilities
    │   │   ├── retention_progress_bar_service.dart # Social media retention bar burning
    │   │   ├── silence_detector.dart         # Video silence detection for jump cuts
    │   │   ├── video_probe.dart              # FFprobe metadata extractor (codecs, FPS, dimensions)
    │   │   ├── video_proxy_service.dart      # Fast low-res editing proxy generation
    │   │   ├── video_relink_service.dart     # Missing media relinking and resolution
    │   │   ├── viral_hook_detector.dart      # Viral hook extractor and smart clip trimmer
    │   │   └── ...                           # Aspect ratio reframe, thumbnail extraction, etc.
    │   ├── widgets/                          # Reusable core design system widgets
    │   │   ├── app_section_header.dart       # Consistent titled section header with action slots
    │   │   ├── app_snackbar.dart             # Styled non-intrusive notifications
    │   │   ├── glass_container.dart          # High-performance frosted glassmorphism container
    │   │   └── whisper_threads_slider.dart   # CPU thread allocation slider widget
    │   └── whisper/                          # Whisper STT orchestrator, FFI bindings & model catalog
    └── features/                             # Feature modules (Clean Architecture)
        ├── dashboard/                        # Project library, import dialog, disk space banners
        ├── editor/                           # Main caption studio
        │   ├── caption_styles/               # 120 native kinetic style templates, painters & renderer
        │   ├── domain/                       # CaptionEngine, style templates, B-roll models
        │   └── presentation/
        │       ├── controllers/              # EditorController + 6 modular mixins
        │       └── widgets/                  # Timeline, video player, caption overlay, panels/
        ├── exporter/                         # Export modal, ASS script generation, FFmpeg filters, progress sheet
        ├── integrations/                     # Local JSON-RPC 2.0 MCP server (127.0.0.1:56214/mcp) & API hub
        ├── onboarding/                       # First-run walkthrough & asset folder recovery
        ├── settings/                         # App settings, language selection, hardware encoder diagnostics
        └── tools/                            # 16 Content Tools catalog & interactive AI/media runner
```

---

## Coding Standards & Architectural Guidelines

### 4.1 State Management: Riverpod Pattern
- CapStudio uses Riverpod 2.6+ (`flutter_riverpod: ^2.5.1`).
- Controllers extend `StateNotifier<T>` or `Notifier<T>`. Never use raw `setState()` for business logic.
- The primary editor state is encapsulated in `EditorController`, structured via 6 modular mixins:
  1. `EditorCoreMixin`: Playhead position, video duration, playback state (playing, paused, scrubbing), active project reference.
  2. `EditorWordOpsMixin`: Subtitle chunk splitting, merging, timing adjustments, inline text edits, emoji binding, and B-roll clip lifecycle (`addBRollClip`, `removeBRollClip`, `updateBRollClip`, `setBRollClips`, `clearAllBRollClips`).
  3. `EditorTrimStyleOpsMixin`: Video in/out trim bounds, global style application, template presets.
  4. `EditorHistoryMixin`: Unlimited undo/redo stack via immutable snapshots.
  5. `EditorProjectOpsMixin`: Auto-saving, project rename, export triggering, bundle serialization.
  6. `EditorCollaborationOpsMixin`: Comment markers, timestamped review notes, and collaborator tags.

### 4.2 Design System: Semantic AppTheme Tokens
**NEVER hardcode raw colors** like `Colors.white`, `Colors.black`, `Colors.grey`, or arbitrary `Color(0xFF...)` in UI widgets. Always use `AppTheme` tokens:

#### Color Tokens
- **Backgrounds**: `AppTheme.background`, `AppTheme.cardBg`, `AppTheme.cardBgElevated`, `AppTheme.surfaceDim`, `AppTheme.hoverBg`
- **Borders & Dividers**: `AppTheme.borderGlass`, `AppTheme.dividerColor`
- **Text**: `AppTheme.primaryText`, `AppTheme.secondaryText`, `AppTheme.mutedText`, `AppTheme.textSubtle`
- **Accents**: `AppTheme.accentPrimary`, `AppTheme.accentSecondary`, `AppTheme.accentTertiary`, `AppTheme.accentQuaternary`, `AppTheme.accentLime`, `AppTheme.onAccentText`
- **Vibrant Status & Highlights**: `AppTheme.accentOrange`, `AppTheme.accentCyan`, `AppTheme.accentPink`, `AppTheme.accentGreen`, `AppTheme.accentRed`, `AppTheme.iconMuted`

#### Spacing Tokens
- `AppTheme.spaceSm` (8.0)
- `AppTheme.spaceMd` (12.0)
- `AppTheme.spaceLg` (16.0)
- `AppTheme.spaceXl` (20.0)
- `AppTheme.space2xl` (24.0)
- `AppTheme.space3xl` (32.0)

#### Radius Tokens
- `AppTheme.radiusSm` (8.0)
- `AppTheme.radiusMd` (12.0)
- `AppTheme.radiusLg` (16.0)
- `AppTheme.radiusXl` (20.0)

#### Helper Methods & Decorations
- `AppTheme.defaultBorder({Color? color, double width = 1.0})`
- `AppTheme.focusedBorder({Color? color, double width = 1.5})`
- `AppTheme.premiumSliderTheme(BuildContext context)`: Styled sliders for timeline and audio scrubbing.
- `AppTheme.glassDecoration({double blur = 20.0, Color? customBg, double? customBorderRadius})`: Consistent frosted glass aesthetic.
- `AppTheme.theme` / `AppTheme.darkTheme`: Root ThemeData generators.
- **Theme State Accessors**: `AppTheme.current`, `AppTheme.activeThemeType`, `AppTheme.activePalette`, `AppTheme.isDark`, `AppTheme.isLight`.

### 4.3 Theme Palettes
The application supports dynamic palette switching via the `ThemePalette` enum:
1. `obsidianAmber`: Dark charcoal with warm Amber & Orange highlights.
2. `neonCyberpunk`: Deep night background with vivid Electric Cyan & Hot Pink accents.
3. `obsidianEmerald`: Matte dark surface with Emerald Green & Fresh Mint highlights.
4. `royalAmethyst`: Deep violet darkness with Purple & Soft Lavender accents.
5. `sunsetSunrise`: Warm dark gradient with Coral & Sunset Rose accents.
6. `midnightSapphire`: Deep navy with Cobalt, Sapphire & Ice Blue accents.

The `ThemeType` enum contains: `cleanLight`, `obsidianAmber`, `neonCyberpunk`, `obsidianEmerald`, `royalAmethyst`, `sunsetSunrise`, `midnightSapphire`.

### 4.4 File System & Path Resolution: AppDirs
Never call `getApplicationSupportDirectory()` or hardcode `%APPDATA%` / `~/.config` directly. Always use `AppDirs` (`lib/core/utils/app_dirs.dart`):
- **Directories**:
  - `AppDirs.support`: Root app support directory (`%APPDATA%\CapStudio\` on Windows, `~/Library/Application Support/CapStudio/` on macOS, `~/.local/share/CapStudio/` on Linux).
  - `AppDirs.logs`: Diagnostic log files (`.../logs/`).
  - `AppDirs.bin`: Platform-specific standalone binaries (`.../bin/`).
  - `AppDirs.models`: Whisper model weights storage (`.../models/`).
  - `AppDirs.assets`: Pre-bundled and downloaded asset packs (`.../assets/`).
  - `AppDirs.fonts`: Custom TTF/OTF and language fonts (`.../fonts/`).
- **Inspection & Hardware Helpers**:
  - `AppDirs.isInitialized`: Verifies if directories are initialized.
  - `AppDirs.init()`: Creates directory tree and sets permissions.
  - `AppDirs.isWindowsVcRuntimeInstalled()`: Verifies MSVC C++ runtime on Windows.
  - `AppDirs.cpuSupportsAvx()`: Probes x86 CPU for AVX / AVX2 instruction sets.
  - `AppDirs.isAppleSilicon()`: Detects Apple Silicon ARM64 architecture on macOS.
  - `AppDirs.getCpuArchitecture()`: Returns string representation of system arch (x64, arm64, etc.).
  - `AppDirs.getAvailableDiskSpaceMB()`: Returns available storage on the active drive in MB.
  - `AppDirs.hasAvailableSpace({int requiredMB = 500})`: Validates sufficient disk space before transcribing or exporting.
- **Testing Hooks**:
  - `AppDirs.setSupportPathForTesting(String path)`: Overrides support path in tests.
  - `AppDirs.setMockAvailableDiskSpaceMB(int? mb)`: Mocks available storage for testing disk-space warnings.

### 4.5 Database Layer: Isar Community 3.3.2
Database models are defined in `lib/core/database/schemas/`:
- `project.dart`:
  - `Project`: Root entity containing project name, video path, duration, fps, timestamps, and relations.
  - `ProjectConfigSchema`: Video settings, dimensions, export configurations.
  - `StyleConfigSchema`: Subtitle style (font family, font size, primary color, outline, shadow, alignment).
  - `HighlightStyleSchema`: Active karaoke highlight style (colors, animations, scale factor).
  - `SubtitleConfigSchema`: Layout rules, maximum words per line, casing transformations.
  - `VideoSegmentSchema`: Video split cuts, trim markers, and muted intervals.
- `word.dart`:
  - `WordSchema`: Frame-accurate word model (text, startMs, endMs, confidence, speakerId, emoji tag).
  - `EmojiConfigSchema`: Attached animated emoji configuration (pack, emoji code, scale, offset).
- **IsarService Lifecycle**:
  - Automatic database corruption detection with `.bak` auto-recovery.
  - Web fallback via `WebDbHelper` using IndexedDB when running in browser environments.

### 4.6 Logging Standards
All diagnostic and operational logging must go through `LoggerService` (`lib/core/logger/logger_service.dart`):
- **6 Log Levels**: `trace`, `debug`, `info`, `action`, `warning`, `error`.
- **Log Files**: Rotated daily to `logs/capstudio_YYYY-MM-DD.log` and structured `logs/capstudio_YYYY-MM-DD.jsonl`.
- **PII Scrubbing**: `LoggerService.scrubPii()` automatically masks user directory paths and usernames in log outputs.
- **Performance Profiling**:
  - `LoggerService.instance.startTimer(String label)`
  - `LoggerService.instance.stopTimer(String label)`
  - `LoggerService.instance.measure(String label, Future<T> Function() action)`
- **Crash Handling**:
  - `LoggerService.instance.logCrash(dynamic error, StackTrace? stack)`
  - `LoggerService.instance.logFlutterError(FlutterErrorDetails details)`
- **In-Memory Ring Buffer**: Maintains the last 500 log events for instant in-app bug report generation.

### 4.7 Localization
- CapStudio provides native UI translations across **12 languages**:
  - English (`en`), Arabic (`ar`), German (`de`), Spanish (`es`), French (`fr`), Hindi (`hi`), Japanese (`ja`), Korean (`ko`), Portuguese (`pt`), Russian (`ru`), Turkish (`tr`), Chinese (`zh`).
- Configured via `l10n.yaml` in the project root with ARB files in `lib/l10n/`.
- Access translated strings via `AppLocalizations.of(context)!`.
- Dynamic locale switching is managed by `LocaleNotifier` in `lib/app/locale_provider.dart`.

### 4.8 App Initialization Sequence
The application boots deterministically through `AppInitializer.boot()` (`lib/core/initialization/app_initializer.dart`):
1. `WidgetsFlutterBinding.ensureInitialized()`: Initializes Flutter engine bindings.
2. Mobile full-screen mode: Configures immersive system UI on Android/iOS.
3. Single-instance TCP lock: Binds to `127.0.0.1:56213` to prevent duplicate concurrent instances on desktop.
4. `AppDirs.init()` + `PathMigrationUtils.init()`: Resolves directories and performs legacy data migrations.
5. `LoggerService.instance.init()`: Starts logging pipeline, initializes daily rotation and file sinks.
6. `SettingsService.instance.init()`: Loads persistent preferences into memory.
7. `AssetPathService.instance.init()`: Indexes bundled application assets.
8. Pre-packaged whisper model copy: Copies bundled `ggml-tiny.bin` to the local models directory if missing.
9. Linux sandbox detection: Identifies Flatpak/Snap environments to adjust subprocess execution.
10. `FontService.instance.init()`: Registers design, language, and emoji font files.
11. `MediaKit.ensureInitialized()`: Boots libmpv hardware video decoding engine.
12. `IsarService.instance.init()`: Connects to Isar database, executes migrations or auto-recovery.
13. `AudioService` SFX setup: Pre-loads UI sound effects into memory.
14. Temp folder cleanup: Prunes temporary render chunks older than 24 hours.
15. `AssetManifest.load()`: Verifies asset integrity against manifest.
16. Desktop window manager: Configures window frame, sets minimum window dimensions to 860x560, and shows window.

### 4.9 Settings Service Keys
`SettingsService` (`lib/core/settings/settings_service.dart`) manages 25 persistent configuration keys:
1. `whisper_cli_path`: Custom binary path for whisper-cli.
2. `ffmpeg_cli_path`: Custom binary path for FFmpeg.
3. `default_language`: Default transcription language code (e.g., `'en'`, `'auto'`).
4. `use_vad`: Boolean indicating whether Voice Activity Detection is enabled.
5. `vad_threshold`: Numeric sensitivity threshold for Silero VAD (0.0 to 1.0).
6. `output_folder`: Default export folder path.
7. `app_theme`: Current theme mode (`'dark'`, `'light'`, `'system'`).
8. `app_theme_mode`: Detailed theme mode preference string.
9. `app_theme_palette`: Selected accent palette name from `ThemePalette`.
10. `onboarding_complete`: Flag indicating if the user has completed onboarding.
11. `force_no_avx`: Boolean override to force non-AVX whisper binary on older CPUs.
12. `whisper_model_path`: Active Whisper model weights file path.
13. `whisper_model_name`: Human-readable active model name (e.g., `'tiny'`, `'base'`, `'small'`).
14. `db_schema_version`: Database migration tracking integer.
15. `use_gpu_acceleration`: Boolean indicating if hardware video encoding is enabled.
16. `gpu_encoder`: Selected hardware encoder (`'h264_nvenc'`, `'h264_videotoolbox'`, `'h264_vaapi'`, `'h264_qsv'`, `'h264_amf'`).
17. `whisper_threads`: Allocated CPU thread count for transcription inference.
18. `export_threads`: Allocated CPU thread count for FFmpeg rendering.
19. `auto_save_enabled`: Boolean toggle for automatic project state persistence.
20. `always_ask_export_path`: Whether to display file save picker on every export.
21. `emoji_search_language`: Language code used for keyword-based emoji tagging.
22. `app_log_level`: Current log filter level (`'trace'`, `'debug'`, `'info'`, `'warning'`, `'error'`).
23. `app_ui_language`: Selected application interface language.
24. `auto_apply_emojis`: Whether speech-to-text automatically inserts matching emojis.
25. `auto_apply_sfx`: Whether key transitions automatically attach sound effects.

### 4.10 Coding Anti-Patterns & Critical Pitfalls
1. **No Hardcoded Colors**: Never use `Colors.white`, `Colors.black`, `Colors.grey`, or arbitrary `Color(0xFF...)`. Always use semantic `AppTheme` design tokens (`AppTheme.primaryText`, `AppTheme.secondaryText`, `AppTheme.cardBg`, `AppTheme.accentPrimary`, etc.).
2. **No Direct App Data Invocations**: Never invoke `getApplicationSupportDirectory()` or hardcode `%APPDATA%`, `~/.config`, or `/tmp`. Always use centralized `AppDirs` accessors (`AppDirs.support`, `AppDirs.models`, `AppDirs.bin`, `AppDirs.fonts`, `AppDirs.logs`).
3. **Non-Blocking UI Isolate**: Never execute heavy Isar database transactions, complex filter processing, or raw file I/O on the main UI isolate. Offload intensive work to worker isolates.
4. **Mandatory Native Resource Cleanup**: Always invoke `whisper_free(ctx)` in FFI dispose routines and release native handles to prevent unmanaged memory leaks.
5. **Cooperative Cancellation**: Always wire `WhisperFfiCancellationToken` through native speech-to-text inference invocations so user cancellation is instantaneous and clean.
6. **No Unsupported AppImage Flags**: Never pass `--appimage-extract-and-run` directly to `appimagetool` in CI pipelines; always extract via `./appimagetool --appimage-extract` and execute `/tmp/squashfs-root/AppRun --no-appstream`.
7. **YAML Block Scalar Indentation**: Never place unindented text or raw heredocs inside GitHub Actions `run: |` blocks; all multiline script contents must maintain consistent indentation.
8. **Guarded Platform Calls**: Never invoke `Platform.isAndroid`, `Platform.isIOS`, `Platform.isWindows`, `Platform.isMacOS`, or `Platform.isLinux` without guarding with `!kIsWeb` first (e.g., `!kIsWeb && Platform.isMacOS`). On Flutter Web (WASM / CanvasKit), `dart:io` `Platform` throws `UnsupportedError` and terminates execution.
9. **Safe `orElse` Fallback Pattern**: Never use `orElse: () => list.first` in `.firstWhere()` collection queries. If the list is empty, evaluating `list.first` inside `orElse` throws a `StateError`. Always use `list.firstWhereOrNull(...) ?? list.firstOrNull ?? fallback`.
10. **No Empty Catch Blocks**: Never swallow exceptions with empty `catch (e) {}` blocks. Always log failures using `LoggerService.instance.debug('[ClassName.methodName] failed: $e')` or `warning(...)`.
11. **macOS Process Spawning & Entitlements**: Desktop macOS requires hardened runtime entitlements (`com.apple.security.cs.allow-jit`, `com.apple.security.cs.allow-unsigned-executable-memory`, `disable-library-validation`) and app sandbox disabled (`app-sandbox = false`) in both debug and release configurations. Enabling the macOS App Sandbox blocks `media_kit` (libmpv), `ffprobe`, `ffmpeg`, and `whisper-cli` subprocess spawning.
12. **Authoritative CDN Sources in CI**: CI workflows (`.github/workflows/build.yml`) must ALWAYS fetch third-party tool binaries (FFmpeg, FFprobe, Whisper) from official upstream CDN releases (GyanD, BtbN, ffbinaries, ggml-org/whisper.cpp). Never point download steps to personal repository release tags or mirror URLs.

---

## Testing & Quality Verification

Before declaring any task or PR complete, run the verification pipeline:

1. **Static Analysis**:
   ```bash
   flutter analyze
   ```
   Must pass with **zero warnings and zero errors**.

2. **Automated Unit & Widget Tests (Smart & Tiered Testing Protocol)**:
   CapStudio maintains a comprehensive automated test suite. Running all tests takes considerable time. AI agents and contributors must follow this tiered protocol to eliminate wasteful test execution:

   - **Tier 1 — Documentation, Scripts, Markdown & Asset Edits (SKIP `flutter test`)**:
     - When changes are strictly confined to `docs/`, `.agents/`, `README.md`, `CHANGELOG.md`, `third_party/scripts/`, `assets/`, or project metadata without modifying Dart source code in `lib/` or `test/`:
     - **DO NOT run `flutter test`**. Application logic has not changed, and running the full suite is redundant.
     - Verify with `flutter analyze` or script linters if applicable.

   - **Tier 2 — Targeted Component Testing (Fast Iterative Development)**:
     - When editing Dart code within a specific feature (`lib/features/...`) or foundational service (`lib/core/...`):
     - Run **only the corresponding test file or test folder** for that component:
       ```bash
       # Example: Editing exporter panel or dialogs
       flutter test test/features/editor/presentation/widgets/panels/export_panel_test.dart

       # Example: Editing downloader service
       flutter test test/core/downloader/binary_downloader_service_test.dart

       # Example: Editing waveform or audio mastering
       flutter test test/core/audio/waveform_service_test.dart
       ```
     - Targeted tests complete in seconds, giving immediate, accurate regression feedback.

   - **Tier 3 — Full Test Suite (`flutter test`)**:
     - Run the entire test suite (`flutter test`) **ONLY** under the following conditions:
       1. Core cross-cutting foundational infrastructure was modified (e.g., `lib/core/database/schemas/`, root Riverpod providers, `AppInitializer.boot`).
       2. Shared design tokens or universal utility helpers were modified that affect multiple subsystems.
       3. Performing a final pre-release gate check, or when explicitly requested by the user.

   - **Test Helpers & Fixtures**:
     - `test/helpers/project_fixture.dart`: Provides mock project and word factories.
     - `test/helpers/widget_helpers.dart`: Wraps widgets in testing harnesses with providers and localizations.
     - `test/mocks/mocks.dart`: mocktail classes for all core services.
   - **Expected Log Noise**: Tests validating error handling or security boundaries (Zip slip path traversal prevention, SHA-256 checksum mismatches, process failure recovery) intentionally emit `ERROR` or `WARN` log statements. These are expected when asserted inside tests.

3. **CI Pipeline `--no-pub` Rule**:
   - In `.github/workflows/build.yml`, build steps use `--no-pub` because an explicit `flutter pub get` step runs beforehand. Do not remove `--no-pub` from compile tasks.

---

## Subtitle Formats & File Ingestion

### Import Formats
- **SubRip (`.srt`)**: Standard subtitle format with sequence numbers, timestamps (`00:00:00,000 --> 00:00:00,000`), and text.
- **WebVTT (`.vtt`)**: Web Video Text Tracks format with millisecond timestamps (`00:00:00.000 --> 00:00:00.000`) and optional styling cue tags.
- **Auto-Encoding Detection**: Parsers automatically detect and handle:
  - UTF-8 with BOM / UTF-8 without BOM
  - UTF-16 Little Endian (LE) / UTF-16 Big Endian (BE)
  - Latin1 (ISO-8859-1) fallback for legacy files

### Export Formats
- **SubRip (`.srt`)**: Export standard subtitles for YouTube, Vimeo, and media players.
- **WebVTT (`.vtt`)**: Export HTML5 compliant subtitle tracks.
- **Plain Text (`.txt`)**: Clean text transcript without timing cues.
- **Advanced SubStation Alpha (`.ass`)**: Full typography, color, karaoke highlighting tags (`{\k...}`), positioning, and animated styling burnt directly into video via FFmpeg.

---

## Project File Format (.capstudio)

- **Extension**: `.capstudio` (or `.json` export).
- **Bundle Format**: JSON container with format identifier:
  ```json
  {
    "format": "CapStudioProject",
    "bundleVersion": "1.0",
    "exportedAt": "2026-10-11T00:00:00.000Z",
    "project": { ... },
    "config": { ... },
    "style": { ... },
    "highlightStyle": { ... },
    "subs": [ ... ],
    "words": [ ... ],
    "segments": [ ... ]
  }
  ```
- Handled by `ProjectBundleService`:
  - Imports safely using `deserializeDynamic` to prevent schema mismatch crashes across versions.
  - Automatically reconciles media paths when moving project bundles across different computers.

---

## Multi-Platform Release Matrix

| Category | Platform | Target Architecture | Distribution Artifact |
| :--- | :--- | :--- | :--- |
| **Category A: App Packages** | Windows | x64 | `CapStudio-Windows-x64.zip` (Portable), `CapStudio-Windows-x64.msix` (UWP Store), `CapStudio-Setup-Windows-x64.exe` (Inno Setup) |
| | macOS | Universal (Apple Silicon M1-M4 & Intel x86_64) | `CapStudio-macOS-Universal.dmg` |
| | Linux | x86_64 (amd64) | `capstudio_*.deb` (Debian/Ubuntu), `CapStudio-Linux-x64.tar.gz` (Portable), `CapStudio-Linux-x86_64.AppImage` (Universal) |
| | Android | Universal FAT & Split ABIs | `CapStudio-Android-Universal.apk`, `CapStudio-Android-arm64-v8a.apk`, `CapStudio-Android-armeabi-v7a.apk`, `CapStudio-Android-x86_64.apk`, `CapStudio-Android.aab` (Google Play) |
| | iOS | arm64 (iOS 16.0+) | `CapStudio-iOS-arm64.tar.gz` (`Runner.app`) |
| | Web | WASM / CanvasKit | `CapStudio-Web.zip` |
| **Category B: Standalone Binaries** | Windows | x64 (AVX2), x64 (No-AVX), ARM64 | `whisper-cli-win-x64-avx.zip`, `whisper-cli-win-x64-noavx.zip`, `whisper-cli-win-arm64.zip`, `ffmpeg-windows.zip`, `ffmpeg-windows-arm64.zip` |
| | macOS | Universal (arm64 + x86_64) | `whisper-cli-mac-universal.zip`, `ffmpeg-macos.zip` (ffmpeg + ffprobe) |
| | Linux | x86_64, aarch64 (ARM64) | `whisper-cli-linux-x64.zip`, `whisper-cli-linux-arm64.zip`, `ffmpeg-linux.zip` (ffmpeg + ffprobe), `ffmpeg-linux-arm64.zip` (ffmpeg + ffprobe) |

---

## Specialized Agent Skills

When executing complex tasks within specific sub-domains, consult the specialized agent skills in `.agents/skills/`:

1. **CapStudio Architecture** (`.agents/skills/capstudio-architecture/SKILL.md`):
   - Foundational design patterns, Isar database transactions and recovery, Riverpod controller mixin patterns, AppDirs path resolution, theme system design tokens, and application boot sequence.
2. **Caption Engine** (`.agents/skills/caption-engine/SKILL.md`):
   - ASS script generator, karaoke animation math, word-level timing interpolation, subtitle split/merge algorithms, emoji rendering, and typography pipeline.
3. **FFmpeg Pipeline** (`.agents/skills/ffmpeg-pipeline/SKILL.md`):
   - Audio extraction, hardware encoder detection (NVENC, VAAPI, VideoToolbox, QSV, AMF), subtitle filter burning, silence detection, video proxy generation, and export progress streaming.
4. **Multi-Platform CI** (`.agents/skills/multi-platform-ci/SKILL.md`):
   - Packaging workflows, Inno Setup installers, Debian packages, macOS DMG signing/notarization, MSIX packaging, Android split APKs/AAB, and GitHub Actions matrix automation.
5. **Whisper STT** (`.agents/skills/whisper-stt/SKILL.md`):
   - `whisper.cpp` native FFI bindings, model management (`tiny` through `large-v3`), Silero VAD segmentation, speaker diarization, cancellation tokens, and Transformers.js WebAssembly fallback.
6. **Script Automation** (`.agents/skills/script-automation/SKILL.md`):
   - Architecture, dynamic path anchoring standards, and usage manuals for `third_party/scripts/`: build compilers, emoji tooling, font fetchers, certificate helpers, and updaters.

---

## Pre-Submission Verification Checklist

Every pull request or commit must verify this checklist before submission:
- [ ] Confirmed `flutter analyze` passes with **0 warnings and 0 errors**.
- [ ] Confirmed relevant tests pass: targeted tests for modified components, or full `flutter test` if core schemas or cross-cutting features were touched. (Skip `flutter test` entirely if only documentation, scripts, or assets were changed).
- [ ] Verified strict GNU GPL v3.0 (`GPL-3.0-only`) license headers and descriptors.
- [ ] Synchronized all structural, feature, or workflow changes into relevant `.agents/skills/`, `README.md`, `third_party/scripts/README.md`, and `docs/` (zero doc drift).
- [ ] Verified author attribution format: `--author="riseofjambudvipa <riseofjambudvipa@gmail.com>"`.
- [ ] Verified multi-branch synchronization push sequence using `;` in PowerShell:
  ```powershell
  git push origin master; git push origin master:main
  ```

### Batches 11–14 Verification & Architecture Synchronization (`#1851–#3600`)
- **153-Language Emoji Database Completeness (`assets/emojis/`)**: All 153 `assets/emojis/langs/*.json` files now contain all `4,498` emojis from `emoji_base.json` with non-empty `nm` and `kw` arrays resolved via CLDR parent locale inheritance (`en-IN -> en-001 -> hi-Latn -> en`, `es-MX -> es-419 -> es -> en`, etc.) plus viral creator & Hinglish keywords.
- **Editor UX & Navigation**:
  - `STT` (`TranscriptionPanel`) is accessed via the inline `STT` button immediately to the left of `Find & Replace` in `WordPanel` (and `EmptyCaptionsView`), removing the redundant standalone `STT` tab from `EditorSidebar` and `EditorMobileBottomDock`.
  - Clicking `Export` opens the full-window `ExportProjectStudioScreen` (`Scaffold`) with a `<- Back to Editor` header bar and responsive 2-column `ExportPanel` layout.
  - `StylePanel` features a pinned transparent header (`Customize` CTA, transparent action chips, live search field, category tabs), transparent 2-column/3-column `StyleCardPreview` grid (`120` templates), `TEXT LABELS & GLASS BADGES`, `VIDEO SHADOWS & GRADIENTS`, and `MY SAVED PRESETS`, with `StyleCustomizerView` (`Font`, `Position`, `Color`, `Border`, `RetentionBar`) accessed via `Customize` or active-card tap.
- **Audio, Camera Zooms & MCP Hardening**: `AudioService` registers `_kSfxAliases` (`click -> blip`, `camera_click -> pop`) and normalizes `chunk:`/`word:`/`:volume` suffixes; `SfxPickerDialog` exposes the `53` bundled studio sounds (`44` WAV + `9` MP3) with live search; `CameraZoomCue` drives live preview and FFmpeg `buildCameraZoomFilter` parity; `LocalMcpServerService` exposes `16` tools and enforces localhost CORS, Bearer/`X-MCP-API-Key` auth, 2 MB payload limits, and path-traversal checks.
