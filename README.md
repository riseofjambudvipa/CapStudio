<p align="center">
  <img src="assets/logo/capstudio_logo.png" alt="CapStudio Logo" width="140" />
</p>

# 🎨 CapStudio — 100% Offline AI Caption Studio & Video Editor

CapStudio is a professional, **100% on-device, offline-first open-source AI video caption editor and shorts clipping studio**. Built with Flutter, Riverpod, Isar DB, and native media engines, it empowers content creators to generate frame-accurate animated captions, perform AI-assisted viral shorts clipping, remove awkward silences, organize multi-speaker dialogs, import custom stickers, and burn in production-grade subtitle templates — with zero cloud subscriptions, zero telemetry, and zero data leaving your machine.

> [!IMPORTANT]
> **Open-Source & Licensing:** CapStudio is a **free, open-source project** licensed under the **GNU General Public License v3 (GPL-3.0)**. It integrates copyleft and permissive open-source packages, fonts, and binaries (documented in [`CREDITS.md`](CREDITS.md)). It is designed for private on-device video creation and community contribution.

---

## 🌟 Key Subsystems & Capabilities

### 1. 🎙️ On-Device AI Speech-to-Text (`WhisperService`)
* **Desktop (Windows / macOS / Linux)**: Runs in-process native C++ FFI inference via `whisper.cpp` with real-time streaming and atomic cancellation. Falls back to `whisper-cli` subprocess when FFI is unavailable. Automatically selects AVX2 optimized binaries for modern CPUs or universal non-AVX fallbacks for legacy processors.
* **Mobile (Android / iOS)**: Runs embedded neural inference via native compiled C dynamic libraries (`libwhisper.so` on Android JNI with NEON acceleration; `whisper.xcframework` on iOS with Apple Metal support).
* **Web (Browser PWA)**: Executes client-side offline WASM (`transformers.js` / `whisper.wasm`) with on-demand Hugging Face model caching.
* **Multilingual Model Ecosystem**: Seamlessly downloads and manages official GGML universal models (`tiny`, `base`, `small`, `medium`, `large-v3-turbo`) with integrity verification.
* **Optional Cloud AI Acceleration (BYOK)**: 100% offline by default, with optional Bring Your Own Key support in Settings for OpenAI, Groq, Anthropic Claude, and OpenRouter with encrypted local key storage and zero telemetry.

### 2. ✂️ Viral Shorts Clipper & AI Silence Removal
* **AI Auto Shorts Studio**: Segmented AI tools workspace featuring Auto Shorts Clipper, Silence & Dead-Air Removal, and Smart 9:16 Vertical Reframing.
* **Viral Hook & Moment Detector**: Scans speech transcripts for opening questions, narrative 3-act story arcs, acoustic energy peaks, and speech velocity to detect and extract adaptive viral shorts with high-CTR headlines.
* **Smart Silence & Filler Word Removal**: Noise-gated audio analysis automatically detects dead pauses and speech hesitations (um, uh), enabling one-click jump-cuts and timeline ripple deletions.
* **Auto-Reframing**: Crops, blur-pillarboxes, and face-tracks landscape (16:9) footage into TikTok/Reels/Shorts vertical aspect ratio (9:16).

### 3. 🎨 Native Vector Subtitle Styling & Rendering Engine
* **120 Built-In Kinetic Caption Templates (`lib/features/editor/caption_styles/`)**: Preconfigured animation and typography templates with dedicated card previews (`StyleCardPreview`), transparent filterable grid, search bar, category filters, and full `StyleCustomizerView` customization.
* **SubStation Alpha (`.ass`) & 1:1 Frame-Export Parity**: Generates advanced ASS dialogue events with exact character-level karaoke timings (`\k`), rotation, drop shadows, borders, camera zooms (`CameraZoomCue`), and position coordinates, plus pixel-accurate frame export when needed.
* **Custom Brand Kits & Community Presets**: Save and export custom typography palettes, borders, fonts, and layout presets (`.cappreset`).
* **Retention Progress Bars**: Configurable animated retention bars (gradient, glow, height, opacity) burned directly into exported videos to maximize social media watch time.
* **Offline Typography (`232` Font Families)**: Bundles `28` designer font files (`assets/fonts/design/`), `206` studio font files (`assets/fonts/studio/`), `25` multi-script Noto language fonts (`assets/fonts/languages/`), and `1` bundled `NotoColorEmoji.ttf` (`assets/fonts/emoji/`).

### 4. 😀 Comprehensive Emoji & Custom Sticker System
* **5 Emoji Style Packs & 153 CLDR Languages (`4,498` Emojis/Language)**: Supports OpenMoji, Google Noto (Static & 3D Animated), and Microsoft Fluent UI (Static & 3D Animated) with complete 153-language CLDR keyword search (`assets/emojis/langs/*.json`, `emoji_base.json`, `locales_manifest.json`), viral bigram phrase matching, and an in-picker 153-language selector.
* **Custom Sticker Import**: Import PNG, WEBP, GIF, and JPG graphics from disk as custom overlay stickers with adjustable scaling, positioning, and animation timing.

### 5. 👥 Speaker Diarization, Audio Mastering & Local MCP Server
* **Multi-Speaker Identification**: Label speakers per chunk with custom color tags and avatars.
* **53 Studio Sound Effects (`44` WAV + `9` MP3)**: Built-in sound effects library in `assets/sfx/` with dynamic polyphonic wave synthesis fallback if asset files are absent.
* **Background Music Ducking & EBU R128 Mastering**: Automatic sidechain ducking lowers background audio during spoken dialogue alongside platform loudness presets (`-14`, `-16`, `-23 LUFS`).
* **Local MCP Server & 16 Content Tools**: Embedded JSON-RPC 2.0 MCP server (`http://127.0.0.1:56214/mcp`) exposing 16 automation tools plus 16 built-in creator tools in `ContentToolsScreen`.

### 6. 🚀 Hardware-Accelerated Video Export
* **Desktop**: Direct standalone FFmpeg subprocess isolation with GPU hardware encoder auto-detection (NVIDIA NVENC, Intel QuickSync, Apple VideoToolbox, AMD AMF).
* **Mobile**: Native hardware acceleration via `ffmpeg_kit_flutter_new`.
* **Full-Window Export Project Studio & Batch Export**: Clicking Export opens a dedicated full-window studio route (`ExportProjectStudioScreen`) with `<- Back to Editor` navigation, 2-column responsive controls, decoupled GPU hardware encoder selection, and multi-aspect-ratio Batch Export (`9:16`, `16:9`, `1:1`).
* **Complete Documentation Library (`docs/`)**: `19` core architecture, localization, audio DSP, security, and creator workflow guides indexed in [`docs/README.md`](docs/README.md).

---

## 💻 Platform Support Matrix

| Platform | Experience | Speech-to-Text | Video Rendering | Local Database |
| :--- | :--- | :--- | :--- | :--- |
| **Windows (x64 & ARM64)** | 🟢&nbsp;Native&nbsp;Desktop | Auto-detects AVX2 / No-AVX / ARM64 CLI | Static FFmpeg 9.0.2 (GyanD) | Embedded Isar DB |
| **macOS (Apple Silicon & Intel)** | 🟢&nbsp;Universal&nbsp;App | Universal Metal `whisper-cli` (arm64 & x86_64) | Static FFmpeg & FFprobe (ffbinaries) | Embedded Isar DB |
| **Linux (x86_64 & ARM64)** | 🟢&nbsp;Native&nbsp;Desktop | Auto-detects amd64 / arm64 `whisper-cli` | Static FFmpeg & FFprobe (BtbN GPL) | Embedded Isar DB |
| **Android (API 24–36)** | 🟢&nbsp;Mobile&nbsp;App | Pre-bundled `libwhisper.so` (JNI) | Embedded `FFmpegKit` | Embedded Isar DB |
| **iOS (16.0+)** | 🟢&nbsp;Mobile&nbsp;App | Pre-bundled `whisper.xcframework` | Embedded `FFmpegKit` | Embedded Isar DB |
| **Web Browser** | 🟢&nbsp;Browser&nbsp;PWA | WebAssembly (`transformers.js` on-demand) | WebAssembly (`ffmpeg.wasm`) | IndexedDB Shim |

---

## 🛠️ Installation & Development Setup

### Prerequisites
1. **Flutter SDK**: Stable channel (`3.44.0` / Dart `3.12.0`).
2. **C++ Native Toolchains**:
   - **Windows**: Visual Studio 2022 with *Desktop development with C++*.
   - **macOS / iOS**: Xcode and CocoaPods (`pod install`).
   - **Linux**: Development packages:
     ```bash
     sudo apt-get install clang cmake ninja-build pkg-config libgtk-3-dev liblzma-dev libmpv-dev mpv
     ```
   - **Android**: Android Studio, SDK Platform 34/35, NDK.

### Cloning & Running
```bash
# Clone the repository
git clone https://github.com/riseofjambudvipa/CapStudio.git
cd CapStudio

# Fetch dependencies
flutter pub get

# Run on your current desktop or connected device
flutter run
```

> [!WARNING]
> Database schema files (`word.g.dart` and `project.g.dart`) are pre-generated with critical 64-bit integer parsing patches for web and cross-platform compatibility. **Do not run `dart run build_runner build --delete-conflicting-outputs`**, as doing so overwrites these hand-crafted compatibility patches.

---

## 📦 Building & Packaging for Production

### 🖥️ Windows
* **Portable Release Build**:
  ```bash
  flutter build windows --release
  ```
* **Compile Inno Setup Installer** (outputs `CapStudio-Windows-x64-Setup.exe`):
  ```powershell
  iscc third_party/scripts/capstudio_setup.iss
  ```
* **Storage-Constrained Multi-Drive Build**:
  If primary drive `C:` is low on disk space, run the interactive multi-drive builder:
  ```powershell
  third_party/scripts/build/build_with_custom_location.bat
  ```

### 🤖 Android
* **Universal Release APK**:
  ```bash
  flutter build apk --release
  ```
* **Split ABI APKs** (arm64-v8a, armeabi-v7a, x86_64):
  ```bash
  flutter build apk --release --split-per-abi
  ```
* **Google Play App Bundle (AAB)**:
  ```bash
  flutter build appbundle --release
  ```

### 🍏 macOS & iOS
* **macOS Release**:
  ```bash
  flutter build macos --release
  ```
* **iOS Release**:
  ```bash
  flutter build ios --release --no-codesign
  ```
* **macOS / Linux Low-Storage Builder**:
  ```bash
  bash third_party/scripts/build/build_with_custom_location.sh
  ```

### 🐧 Linux
* **Debian / Ubuntu Package (`.deb`)**:
  ```bash
  flutter build linux --release
  chmod +x third_party/scripts/create_deb.sh
  ./third_party/scripts/create_deb.sh
  ```

### 🌐 Web (WASM & PWA)
* **Production WebAssembly Build**:
  ```bash
  flutter build web --wasm --release
  ```
* **Run Local Testing Server** (provides COOP/COEP isolation headers for WebAssembly multi-threading):
  ```bash
  python third_party/scripts/web/serve_web.py 8080
  ```

---

## 🚀 Release Artifacts & Multi-Architecture Matrix

CapStudio builds two distinct categories of artifacts via its unified CI/CD workflow (`.github/workflows/build.yml`):

### Category A: CapStudio Applications (Installers & App Bundles)
Complete, installable desktop and mobile applications. Desktop packages bundle static FFmpeg (`9.0.2` CI default) directly inside the application, while mobile packages compile Whisper (`v1.9.5` CI default) and FFmpeg natively into the app binaries.

| Platform & Architecture | Output Artifacts | Details |
| :--- | :--- | :--- |
| **Android**<br>`arm64-v8a`<br>`armeabi-v7a`<br>`x86_64`<br>`Universal` | • `CapStudio-Android-Universal.apk`<br>• `CapStudio-Android-arm64-v8a.apk`<br>• `CapStudio-Android-armeabi-v7a.apk`<br>• `CapStudio-Android-x86_64.apk`<br>• `CapStudio-Android.aab` | Dedicated per-ABI APK splits, Universal FAT APK for all devices, and Google Play Bundle (AAB). Built-in NDK FFmpegKit & JNI Whisper. |
| **Windows**<br>`x64` (Intel/AMD & ARM64 emulated) | • `CapStudio-Windows-x64.zip`<br>• `CapStudio-Windows-x64.msix`<br>• `CapStudio-Windows-x64-Setup.exe` | Portable ZIP, Windows Store MSIX package, and Inno Setup installer. Bundles static `ffmpeg.exe` and `ffprobe.exe` (`9.0.2`). |
| **macOS**<br>`Universal` (`arm64` + `x86_64`) | • `CapStudio-macOS-Universal.dmg` | Universal Mach-O DMG package supporting both Apple Silicon (M1–M4) and Intel Macs natively. Bundles static FFmpeg and FFprobe. |
| **Linux**<br>`x86_64` (AMD64) | • `CapStudio-Linux-x64.tar.gz`<br>• `CapStudio-Linux-x86_64.AppImage`<br>• `capstudio_${VERSION}_amd64.deb` | Portable tarball, Debian/Ubuntu package, and Universal AppImage with desktop and AppStream metadata. Bundles static FFmpeg and FFprobe. |
| **iOS**<br>`arm64` | • `CapStudio-iOS-arm64.tar.gz` | iOS hardware release bundle for 64-bit Apple mobile devices. Pre-compiles `whisper.xcframework`. |
| **Web**<br>WebAssembly / JS | • `CapStudio-Web.zip` | Architecture-independent web application distribution. Complete client-side execution; whisper model weights are cached in browser IndexedDB upon initial on-demand fetch. |

### Category B: Standalone Tool Binaries (On-Demand AI & Media Tools)
Published in release assets for offline setups or downloaded automatically by CapStudio's in-app binary downloader service:

| Platform | Whisper CLI Binaries | FFmpeg Binaries |
|---|---|---|
| **Windows** | • `whisper-cli-win-x64-avx.zip` (AVX2 / Modern CPUs)<br>• `whisper-cli-win-x64-noavx.zip` (Generic / Older CPUs)<br>• `whisper-cli-win-arm64.zip` (Snapdragon ARM64) | • `ffmpeg-windows.zip` (x64)<br>• `ffmpeg-windows-arm64.zip` (ARM64) |
| **macOS** | • `whisper-cli-mac-universal.zip` (Universal binary for Apple Silicon & Intel with Metal acceleration) | • `ffmpeg-macos.zip` (Static macOS build with ffmpeg + ffprobe) |
| **Linux** | • `whisper-cli-linux-x64.zip` (x86_64)<br>• `whisper-cli-linux-arm64.zip` (aarch64) | • `ffmpeg-linux.zip` (x86_64 ffmpeg + ffprobe)<br>• `ffmpeg-linux-arm64.zip` (aarch64 ffmpeg + ffprobe) |

---

## 🧪 Verification & Quality Standards

Before submitting PRs or generating releases, ensure all verification gates pass:

1. **Static Analysis**:
   ```bash
   flutter analyze --no-pub
   ```
2. **Automated Test Suite**:
   ```bash
   flutter test --no-pub -j 4
   ```

---

## 📄 License & Credits

* CapStudio is licensed under the **GNU General Public License v3.0 (GPLv3)**.
* See [`LICENSE`](LICENSE) for complete legal terms.
* See [`CREDITS.md`](CREDITS.md) for full attributions of open-source fonts, libraries, and emoji assets.
