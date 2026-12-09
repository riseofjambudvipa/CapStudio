# CapStudio — System Architecture & 6-Platform Engine

## 1. Layered Directory Structure (`lib/`)

```
lib/
├── app/                  # AppRouter (GoRouter), AppTheme, 6 Studio Palettes, ThemeProvider
├── core/                 # Platform-independent & native bridge services
│   ├── assets/           # AssetManifest, AssetPathService, PackDownloadService, EmojiImage
│   ├── audio/            # AudioService, AudioSynthesizer (44 WAV + 9 MP3 SFX), SfxMappingUtils, TtsService
│   ├── brand/            # BrandKitService
│   ├── collaboration/    # ProjectCollaborationService, ProjectComment
│   ├── database/         # IsarService, WebDbHelper (IndexedDB), Project & WordSchema
│   ├── downloader/       # BinaryDownloaderService, ArchiveExtractor, BinaryVerifier
│   ├── emoji/            # EmojiService (153 CLDR locales, 4,498 emojis), EmojiModel
│   ├── ffmpeg/           # FfmpegLocator
│   ├── fonts/            # FontService (232 pubspec font families + script auto-detection)
│   ├── initialization/   # AppInitializer
│   ├── logger/           # LoggerService (with PII path scrubbing)
│   ├── plugins/          # PluginManagerService (.capplugin runtime)
│   ├── project/          # ProjectBundleService (.capstudio export/import)
│   ├── settings/         # SettingsService (SharedPreferences persistence)
│   ├── subtitle/         # SrtImporter (SRT & WebVTT parser)
│   ├── utils/            # AppDirs, ColorUtils, PlatformUtils, SchemaClones, WebDownloadHelper
│   ├── video/            # VideoProbe, VideoProxyService, CameraZoomCue, EditorExtendedPrefsService, SilenceDetector, ViralHookDetector
│   └── whisper/          # WhisperService, WhisperFfiService, WhisperMobileService, WhisperWebService
└── features/
    ├── dashboard/        # DashboardScreen, DashboardController, Custom Folders, Quick AI Studios
    ├── editor/           # EditorScreen, EditorController (7 Mixins), caption_styles/ (120 templates), WordPanel, StylePanel, ExportPanel
    ├── exporter/         # FfmpegExporter, AssScriptBuilder, SubtitleExporter, ExportProjectStudioScreen
    ├── integrations/     # LocalMcpServerService (JSON-RPC 2.0 on 127.0.0.1:56214), ApiIntegrationsScreen
    ├── onboarding/       # OnboardingScreen, ToolsSetupStep, AssetsFolderStep, PacksDownloadStep
    ├── settings/         # SettingsScreen, WhisperModelPicker, PackManagerScreen, AboutAppScreen
    └── tools/            # ContentToolsScreen (16 creator tools), ToolRunnerDialog
```

## 2. State Management & `EditorController` Mixin Decomposition

To keep every Dart file modular and under 1,000 lines, `EditorController` (`lib/features/editor/presentation/controllers/editor_controller.dart`) is composed of 7 focused mixins:
1. `EditorCoreMixin`: Project loading, video dimension updates, proxy toggling, and color grading (`brightness`, `contrast`, `saturation`, `temperature`).
2. `EditorHistoryMixin`: Deep-cloned immutable Undo/Redo stack (`maxHistory = 50`) and debounced 3-second Isar auto-save.
3. `EditorWordOpsMixin`: Word/chunk CRUD, proportional chunk timing scaling, Find & Replace, Magic Emojis (`autoApplyAiMagicEmojis`), Magic SFX (`autoApplyMagicSfx`), filler word removal, and B-Roll clip management.
4. `EditorTrimStyleMixin`: Video segment trimming, jump-cut silence removal, and style config updates.
5. `EditorProjectOpsMixin`: Subtitle export, `.capstudio` bundle export, and video relinking.
6. `EditorSpeakerOpsMixin`: Multi-speaker diarization and speaker label assignment.
7. `EditorCollaborationMixin`: Timestamped review comments and approval workflows.
