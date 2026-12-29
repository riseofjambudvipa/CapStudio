# CapStudio Flutter App (`apps/capstudio_app`)

Cross-platform **Flutter 3.50.3** (`Dart 3.14.3`) studio frontend targeting **Android, iOS, macOS, Windows, Linux, and Web (JS + Wasm-ready)**.

## Key Capabilities
- **158/158 C-ABI FFI Bindings (Native) + Pure-Dart Web Runtime**: Uses conditional exports (`if (dart.library.js_interop)`) across `lib/core/ffi/`, `lib/core/platform/platform_fs.dart`, `subtitle_ffi_bridge.dart`, and `studio_project_store.dart` so native targets bind directly to `libcapstudio_bridge` via `dart:ffi` while Web compiles cleanly into a Wasm-ready release bundle with in-memory/OPFS fallback.
- **74 Creator Tools & Pro Studio Labs**: Unified studio workspace with 7 tabs, timeline, scopes, color/LUTs, audio DSP, retention pacing, multi-cam, and export studio.
- **141 Kinetic Caption Styles & 153-Language CLDR Emoji Search**: Offline gzipped CLDR index with SHA-256 asset manifest verification (`assets/asset_manifest.json`).
- **12 Locales + RTL Support**: Full localization including Arabic (`ar`) RTL and Hindi (`hi`), verified overflow-free across `120x240`, `360x640`, `1280x720`, and `1920x1080` viewports.

## Commands

```bash
# Static analysis (zero errors, zero warnings, zero infos)
dart analyze --fatal-infos --fatal-warnings .

# Run full Flutter test suite
flutter test

# Build Web release bundle
flutter build web --release
```
