# Database, Schemas & `.capstudio` Project Bundles

## 1. Isar NoSQL Persistence (`lib/core/database/`)

CapStudio stores all projects locally using `isar_community` (`^3.3.2`):
- **Native Platforms (`Windows`, `macOS`, `Linux`, `Android`, `iOS`)**: Uses the high-speed native C-FFI Isar engine stored in `AppDirs.db`.
- **Web (`Browser PWA / WASM`)**: Uses `WebDbHelper` (`web_db_helper_web.dart`) backed by browser `IndexedDB` with per-record fault isolation so a malformed entry never blocks project listing.
- **64-Bit Web Schema Hash Compatibility**: `project.g.dart` and `word.g.dart` use `int.parse('...')` for all 64-bit schema hashes so both `dart2js` and `dart2wasm` compile without 53-bit JS integer precision loss.

## 2. Portable `.capstudio` Project Bundles (`ProjectBundleService`)

`ProjectBundleService` (`lib/core/project/project_bundle_service.dart`) serializes and deserializes the complete project graph into a single `.capstudio` JSON bundle (up to `50 MB` validated ceiling):
- Project metadata, trim bounds, and video dimensions (`1..7680` clamped).
- Full `ProjectConfigSchema` (`StyleConfigSchema`, `HighlightStyleSchema`, `SubtitleConfigSchema`).
- All `WordSchema` items (with sanitized `start`/`end` timestamps, `emoji`, `emojiConfig`, `soundEffect`, `soundVolume`, `speaker`, `className`).
- Non-destructive `VideoSegmentSchema` jump-cut intervals.
- Companion studio configs: `RetentionProgressBarConfig`, `BackgroundMusicConfig`, `HookTitleConfig`, `BRollClip` list, `EditorExtendedPrefs`, and `ProjectComment` threads.
