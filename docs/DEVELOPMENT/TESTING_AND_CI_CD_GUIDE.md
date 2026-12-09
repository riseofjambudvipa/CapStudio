# Testing, Static Analysis & Multi-Platform CI/CD Guide

## 1. Running Quality Gates Locally

```bash
# 1. Run Dart static analyzer (must report 0 issues)
flutter analyze --no-pub

# 2. Run the full automated unit & widget test suite (919 tests across 142 test files)
flutter test --no-pub -j 4
```

## 2. Test Suite Organization (`test/`)

- `test/core/`: Unit tests for `EmojiService` (all 153 CLDR locales & canonical mixed-case codes), `AssetManifest`, `AudioService`, `SfxMappingUtils`, `ProjectBundleService`, `SilenceDetector`, `ViralHookDetector`, `TranscriptAiEnrichmentService`, and `PermissionService`.
- `test/features/dashboard/`: Controller and dialog tests for `DashboardController`, custom project folders, and import sheets.
- `test/features/editor/`: Comprehensive widget and controller tests for `EditorController`, `EditorVideoControls`, `WordPanel`, `EmojiPickerDialog`, `AutoFillSoundsBar`, `StylePanel` (`style_panel_test.dart`, `style_card_preview_test.dart`, `caption_style_resolution_test.dart`), `ExportPanel`, and `AutoEnhancementService`.
- `test/features/exporter/`: Unit tests for `AssScriptBuilder`, `SubtitleExporter` (`.srt`, `.vtt`, `.ass`, `.txt`), `CameraZoomCue` filtergraphs (`camera_zoom_filter_test.dart`), and FFmpeg export execution.

## 3. Multi-Platform CI/CD (`.github/workflows/build.yml`)

GitHub Actions runs `analyze_and_test` (`flutter pub get`, `flutter analyze`, `flutter test`) and compiles/packages release artifacts across Windows (`x64` & `ARM64`), macOS (`Universal`), Linux (`x64` & `ARM64`), Android (`Universal` & per-ABI APKs + AAB), iOS (`arm64`), and Web (`WASM` & `JS`).
