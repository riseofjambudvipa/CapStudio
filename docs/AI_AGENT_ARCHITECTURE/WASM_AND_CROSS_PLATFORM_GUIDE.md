# WebAssembly (Wasm) & Cross-Platform Build Architecture Guide

> [!NOTE]
> **STATUS: IMPLEMENTED & VERIFIED ACROSS ALL 6 PLATFORMS (`Windows`, `macOS`, `Linux`, `Android`, `iOS`, `Web`)**

## 1. WebAssembly (`--wasm`) Architecture in CapStudio

CapStudio compiles cleanly to both JavaScript (`dart2js`) and WebAssembly (`dart2wasm`) by enforcing strict platform guards:
- **Zero `dart:html` / `dart:js` Imports**: All Web helpers (`web_download_helper_web.dart`, `waveform_web_helper_web.dart`, `video_web_helper_web.dart`, `web_db_helper_web.dart`) use modern `dart:js_interop`, `dart:js_interop_unsafe`, and `package:web`.
- **Safe `Platform.*` Guards**: Every `Platform.isWindows`, `Platform.isMacOS`, `Platform.isLinux`, `Platform.isAndroid`, and `Platform.isIOS` check in `lib/` is guarded by `!kIsWeb && ...` so Web builds never throw `Unsupported operation: Platform._operatingSystem`.
- **Web Sticker & Thumbnail Support**: `EmojiImage`, `EmojiPickerDialog`, `WordSettingsDialog`, `BRollOverlay`, and `AiThumbnailDialog` automatically detect `data:image/`, `blob:`, and `http(s):` URIs on Web and render via `Image.network` / `downloadBytesWeb`.

## 2. Isar Community Web & 64-Bit Integer Compatibility
- `third_party/isar_community/` uses `if (dart.library.js_interop)` conditional imports for Wasm compatibility.
- `lib/core/database/schemas/word.g.dart` and `project.g.dart` preserve 9 `int.parse('...')` 64-bit schema hashes so `dart2js` and `dart2wasm` compile with zero integer-literal errors.
