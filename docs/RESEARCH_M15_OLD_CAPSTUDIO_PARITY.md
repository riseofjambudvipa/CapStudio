# Milestone 15 Research Blueprint — Old CapStudio Parity, Shell Unification & Zero-GPL Superiority

- **Date:** 2026-12-16
- **Audit Scope:** Strictly read-only comparison of `/home/spark/CapStudio-retired` (`GPL-3.0-only`, retired) vs. `/home/spark/capstudio-monorepo` (`Apache-2.0`, Zero-GPL).
- **Goal:** Retain 100% of old CapStudio's creator ergonomics, assets, persistence, and platform polish using strictly Zero-GPL Rust + WGSL + Flutter 3.50 replacements, while wiring every built Milestone 8–14 engine and panel into the live app shell.

## 1. GPL Dependencies Explicitly Replaced (Zero-GPL Firewall)
| Retired Dependency (GPL/LGPL) | Zero-GPL Replacement in Active Monorepo |
|---|---|
| `ffmpeg_kit_flutter_new` + `libx264`/`libx265` | `capstudio-container` (`shiguredo_mp4` + 3-tier `VideoEncoderRouter`: OS HW → `SVT-AV1`/`rav1e` → opt-in `libloading` Cisco `openh264`), `capstudio-render` (`wgpu`/WGSL), `capstudio-audio` (`symphonia`/`ebur128`) |
| `media_kit` / `libmpv` | `capstudio-render` + `capstudio-bridge` (`surface_lifecycle`, `desktop_zero_copy`, `mobile_web_zero_copy`, `frame_cache`) |
| `isar_community` | `capstudio-storage` (`rusqlite` SQLite WAL) |

## 2. Live App Shell & FFI Wiring Audit Findings
1. **Unwired / Orphan Flutter Modules:**
   - `main.dart` instantiates `StudioHomeDashboard` without `projectStore:` (SQLite WAL store exists in `studio_project_store.dart` but is not passed) and opens a hardcoded title instead of loaded `StudioProjectRecord` state.
   - Built & tested panels not yet reachable from `ProStudioWorkspace` / `StudioHomeDashboard`: `RetentionVoicePanel`, `DiarizationBgmBrollPanel`, `BrandKitProxyFontsPanel`, `WasmPluginManagerScreen`, `DualLangTeleprompterPanel`, `FillerFindReplaceDialog`, `WordPopoverCard`, `RetentionProgressBarOverlay`, `WebOpfsExportStatusCard`, `AiStudioScreen`, `AutopilotDashboardScreen`, `CodeStudioScreen`, `CaptionStyleParityCatalog` (`141/141` styles + JSON preset I/O), and `ZeroCopySurfaceController`.
   - Compact top-bar segmented control in `pro_studio_shell.dart` omits `proNle` and `packs` tabs.
2. **C-ABI FFI Consolidation (`28` → `36` Centralized Symbols in `CapStudioFfiBindings`):**
   - `capstudio-bridge` now exports **36** panic-safe C-ABI symbols (including `M14.3` `capstudio_denoise_matting_probe_json` and `capstudio_depth_behind_subject_probe_json`).
   - 6 existing symbols (`capstudio_storage_{save,load,list,delete}_project_json` and `capstudio_subtitles_{export,import}_json`) use ad-hoc `DynamicLibrary.open` loaders in feature files instead of centralized `CapStudioFfiBindings` → `CapStudioNativeBridge` → `CapStudioEngineService`.

## 3. Retired CapStudio UX, Asset & Platform Polish Gaps
1. **Zero Settings Persistence (`app_settings`):** Palette, `reduceTransparency`, UI locale, default export folder, and Whisper/export defaults reset on restart; `capstudio-storage` needs an `app_settings` SQLite WAL table (Schema v2) + Settings/About screen.
2. **6-Platform Branded Icons & OS Hardening:**
   - Platform icons (`android`, `ios`, `macos`, `windows`, `web`) are still stock Flutter blue logos despite `assets/logo/capstudio_logo.png` existing in the repo.
   - Restore Windows `::SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_DEFAULT_DIRS)` (CWE-426), macOS `minSize = NSSize(width: 800, height: 500)`, Android `android:largeHeap="true"`, Linux `.desktop` + `.metainfo.xml`, and Web `coi-serviceworker.js`.
3. **Offline OFL-1.1 Fonts & Assets:**
   - Bundle SIL OFL-1.1 `NotoSansDevanagari-Variable.ttf` and `NotoSansArabic-Variable.ttf` offline (fixing `Devanagari Pro` caption rendering), deduplicate `font_catalog.json`, and wire the 8 bundled `assets/custom_stickers/` PNGs.
4. **App-Wide 12-Language L10n & RTL:** `CapStudioL10n` currently covers only 20 keys in `ContentToolsScreen`; expand app-wide with `Directionality` and locale picker.
5. **Creator NLE Shortcuts, Timeline Ergonomics & Export UX:** Add `Cmd/Ctrl+S/F/E`, `S`/`X`/`I`/`O`, `Home`/`End`, `Shift+←/→`, `Delete`, `F`, dialog-focus guard, mouse-wheel scroll/zoom, and Export output folder picker + progress sheet.
6. **On-Device AI Speech FFI, Transcription Panel & Zero-GPL Viral Clipper:** Expose `whisper_onnx`, `dtw_align`, `neural_vad`, `stt_diarization`, `tts_g2p_lipsync`, and `semantic_emoji` via C-ABI FFI; build Transcription Panel, CLDR 153-language Emoji Picker + 54-SFX audition picker, and Zero-GPL Multi-Clip Viral Clipper (Long Video → 9:16 Shorts).

## 4. Milestone 15 Execution Plan (`M15.1`–`M15.6`)
- **`M15.1`** — Live Shell Unification & Orphan Panel Wiring (`main.dart`, `pro_studio_shell.dart`, `StudioHomeDashboard`, `WordPanelScreen`, `EditorPanelsScreen`, `StudioManagerScreen`, `ExportStudioScreen`, `141/141` styles).
- **`M15.2`** — 36/36 Centralized Dart `dart:ffi` Unification + SQLite WAL `app_settings` Persistence (`CapStudioFfiBindings`, `CapStudioNativeBridge`, `CapStudioEngineService`, `capstudio-storage` Schema v2).
- **`M15.3`** — 6-Platform Branded App Icons (from `capstudio_logo.png`), OS Security Hardening & Offline OFL-1.1 Devanagari/Arabic Fonts (`android`, `ios`, `macos`, `windows`, `linux`, `web`, `assets/fonts/`).
- **`M15.4`** — Unified Liquid Glass Settings, App-Wide 12-Language L10n/RTL & Local MCP Integrations UI.
- **`M15.5`** — Pro NLE Shortcuts, Timeline Mouse-Wheel/Trim Ergonomics, Sticker/SFX/Emoji Pickers & Export Folder/Progress Sheet.
- **`M15.6`** — On-Device Speech/DTW/Diarization/TTS C-ABI FFI, Transcription Panel & Zero-GPL Multi-Clip Viral Clipper.
