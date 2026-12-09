---
name: capstudio-architecture
description: >-
  Architectural blueprint and coding standards for CapStudio: Riverpod controller mixins,
  Isar database schemas, AppDirs storage paths, and AppTheme design tokens.
---

# CapStudio Architecture & Clean Code Blueprint

CapStudio is an offline-first AI caption studio built with Flutter, Riverpod, and embedded Isar NoSQL storage. CapStudio is licensed under **GNU GPL v3.0 (`GPL-3.0-only`)**.

---

## 1. Layer Boundaries & Directory Structure

```
lib/
├── app/          # Bootstrap, router, theme system, palette definitions (6 files)
├── core/         # 19 foundational subsystems (database, utils, fonts, emoji, whisper, etc.)
└── features/     # 7 core feature modules (dashboard, editor, exporter, integrations, onboarding, settings, tools)
```

- **Domain Layer**: Independent Dart entities, value objects, and business algorithms (`lib/features/editor/domain/`). Pure logic free of Flutter UI imports or database drivers.
- **Data Layer**: Repositories, Isar schemas, file operations, subprocess wrappers, and platform bridges (`lib/core/database/`, `lib/features/exporter/data/`).
- **Presentation Layer**: Riverpod state notifiers, split UI controllers, responsive views, canvas widgets (`lib/features/editor/presentation/`).

---

## 2. Riverpod Controller Mixin Architecture

To maintain maintainability without massive God controllers, [`EditorController`](../../../lib/features/editor/presentation/controllers/editor_controller.dart) delegates responsibilities across six specialized mixins:

```dart
class EditorController extends StateNotifier<EditorState>
    with
        EditorCoreMixin,
        EditorHistoryMixin,
        EditorWordOpsMixin,
        EditorTrimStyleOpsMixin,
        EditorProjectOpsMixin,
        EditorCollaborationOpsMixin {
  EditorController(this.ref) : super(const EditorState());
  final Ref ref;
}
```

- **`EditorCoreMixin`**: Project session state, active project reference, playhead timestamp updates, playback state, project dimensions/duration repair, safe zone guides, chapter markers, proxy mode generation.
- **`EditorHistoryMixin`**: Snapshot-based undo and redo history stack management (`undo()`, `redo()`, `state.canUndo`, `state.canRedo`).
- **`EditorWordOpsMixin`**: Word timing edits, split chunk at cursor, merge adjacent chunks, modify word text, toggle emphasis highlights, sound effect assignment, and B-roll clip lifecycle management (`addBRollClip`, `removeBRollClip`, `updateBRollClip`, `setBRollClips`, `clearAllBRollClips`).
- **`EditorTrimStyleOpsMixin`**: Timeline video in/out trim handles, segment cuts, style preset selection, font typography modifications, stroke, shadow, color adjustments, Hook Title banner configuration (`updateHookTitleConfig`), and retention bar settings.
- **`EditorProjectOpsMixin`**: Timeline re-transcription triggering and automatic language-aware typography application.
- **`EditorCollaborationOpsMixin`**: Review comment markers, timestamped review notes, comment resolution toggling, and review markdown report generation.

---
### 2.1 Multi-Modal Studio Project Hub & Creation Pipelines
- **AI Tools Studio Suite (`AiToolsDashboardView`)**: Integrated sidebar studio organized into 4 modules ("Hook Them", "Sound Good", "Look Good", "Shorts & Virality") providing AI Captions, Auto B-rolls, Auto Zooms, Hook Title, Clean Audio, instant silence jump-cuts, Studio Color Grade, and viral hook candidate scoring.
- **16 Content Tools Suite (`/tools`)**: Direct launcher for 16 creator tools across YouTube, Instagram, TikTok, and General transcription backed by `ContentToolsCatalog` and `ToolRunnerDialog`.
- **API & MCP Hub (`/integrations`)**: Live HTTP & JSON-RPC 2.0 Model Context Protocol server (`LocalMcpServerService` on `127.0.0.1:56214/mcp` + `McpServerConfig`) providing callable studio tools (`list_projects`, `get_transcript`, `detect_viral_hooks`, `translate_captions`, `apply_style_template`, `create_project`, `export_video`, etc.) for Claude Desktop/Code, Cursor, Windsurf, and Antigravity.

The dashboard ([DashboardScreen](../../../lib/features/dashboard/presentation/views/dashboard_screen.dart)) features [StudioCreationCards](../../../lib/features/dashboard/presentation/views/dashboard/studio_creation_cards.dart) for studio project creation:
- **Generate Captions**: Interactive video import dialog with AI speech-to-text transcription.
- **Localise Video**: Multilingual video translation & subtitling with automatic Whisper STT and native script font binding (`suggestFontForLanguage`).
- **Faceless Videos**: AI topic prompt generator, duration selection (30s/60s), procedural voiceover synthesis, and stock B-roll auto-pairing.
- **Talking Avatar**: Portrait image selection, script generation, voice synthesis, and reactive waveforms.
- **Magic Clips**: Podcast & long video hook clipping via ViralHookDetector with virality scores (0-100).
- **Creative Toolbar**: Quick utilities for Brand Kits management, AI Thumbnails generation, and sample Demo Mode.
- **Direct Project Factory**: Backed by DashboardController.createDirectProject for programmatic project synthesis with pre-populated words, B-rolls, and style templates across all creation workflows.

---


## 3. Database Guidelines (`Isar Community 3.3.2`)

Database operations are managed via `IsarService` using database instance name `'capstudio_db'` stored in `AppDirs.support`:
- **Schemas**:
  - `Project`: Root project entity containing metadata, video path, duration, width, height, createdAt, config, words, segments.
  - `ProjectConfigSchema`: Composite container for active caption styling, layout, and animations.
  - `StyleConfigSchema`: Font family, font weight, text transform, color, font size, positioning.
  - `HighlightStyleSchema`: Tri-color highlight palette (`mainColor`, `secondColor`, `thirdColor`).
  - `SubtitleConfigSchema`: Layout constraints (`chunkSize`, `chunkLineMaxLength`).
  - `VideoSegmentSchema`: Non-destructive timeline video cuts, speed ramps, and trim ranges.
  - `WordSchema`: Token transcription model with timestamps, confidence, speaker, and SFX hooks.
  - `EmojiConfigSchema`: Inline emoji attachments, pack references, and placement anchors.
- **Auto-Recovery**: If schema incompatibility or file corruption triggers `IsarError`:
  1. The corrupt database file is backed up as `capstudio_db_backup_<timestamp>.isar` (retaining up to 10 backups).
  2. The corrupted file is deleted from `AppDirs.support`.
  3. A pristine database instance is re-initialized seamlessly.
- **Web Storage**: On Flutter Web (`kIsWeb`), `WebDbHelper` transparently backs storage using IndexedDB.
- **Methods**: `init()`, `saveProject(project)`, `getProject(id)`, `deleteProject(id)`, `getAllProjects()` (sorted via `sortByCreatedAtDesc`), and `close()`.
- **Path Portability**: Paths are tokenized via `PathMigrationUtils` (`toRelative()` and `toAbsolute()`) for safe cross-machine project transfers.

---

## 4. Centralized Path Management (`AppDirs`)

[`AppDirs`](../../../lib/core/utils/app_dirs.dart) provides centralized, cross-platform filesystem path resolution:
- **Directory Getters**:
  - `AppDirs.support`: Root directory for persistent user data and SQLite/Isar files.
  - `AppDirs.logs`: Application runtime log files and crash reports.
  - `AppDirs.bin`: Native standalone binaries (`whisper-cli`, `ffmpeg`, `ffprobe`).
  - `AppDirs.models`: Downloaded and bundled Whisper GGML weights (`ggml-tiny.bin`).
  - `AppDirs.assets`: Unpacked application runtime assets and cache buffers.
  - `AppDirs.fonts`: User-installed and pre-bundled font packages.
- **OS Platform Roots**:
  - **Windows**: `%APPDATA%\CapStudio\` (normalized to prevent duplicate `CapStudio\CapStudio` nesting).
  - **macOS**: `~/Library/Application Support/CapStudio/`.
  - **Linux**: `~/.local/share/CapStudio/`.
- **System Diagnostics**: `isInitialized`, `isWindowsVcRuntimeInstalled()`, `cpuSupportsAvx()`, `isAppleSilicon()`, `getCpuArchitecture()`, `getAvailableDiskSpaceMB()`, `hasAvailableSpace()`.
- **Testing Hooks**: `setSupportPathForTesting()`, `setMockAvailableDiskSpaceMB()`.

---

## 5. Design System Tokens (`AppTheme`)

Defined in [`AppTheme`](../../../lib/app/theme.dart). Hardcoded `Colors.*` are strictly prohibited in UI widgets.

- **State Accessors**: `AppTheme.current`, `AppTheme.activeThemeType`, `AppTheme.activePalette`, `AppTheme.isDark`, `AppTheme.isLight`.
- **Semantic Color Tokens**:
  - Backgrounds: `background`, `cardBg`, `cardBgElevated`, `surfaceDim`, `hoverBg`.
  - Borders & Lines: `borderGlass`, `dividerColor`.
  - Text: `primaryText`, `secondaryText`, `mutedText`, `textSubtle`, `onAccentText`.
  - Accents: `accentPrimary`, `accentSecondary`, `accentTertiary`, `accentQuaternary`, `accentLime`, `accentOrange`, `accentCyan`, `accentPink`, `accentGreen`, `accentRed` (`0xFFEF4444`).
  - Icons: `iconMuted`.
- **Spacing Tokens**: `spaceSm` (8.0), `spaceMd` (12.0), `spaceLg` (16.0), `spaceXl` (20.0), `space2xl` (24.0), `space3xl` (32.0).
- **Radius Tokens**: `radiusSm` (8.0), `radiusMd` (12.0), `radiusLg` (16.0), `radiusXl` (20.0).
- **Helpers**: `defaultBorder()`, `focusedBorder()`, `premiumSliderTheme()`, `glassDecoration()`, `theme`, `darkTheme`, `update()`, `applyTheme()`, `applyDualTheme()`.
- **Theme Palettes (`ThemePalette`)**:
  1. `obsidianAmber`: Deep Obsidian with Warm Amber and Gold accents.
  2. `neonCyberpunk`: Cyber Black with Electric Cyan and Hot Pink.
  3. `obsidianEmerald`: Jet Obsidian with Emerald Green and Mint.
  4. `royalAmethyst`: Deep Navy with Violet, Purple, and Lavender.
  5. `sunsetSunrise`: Charcoal with Coral, Sunset Rose, and Peach.
  6. `midnightSapphire`: Deep Midnight with Cobalt, Sapphire, and Ice Blue.
- **Theme Types (`ThemeType`)**: `cleanLight`, `obsidianAmber`, `neonCyberpunk`, `obsidianEmerald`, `royalAmethyst`, `sunsetSunrise`, `midnightSapphire`.

### 5.1 Responsive Viewports, DPI Scaling & Micro-Viewport Safety
CapStudio adapts dynamically across diverse physical displays (mobiles, foldables, tablets, laptops, 4K/8K ultrawides, vertical portrait monitors, and micro split-screen slots):
- **DPI Independence**: Uses Flutter logical pixels (`dp`), which scale with `MediaQuery.devicePixelRatio` so UI controls maintain consistent physical dimensions across 72 DPI desktop monitors and 460+ DPI mobile Retina displays.
- **Orientation & Breakpoints**:
  - *Portrait (< 600dp width)*: Single-column vertical stack (Video on top, resizable Timeline in middle, touch thumb bottom dock for mobile).
  - *Landscape (>= 600dp width)*: Dual-pane modern viral AI studio layout: Studio Workspace with slim vertical icon rail (Style, Captions, AI Tools, B-rolls, STT) on the left, video preview card with 9:16 portrait phone frame and aspect ratio selector on the right, and collapsible multi-track timeline.
- **Graceful Micro-Viewport Degradation**:
  - Never clamp minimum container heights or widths with static numbers that exceed small constraints (use `math.min(availableHeight * 0.28, 30.0)`).
  - Secondary decorations (e.g., keyboard hint bar) hide when `availableHeight < 360`.
  - Main header bar folds cleanly when `availableHeight < 60`.
  - Timeline track headers conditionally hide non-essential ruler corners and secondary tracks when `canvasHeight < 56` and `< 44`, allowing `FittedBox(fit: BoxFit.scaleDown)` to scale V1/A1 tracks into tight spaces with zero RenderFlex overflow.

---

## 6. App Initialization Sequence (`AppInitializer.boot`)

[`AppInitializer.boot()`](../../../lib/core/initialization/app_initializer.dart) executes 18 synchronous and asynchronous stages before mounting UI:
1. `WidgetsFlutterBinding.ensureInitialized()`: Initializes Flutter rendering and channel bindings.
2. `SystemChrome.setEnabledSystemUIMode()`: Enforces `immersiveSticky` fullscreen on Android and iOS.
3. Desktop Socket Lock: Binds loopback port `127.0.0.1:56213` to prevent duplicate concurrent processes.
4. `AppDirs.init()`: Resolves local platform application support, cache, and binary directories.
5. `PathMigrationUtils.init()`: Calibrates base directory tokens for relative path transformation.
6. `LoggerService.instance.init()`: Sets up file appenders, log rotation, and in-memory log buffer.
7. `FlutterError.onError`: Hooks Flutter framework errors into logger crash handlers.
8. `SettingsService.instance.init()`: Loads user preferences from `SharedPreferences`.
9. `AssetPathService.instance.init()`: Prepares runtime directories for assets and models.
10. Whisper Model Extraction: Extracts bundled `ggml-tiny.bin` (75 MB) to disk in a background isolate.
11. Linux Sandbox Config: Detects Flatpak/Snap and routes commands to host system binaries.
12. `FontService.instance.init()`: Registers design and language font families into the font loader.
13. `MediaKit.ensureInitialized()`: Boots hardware-accelerated video decoder engines.
14. `IsarService.instance.init()`: Connects Isar database schemas and validates integrity.
15. `AudioService.instance.ensureDefaultSfx()`: Extracts built-in sound effects to disk.
16. Orphan Temp Cleanup: Deletes unreferenced scratch files older than 24 hours.
17. `AssetManifest.load()` & `AssetVerificationService.verify()`: Validates emoji bundles and fonts.
18. `windowManager.ensureInitialized()`: Enforces desktop minimum size (860×560) and intercept close event.

---

## 7. Settings Service Configuration Keys

[`SettingsService`](../../../lib/core/settings/settings_service.dart) manages 29 persisted preference keys:
1. `whisper_cli_path`: Path to `whisper-cli` executable.
2. `ffmpeg_cli_path`: Path to `ffmpeg` binary.
3. `default_language`: Default transcription language code (e.g., `'auto'`, `'en'`).
4. `use_vad`: Boolean flag enabling Silero VAD voice activity detection.
5. `vad_threshold`: Float threshold sensitivity for voice detection.
6. `output_folder`: Default export target directory.
7. `app_theme`: Selected theme name string.
8. `app_theme_mode`: Theme mode string (`'dark'`, `'light'`, `'system'`).
9. `app_theme_palette`: Active accent color palette identifier.
10. `onboarding_complete`: Flag marking welcome wizard completion.
11. `force_no_avx`: Compatibility override disabling AVX2 CPU instructions.
12. `whisper_model_path`: Filesystem path to active GGML model weights.
13. `whisper_model_name`: Human-readable active model name (`'tiny'`, `'base'`, etc.).
14. `db_schema_version`: Database migration tracking integer.
15. `use_gpu_acceleration`: Boolean toggle for hardware-accelerated transcoding.
16. `gpu_encoder`: Selected GPU hardware encoder (`'h264_nvenc'`, `'h264_videotoolbox'`, etc.).
17. `whisper_threads`: Core thread allocation count for speech recognition.
18. `export_threads`: CPU thread limit for video rendering pipelines.
19. `auto_save_enabled`: Boolean toggle for background auto-saving.
20. `always_ask_export_path`: Toggle prompting destination folder on every export.
21. `emoji_search_language`: Language code used for emoji metadata indexing.
22. `app_log_level`: Minimum logging verbosity level (`'info'`, `'debug'`, etc.).
23. `app_ui_language`: Active application user interface locale code.
24. `auto_apply_emojis`: Auto-tagging toggle for automatic AI emoji insertions.
25. `auto_apply_sfx`: Auto-tagging toggle for automatic sound effect triggers.
26. `openai_api_key`: Optional Bring-Your-Own-Key (BYOK) OpenAI API key for cloud AI acceleration.
27. `anthropic_api_key`: Optional BYOK Anthropic Claude API key for cloud AI acceleration.
28. `openrouter_api_key`: Optional BYOK OpenRouter API key for multi-provider cloud AI acceleration.
29. `groq_api_key`: Optional BYOK Groq API key for low-latency cloud inference.

---

## 8. Logging, Localization, Plugins & Project Formats

- **Logging Standards ([`LoggerService`](../../../lib/core/logger/logger_service.dart))**:
  - 6 verbosity levels: `trace`, `debug`, `info`, `action`, `warning`, `error`.
  - Rolling log files capped at 10 MB each, retained up to 7 days in `AppDirs.logs`.
  - PII scrubbing regex automatically sanitizes local usernames and sensitive file paths.
  - Crash handling via `logCrash(error, stackTrace, context: ...)` captures fatal unhandled errors.
- **Localization**:
  - Supports 12 languages: English (`en`), Arabic (`ar`), German (`de`), Spanish (`es`), French (`fr`), Hindi (`hi`), Japanese (`ja`), Korean (`ko`), Portuguese (`pt`), Russian (`ru`), Turkish (`tr`), Chinese (`zh`).
  - Managed dynamically via Flutter `AppLocalizations` and `LocaleNotifier` (`lib/app/locale_provider.dart`).
- **Plugin Architecture**:
  - Handled by [`PluginManagerService`](../../../lib/core/plugins/plugin_manager_service.dart).
  - Bundled as `.capplugin` JSON configuration packages containing `PluginPackage` configuration.
  - Installs third-party caption style presets, emoji packages, and audio SFX packs.
- **Project File Format ([`ProjectBundleService`](../../../lib/core/project/project_bundle_service.dart))**:
  - Exported as portable `.capstudio` (or `.json`) archive bundles containing serialized JSON:
    `{"format": "CapStudioProject", "bundleVersion": "1.0", "exportedAt": "...", "project": { ... }}`
  - Serializes project metadata, captions, and styling into a JSON file, and references the video path rather than archiving video media.


---

## 9. Responsive Multi-Viewport & Grid Layout Standards

CapStudio runs on viewports ranging from 800×500 minimum desktop down to 320 DPI mobile portrait, landscape, and extreme boundary viewports:
- **Fluid Multi-Column Quality Cards**: Never clamp cards to static widths (e.g. 175px) that leave trailing dead space. Always compute column counts dynamically based on `constraints.maxWidth` (`>= 700px`: 4 cols, `>= 480px`: 3 cols, `>= 360px`: 2 cols, `< 360px`: 1 col) and expand card widths to fill 100% of the row width (`(availableWidth - spacing) / columns`).
- **Mobile Settings & Palette Grids**: For compact option lists (e.g. Studio Color Palettes), use a 2-column grid (`crossAxisCount = width < 220 ? 1 : (width >= 500 ? 3 : 2)`) with scaled typography and tight padding (`horizontal: 8, vertical: 8`) rather than full-width vertical stacked bars.
- **Card Headers & Text Wrap Safety**: When placing action buttons alongside titles in a card header, wrap titles in `ConstrainedBox` with `maxLines: 1` and `TextOverflow.ellipsis`, and switch to vertical column ordering on viewports `< 580dp` to eliminate mid-word character wrapping.
- **Horizontal Scrolling Layouts in Flex Containers**: Never place a horizontal `SingleChildScrollView` directly into a horizontal `Row` without wrapping it in `Expanded` or `Flexible`, preventing unconstrained horizontal layout overflows.
- **Settings Screen & Sub-Section Form Controls**: When placing text, switches, or sliders side-by-side, use `LayoutBuilder` to conditionally stack elements (e.g. switch below description on `< 220dp`, sliders below labels on `< 450dp`), or wrap row contents in `FittedBox(fit: BoxFit.scaleDown, alignment: Alignment.centerLeft)` and `Wrap` chips to prevent sub-pixel and flex overflows on micro-viewports.
- **Section Headers & Action Buttons**: Section headers with leading icons must always wrap header text in `Expanded(child: Text(..., maxLines: 1, overflow: TextOverflow.ellipsis))`. Paired action buttons (such as Reset Defaults or Light/Dark toggles) must wrap in `Wrap` or stack vertically on viewports `< 220dp`.

---

## 10. Professional B-Roll Studio & Stock Media Architecture

- **`StockMediaService` (`lib/core/video/stock_media_service.dart`)**:
  - Provides real-time Pexels and open Wikimedia Commons stock video and photo search with high-resolution CDN poster thumbnails (`Image.network`), duration badges, and direct MP4/JPEG streaming without mandatory API keys.
  - Curated master library of verified stock assets across 12 categories (`People`, `Craft`, `Ideas`, `Growth`, `Nature`, `Cinematic`, `Tech`, `Business`, `Finance`, `Lifestyle`, `Fitness`, `AI`) ensuring immediate, rich visual cards even offline.
  - Background caching via `downloadAndCacheStockMedia` streams remote MP4s to `${AppDirs.support}/b_roll/` for seamless offline editing, player overlay, and FFmpeg burning.
  - Bring-Your-Own-Key support for custom Pexels API key persistence in `SharedPreferences`.
- **`BRollPanel` (`lib/features/editor/presentation/widgets/panels/b_roll_panel.dart`)**:
  - **Sentence-by-Sentence Director View**: Splits transcript into scenes via `BRollSuggestionService.instance.chunkTranscriptScenes` with timestamps, full sentence text, interactive word context menu (`✂ Split into new scene` via `splitChunkAtWord(wordId)`, `Search B-roll`, `Search GIF`, `Search Image`), and attached media chips (`A-roll`, `B-roll 2.5s`, `PiP 2.5s`, `Split 35-65`, `Split 50-50` with mini thumbnail).
  - **Inter-Scene Cut Transitions (`TransitionsGalleryView`)**: 17 camera transitions and cutaways (`Slide In Top`, `Slide In Bottom`, `Slide In Left`, `Slide In Right`, `Zoom Blur In`, `Zoom Blur Out`, `Shake Blur`, `Fire Wipe`, `Paper Tear`, `Paper Slide`, `Retro Filter`, `Film Burn`, `VHS`, `Swipe Light`, `Dissolve`, `Glitch`, `None`) with `New` tags in a 3-column 9:16 card grid; inter-scene connectors (`[ ⋈ ]`) show active transition capsule badges (e.g., `Paper Slide`) and orange highlight.
  - **B-roll Settings Dialog (`BRollSettingsDialog`)**: Rich modal for layout selection (`Fullscreen Cutaway`, `Split 35-65 Top/Bottom`, `Split 50-50 Half & Half`, `Picture-in-Picture`), entrance transitions (`Slide in top`, `Fade in`, `Zoom in`, `Slide in left`, `None`), audio volume, and `Change Asset`.
  - **Zooms & Motion Preset Library (`ZoomsGalleryView`)**: Comprehensive camera zoom library with categorized presets: `Zoom In` (`Zoom Fast`, `Crash Zoom`, `Steady In`), `Zoom Out` (`Crash Zoom Out`, `Steady Out`), `Loop` (`Fast Hold`, `Smooth Hold`, `Camera Shake`), `Multi Step Zooms` (`Step In-Out`, `Dynamic Arc`, `Pulse`), and dedicated `B-roll zoom` motion presets (`kBRollZoomPresets`).
  - **Grouped Add Element Menu**: Scene `[ + ]` menu structured into `Medias` (`Brolls`, `Images`), `Effects` (`Sound >`, `Zoom`), `Widget` (`Speaker`, `CTA`), and `Upload Media`.
  - **Stock Media Explorer**: Live debounced search with open Commons fallback, `Video Stock`, `Image Stock`, `AI Generated`, `My Assets` sub-tabs, category filter pills, and dual hover insertion (`+ Cutaway` or `+ PiP Mode`).
  - **Multi-Layout Live Video Overlay (`BRollOverlay`)**: Renders full-bleed cutaway, top-split layouts with dividing borders and drop shadows (`isSplit3565`, `isSplit5050`), and floating Picture-in-Picture windows with rounded corners and frosted borders.
  - **Video Player Controls & Display Overlays (`EditorVideoControls`)**: Dedicated video toolbar with Aspect Ratio selector, Video Settings (`Crop Video`, `Replace Video`, `Video Fit` Cover/Fit, `Playback Speed`), and Display Options (`App Interface` social safe zone mockup overlay, `Captions` preview visibility toggle).
  - **Video Header Studio Toolbar (`PreviewHeaderToolbar`)**: Top-bar action hub above video preview with `AI Tools` launcher, floating Audio popover with `Clean Audio ⚡` toggle and volume slider, Thumbnail studio menu (`Create Thumbnail [new]`, `Upload Image`, `Select from Video`), and More Options (`...`) menu hosting `Colors` and `Brand ⚡ >` (`Add Image`, `Add Text`).
  - **Edit Audio Studio (`EditAudioStudioView`)**: Full music browsing and attachment panel with `Trendy Music`, `Premium Music ⚡`, `My Music`, `Favorites` sub-tabs, search bar, category filter pills (`All`, `Classic`, `Hype`, `Inspiring`, `Motivational`, `Podcast`), and 2-column track grid with audio preview, background music configuration, and favorites tracking.
  - **Live Video Color Grading (`VideoColorFilterUtils`)**: Real-time color matrix adjustment for `Brightness`, `Contrast`, `Saturation`, and `Temperature` (0% to 200%) directly applied over the video player surface.
- **Professional Studio Timeline with Audio Waveform & Interactive Word Track**:
  - Multi-tier studio canvas (`TimelineWaveformPainter` & `TimelinePlayheadPainter`):
    - **Time Ruler**: Seconds-based markers (`00:01`, `00:02`...) clamped strictly to video duration with zero overshooting.
    - **Waveform Track**: Audio amplitude peaks with active trim highlight, B-roll indicator chips, clean vertical cut divider marks at segment boundaries, and cleanly dimmed excluded segments without harsh red hazard striping.
    - **Interactive Word Track**: Rounded word capsules with bold text, active highlight styling, left and right edge grab handles for live boundary drag adjustments (`TimelineHitTester.findWordEdgeHit` -> `updateWordTimingsQuietly`), and tap-to-cycle highlight color.
  - Right trim handle equipped with timecode duration badge (`00:18:08`).
  - Sleek studio toolbar with `Split clip`, `Remove clip`, `Reset to original`, and zoom controls (`[🔍-] ───⚪─── [🔍+]`).
  - Full playhead needle passing smoothly across all tracks with interactive scrubbing.
