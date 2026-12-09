# CapStudio Script Suite Reference Manual

This directory contains the automation scripts, compiler wrappers, asset downloaders, testing helpers, and packaging tools used to build CapStudio, manage dependencies, and sync assets across all 6 supported platforms (Windows, macOS, Linux, Android, iOS, and Web).

CapStudio is licensed under the **GNU General Public License v3.0 (`GPL-3.0-only`)**. All scripts and metadata files in this repository adhere to GPL-3.0-only.

---

## 📌 Master Script Index

The suite includes automation scripts plus installer artwork assets organized across functional domains:

| Category | File Path | Target OS | Description |
| :--- | :--- | :--- | :--- |
| **Root Packaging Entrypoints** | [`capstudio_setup.iss`](capstudio_setup.iss) | Windows | Inno Setup configuration for compiling the Windows `.exe` desktop installer. |
| | [`create_deb.sh`](create_deb.sh) | Linux | Packages the Flutter Linux release bundle into a Debian/Ubuntu `.deb` installer. |
| | [`README.md`](README.md) | Cross-Platform | Master reference manual and index for the CapStudio script suite. |
| **Build & Compile (`build/`)** | [`build/build_all.sh`](build/build_all.sh) | macOS/Linux | Compiles release builds sequentially for all target operating systems. |
| | [`build/build_and_update.ps1`](build/build_and_update.ps1) | Windows | Master Developer Command Suite (clean, pub get, test suite, compile, update). |
| | [`build/build_and_update.sh`](build/build_and_update.sh) | macOS/Linux | Shell equivalent of the Master Developer Command Suite. |
| | [`build/build_ffmpeg_mobile.sh`](build/build_ffmpeg_mobile.sh) | Android/iOS | Compiles size-reduced mobile FFmpeg dynamic libraries including `libass`. |
| | [`build/build_production.ps1`](build/build_production.ps1) | Windows | Master 6-Platform Production Build & Packaging Controller. |
| | [`build/build_whisper_android.sh`](build/build_whisper_android.sh) | Android | Compiles native JNI `libwhisper.so` and `libggml.so` dynamic libraries via NDK. |
| | [`build/build_whisper_desktop_generic.ps1`](build/build_whisper_desktop_generic.ps1) | Windows | Compiles fallback generic (non-AVX2) static builds of `whisper-cli.exe`. |
| | [`build/build_whisper_ios.sh`](build/build_whisper_ios.sh) | iOS | Compiles iOS static libraries and outputs `whisper.xcframework`. |
| | [`build/build_with_custom_location.bat`](build/build_with_custom_location.bat) | Windows | Interactive multi-drive build launcher for storage-constrained environments. |
| | [`build/build_with_custom_location.sh`](build/build_with_custom_location.sh) | macOS/Linux | Shell multi-drive builder for storage-constrained Unix environments. |
| | [`build/compile_whisper_shared.ps1`](build/compile_whisper_shared.ps1) | Windows | Compiles whisper.cpp as a shared dynamic library (`whisper.dll`) and companion DLLs for FFI. |
| | [`build/compile_whisper_shared.sh`](build/compile_whisper_shared.sh) | macOS/Linux | Compiles whisper.cpp as shared dynamic libraries (`.dylib`/`.so`) for FFI. |
| | [`build/compile_whisper_windows.ps1`](build/compile_whisper_windows.ps1) | Windows | Compiles local `whisper-cli.exe` statically from local submodule source. |
| | [`build/notarize_macos.sh`](build/notarize_macos.sh) | macOS | Automates deep-signing, Apple notarization, and DMG stapling. |
| | [`build/package_whisper_windows.ps1`](build/package_whisper_windows.ps1) | Windows | Builds and packages AVX2 and No-AVX `whisper-cli.exe` releases with SHA-256. |
| **Certificates & MSIX (`certificate/`)** | [`certificate/windows/create_cert.ps1`](certificate/windows/create_cert.ps1) | Windows | Generates self-signed Authenticode certificate for local MSIX development. |
| | [`certificate/windows/install_msix_cert.ps1`](certificate/windows/install_msix_cert.ps1) | Windows | Installs self-signed MSIX Authenticode certificate into the Trusted Root Store. |
| **Setup & Asset Synthesis (`setup/`)** | [`setup/generate_android_keystore.ps1`](setup/generate_android_keystore.ps1) | Windows | Generates release keystore & prints GitHub Actions secret base64. |
| | [`setup/generate_android_keystore.sh`](setup/generate_android_keystore.sh) | macOS/Linux | Bash equivalent for Android release keystore generation. |
| | [`setup/download_whisper_model.sh`](setup/download_whisper_model.sh) | macOS/Linux | Downloads Whisper GGML model files from Hugging Face into `assets/models/`. |
| | [`setup/download_whisper_source.ps1`](setup/download_whisper_source.ps1) | Windows | Downloads the whisper.cpp source zip for offline local compile setups. |
| | [`setup/generate_sfx.dart`](setup/generate_sfx.dart) | Cross-Platform | Synthesizes/Pre-bakes the built-in wav sound effects into `assets/sfx/`. |
| | [`setup/generate_stickers.py`](setup/generate_stickers.py) | Cross-Platform | Generates custom graphic sticker presets into `assets/custom_stickers/`. |
| **Web & WASM Development (`web/`)** | [`web/serve_web.py`](web/serve_web.py) | Cross-Platform | Local HTTP server with COOP/COEP headers for testing Web WASM threads. |
| **Font Fetchers (`fonts/`)** | [`fonts/download_fonts.ps1`](fonts/download_fonts.ps1) | Windows | Downloads standard stylish design fonts into `assets/fonts/design/`. |
| | [`fonts/download_fonts.sh`](fonts/download_fonts.sh) | macOS/Linux | Shell equivalent to download standard design fonts. |
| | [`fonts/download_cjk.ps1`](fonts/download_cjk.ps1) | Windows | Downloads Chinese, Japanese, and Korean (CJK) language fonts into `assets/fonts/languages/`. |
| | [`fonts/download_cjk_full.ps1`](fonts/download_cjk_full.ps1) | Windows | Downloads a wider set of CJK fonts for comprehensive glyph coverage. |
| **Emoji Tooling (`emoji/`)** | [`emoji/analyze_packs.py`](emoji/analyze_packs.py) | Cross-Platform | Audits emoji pack completeness, JSON integrity, and file counts. |
| | [`emoji/categorize_emojis.py`](emoji/categorize_emojis.py) | Cross-Platform | Categorizes emoji sets into standard groups. |
| | [`emoji/convert_noto_gif_to_apng.py`](emoji/convert_noto_gif_to_apng.py) | Cross-Platform | Converts animated Noto GIF emojis to APNG format using FFmpeg. |
| | [`emoji/inspect_digit_files.py`](emoji/inspect_digit_files.py) | Cross-Platform | Inspects numeric and symbol emoji file mappings. |
| | [`emoji/reorganize_emoji_packs.py`](emoji/reorganize_emoji_packs.py) | Cross-Platform | Reorganizes and normalizes pack directory layouts into category folders. |
| | [`emoji/verify_emoji_categories.py`](emoji/verify_emoji_categories.py) | Cross-Platform | Validates emoji pack integrity against category manifests. |
| | [`emoji/keyword/generate_emoji_index.py`](emoji/keyword/generate_emoji_index.py) | Cross-Platform | Generates multi-language search indices from `emoji_base.json`. |
| | [`emoji/keyword/generate_emoji_registry.py`](emoji/keyword/generate_emoji_registry.py) | Cross-Platform | Compiles emoji keyword registry Dart code from CLDR catalogs. |
| | [`emoji/keyword/pretty_print_emoji_files.py`](emoji/keyword/pretty_print_emoji_files.py) | Cross-Platform | Formats and validates emoji mapping files. |
| **Update & Sync (`update/`)** | [`update/update_binaries.ps1`](update/update_binaries.ps1) | Windows | Audits CPU capabilities (AVX2) and downloads/repairs required CLI binaries. |
| | [`update/update_binaries.sh`](update/update_binaries.sh) | macOS/Linux | Shell-based CLI setup and permissions manager (`chmod +x`). |
| | [`update/update_mobile_dependencies.ps1`](update/update_mobile_dependencies.ps1) | Windows | Syncs compiled mobile library targets to Gradle/CocoaPods. |
| | [`update/update_mobile_dependencies.sh`](update/update_mobile_dependencies.sh) | macOS/Linux | Shell equivalent to sync compiled mobile libraries into Flutter targets. |
| **Installer Artwork (`installer_assets/`)** | [`installer_assets/wizard_large.bmp`](installer_assets/wizard_large.bmp) | Windows | Inno Setup 164×314 sidebar branding bitmap for Windows desktop installer. |
| | [`installer_assets/wizard_small.bmp`](installer_assets/wizard_small.bmp) | Windows | Inno Setup 55×55 header branding icon bitmap for Windows desktop installer. |

---

## 📖 Detailed Script Manual

### 📦 1. Root Packaging Entrypoints

#### Windows Inno Setup Installer (`capstudio_setup.iss`)
An Inno Setup 6+ script that compiles the standalone production Windows desktop setup executable (`CapStudio-Windows-x64-Setup.exe`).
- Packages the Flutter Windows release bundle and precompiled sidecar binaries (`bin/ffmpeg.exe`, `bin/ffprobe.exe`, and `bin/whisper-cli.exe`).
- High-DPI modern wizard UI with multilingual support across 8 languages (English, French, German, Spanish, Japanese, Russian, Brazilian Portuguese, Italian).
- Automatically registers `.capstudio` project bundles and `.cappreset` style presets, plus an optional Explorer right-click context menu (*"Edit Captions with CapStudio"*) for video files.
- Registers `App Paths` (`capstudio.exe` in Windows Run dialog) and enforces running application process mutex checking (`CapStudioAppMutex`).
- Installs application files to `{autopf}\CapStudio` (64-bit Program Files) and cleans roaming user caches in `{userappdata}\CapStudio`.
- Configures start menu shortcuts, uninstaller registry entries, and metadata compliant with `GPL-3.0-only`.

#### Debian Linux Packager (`create_deb.sh`)
Automates building Debian/Ubuntu `.deb` installer packages.
- Compiles the Flutter Linux bundle into `/opt/capstudio`.
- Sets up launch wrapper `/usr/bin/capstudio` with proper `LD_LIBRARY_PATH` resolution.
- Installs official AppStream 0.16 specification (`/usr/share/metainfo/com.capstudio.app.metainfo.xml`) for GNOME Software and KDE Discover.
- Registers custom FreeDesktop MIME types (`/usr/share/mime/packages/capstudio.xml`) for `.capstudio` and `.cappreset` files.
- Triggers `update-desktop-database`, `update-mime-database`, and `gtk-update-icon-cache` in `postinst` and `postrm`.
- Creates standard FreeDesktop desktop entry (`/usr/share/applications/capstudio.desktop`) and installs icons into `/usr/share/icons/hicolor/`.
- Uses `mktemp -d` staging with trap cleanup and marks companion binaries in `bin/` with executable permissions.

---

### ⚙️ 2. Platform Compilation & FFI Tooling (`build/`)

#### Sequential Multi-Platform Builder (`build/build_all.sh`)
Sequentially builds Flutter targets across all operating systems.
- Verifies host platform before invoking platform-specific compilers (e.g. skips Windows/iOS builds on Linux hosts).
- Runs static analysis and the automated test suite before initiating compilation.

#### Multi-Drive Custom Build Launcher (`build/build_with_custom_location.bat` & `.sh`)
Interactive build launcher for disk-space constrained developer environments.
- Automatically queries available free storage across all local disk partitions.
- Allows relocating Gradle caches, Flutter intermediates, and build output directories to secondary drives (e.g. `D:\`, `E:\`, or `/mnt/fast`).
- Automatically verifies prerequisite build tools (`flutter`, Java, Android SDK) and handles memory options (`-Xmx4G`).

#### Master Developer Command Suite (`build/build_and_update.ps1` & `.sh`)
Interactive terminal dashboard for common developer workflows:
1. `Clean & Fetch Dependencies` (`flutter clean && flutter pub get`)
2. `Run Verification Checks` (`flutter analyze` and `flutter test`)
3. `Build Android Debug/Release APKs`
4. `Build Windows Desktop Executable`
5. `Compile Local Whisper CLI / Shared FFI Libraries`
6. `Update whisper.cpp Native Submodule`

#### Production Build Controller (`build/build_production.ps1`)
Orchestrates multi-platform production builds with strict exit code checking:
- Verifies FFI dynamic libraries, bundles FFmpeg binaries, and compiles Inno Setup installers.
- Generates Android `.aab` production bundles and split-per-ABI `.apk` files.
- Builds Web production WASM bundles with offline caching headers.

#### Mobile FFmpeg Customizer (`build/build_ffmpeg_mobile.sh`)
Compiles a size-optimized custom build of FFmpeg with `libass` subtitle burning for mobile platforms.
- Compiles with `--enable-gpl --enable-libass --enable-freetype --enable-fribidi --enable-harfbuzz --enable-fontconfig`.
- Outputs Android `.aar` libraries and iOS `.xcframework` bundles.

#### Android NDK Whisper Compiler (`build/build_whisper_android.sh`)
Compiles native JNI dynamic libraries for Android using the Android NDK toolchain (`CMake -S ... -B ...`).
- Targets `arm64-v8a`, `armeabi-v7a`, and `x86_64`.
- Copies `libwhisper.so` and companion `libggml*.so` libraries into `android/app/src/main/jniLibs/`.

#### Apple Framework Builder (`build/build_whisper_ios.sh`)
Builds universal iOS static libraries (`libwhisper.a` + `libggml.a`) for physical devices and simulators.
- Combines architectures with `libtool -static` and outputs `ios/whisper_xcframework/whisper.xcframework`.

#### Shared Library Compilers (`build/compile_whisper_shared.ps1` & `.sh`)
Compiles `whisper.cpp` as a dynamic shared library for Flutter FFI runtime binding:
- **Windows (`.ps1`)**: Probes CPU AVX2 instructions, compiles `whisper.dll` and companion `ggml*.dll` libraries, and copies them to `windows/runner/`.
- **macOS/Linux (`.sh`)**: Compiles `libwhisper.dylib` / `libwhisper.so` and copies them into the desktop runner directories.

#### Local Windows CLI Compiler (`build/compile_whisper_windows.ps1`)
Compiles `whisper-cli.exe` statically from the local Git submodule using MSVC and installs it directly into CapStudio's application data directory (`%APPDATA%\CapStudio\bin\`).

#### Fallback Generic Whisper CLI Compiler (`build/build_whisper_desktop_generic.ps1`)
Compiles a non-AVX2 compatible `whisper-cli.exe` fallback binary for legacy Pentium/Celeron processors.
- Generates release `.zip` archives with official license attribution and computes `.sha256` checksums.

#### Multi-Target Windows Packager (`build/package_whisper_windows.ps1`)
Builds both AVX2-optimized and No-AVX fallback binaries in a single execution pipeline, bundles `LICENSE.txt`, and generates SHA-256 release checksums ready for GitHub Releases distribution.

#### macOS Code Signing & Notarization (`build/notarize_macos.sh`)
Automates the macOS code signing, notarization, and stapling process:
- Validates Developer ID certificates in Keychain.
- Deep-signs embedded frameworks, dylibs, and auxiliary CLI binaries (`ffmpeg`, `whisper-cli`).
- Packages the signed `.app` into a DMG, submits it to Apple's Notary Service via `xcrun notarytool`, and staples the notarization ticket.

---

### 🔑 3. Release Keystores & MSIX Certificates (`setup/` & `certificate/windows/`)

#### Android Keystore Generator (`setup/generate_android_keystore.ps1` & `.sh`)
Generates a secure RSA 2048-bit Android release signing keystore:
- Outputs `android/app/capstudio-release.jks`.
- Generates `android/key.properties` with safe file permissions (`chmod 600` on Unix).
- Encodes the keystore in Base64 for easy configuration in GitHub Actions CI secrets.

#### MSIX Development Certificate Generator (`certificate/windows/create_cert.ps1`)
Generates a 10-year self-signed Authenticode certificate (`CN=CapStudio, O=Local AI, C=IN`) for Windows MSIX app package signing.
- Checks Administrator elevation.
- Reads password from `$env:CAPSTUDIO_CERT_PASSWORD` (configured as `capstudio-release-cert` in GitHub Actions CI and `install_msix_cert.ps1`).
- Exports both `capstudio_cert.pfx` and `CapStudio-MSIX-Certificate.cer`.
- Automatically installs the certificate into both `LocalMachine\TrustedPeople` and `LocalMachine\Root` stores for zero-warning local testing.

#### MSIX Authenticode Certificate Installer (`certificate/windows/install_msix_cert.ps1`)
Installs the self-signed developer certificate into the Windows `LocalMachine\Root` and `LocalMachine\TrustedPeople` stores.
- Requires Administrator elevation.
- Automatically locates the adjacent `capstudio_cert.pfx`.
- Allows testing local Windows MSIX packages without SmartScreen installation blocks.

---

### 🛠️ 4. Setup, Model Download & Asset Synthesis (`setup/`)

#### Whisper GGML Model Downloader (`setup/download_whisper_model.sh`)
Downloads pre-quantized GGML Whisper model weights directly from the official Hugging Face repository into `assets/models/`:
```bash
./third_party/scripts/setup/download_whisper_model.sh [tiny | base | small | medium | large-v3-turbo]
```
- Validates model name arguments against supported architectures.
- Uses `curl -f -L` with HTTP error trapping and verifies non-zero byte payloads.

#### Whisper Source Downloader (`setup/download_whisper_source.ps1`)
Fetches and extracts the official `whisper.cpp` release source archive from GitHub into `third_party/whisper.cpp` when Git submodules are unavailable, firewalled, or uninitialized.
- Cleans stale destination directories before extraction to prevent nested folders.

#### Procedural Audio Synthesizer (`setup/generate_sfx.dart`)
Generates the 44 built-in UI and animation sound effects (click, pop, whoosh, ding) without external audio libraries.
- Implements direct trigonometric wave synthesis (sine waves, pitch envelopes, noise burst modulation).
- Writes standard 44.1 kHz 16-bit PCM `.wav` files into `assets/sfx/`.

#### Sticker Asset Generator (`setup/generate_stickers.py`)
Generates pre-bundled decorative stickers into `assets/custom_stickers/`.
- Requires Python 3 with Pillow (`pip install pillow`).
- Renders colored graphical badges and shapes with anti-aliasing for video caption callouts.

---

### 🌐 5. Web & WASM Development (`web/`)

#### Local WASM Dev Server (`web/serve_web.py`)
Lightweight Python HTTP server configured with Cross-Origin Opener Policy (`COOP: same-origin`) and Cross-Origin Embedder Policy (`COEP: require-corp`) headers.
- Crucial for testing Web WASM multithreading and `SharedArrayBuffer` in modern browsers.
- Usage: `python third_party/scripts/web/serve_web.py [port]` (defaults to port 8080).
- Dynamically resolves `build/web` from repository root and provides an automated test snapshot receiver endpoint (`/save_snapshot`).

---

### 🔤 6. Typography & Font Fetchers (`fonts/`)

#### Design Fonts Downloader (`fonts/download_fonts.ps1` & `.sh`)
Downloads the 27 curated open-source creative design fonts (Montserrat, Bebas Neue, Outfit, Anton, Raleway, Space Grotesk, etc.) from Google Fonts into `assets/fonts/design/` and 21 Noto language fonts into `assets/fonts/languages/`. Validates size thresholds (25 KB design, 80 KB lang) and enforces strict non-zero exit codes on failures.

#### CJK Language Fonts Downloader (`fonts/download_cjk.ps1`)
Downloads high-quality Noto Sans Chinese, Japanese, and Korean (CJK) language fonts from official Google Noto mirrors into `assets/fonts/languages/`. Validates that every downloaded font exceeds 15 MB in size, with support for `-Help` and `-Force`.

#### Comprehensive CJK Language Fonts Downloader (`fonts/download_cjk_full.ps1`)
Downloads full-coverage regional CJK fonts (Simplified Chinese `SC`, Traditional Chinese `TC`, Japanese `JP`, and Korean `KR`) into `assets/fonts/languages/` to guarantee frame-accurate rendering of localized Asian subtitles. Validates files against a >15 MB threshold with `-Help` and `-Force`.

---

### 😀 7. Emoji Tooling & Analysis (`emoji/`)

#### Emoji Pack Auditor (`emoji/analyze_packs.py`)
Validates the structural integrity and image file availability across all 5 emoji packs.
- Reads `assets/emojis/emoji_base.json` (ground truth).
- Verifies all 11,164 images across Google Noto, Microsoft FluentUI, and OpenMoji packs.

#### Emoji Categorizer (`emoji/categorize_emojis.py`)
Ingests `assets/emojis/emoji_base.json` and maps individual emoji image assets into the 9 canonical Unicode category folders. Supports `--pack` selection and `--execute` for physical reorganization.

#### Noto GIF to APNG Converter (`emoji/convert_noto_gif_to_apng.py`)
Converts animated GIF emoji assets to modern lossless Animated PNG (`APNG`) format using multi-threaded FFmpeg processes. Supports `--source-dir`, `--target-dir`, `--workers`, `--compression`, and `--force`.

#### Pack Directory Normalizer (`emoji/reorganize_emoji_packs.py`)
Reorganizes flat emoji pack directories into category-partitioned folder hierarchies while maintaining backwards compatibility with `EmojiService`. Runs in safe dry-run mode by default; requires explicit `--execute` to perform moves and supports `--pack` filtering.

#### Emoji Category Verifier (`emoji/verify_emoji_categories.py`)
Audits physically partitioned emoji files against the `emoji_base.json` master database to detect unmapped or miscategorized glyphs. Supports `--pack`, `--quiet`, and structured `--json` output for CI/CD test automation.

#### Digit File Inspector (`emoji/inspect_digit_files.py`)
Analyzes ASCII digit emoji files (`0030`-`0039`) and verifies keycap variation selector mapping (`-fe0f-20e3`). Supports `--base-json` and `--objects-dir`.

#### Emoji Search Index Generator (`emoji/keyword/generate_emoji_index.py`)
Generates `index.json`, `search_index.json`, and individual unicode detail files from `emoji_base.json`. Supports `--emojis-dir`, `--output-dir`, and `--base-json`.

#### Multilingual Emoji Registry Compiler (`emoji/keyword/generate_emoji_registry.py`)
Ingests `emoji_base.json` and 17 local language dictionaries (`assets/emojis/langs/*.json`) to generate compiled Dart registries (`emoji_data_registry.dart` and `emoji_search_index.dart`). Supports `--emojis-dir`, `--output-dir`, and safe quote escaping.

#### Emoji JSON Formatter (`emoji/keyword/pretty_print_emoji_files.py`)
Beautifies and validates `emoji_base.json` and all localized language JSON dictionaries. Supports `--base-only`, `--langs-only`, `--file`, and sets non-zero exit codes on failure.

---

### 🔄 8. Dependency & Binary Management (`update/`)

#### Binary Setup & Repair Utility (`update/update_binaries.ps1` & `.sh`)
Verifies CPU instruction capabilities (AVX2 vs. non-AVX) and downloads or copies precompiled FFmpeg (`ffmpeg`, `ffprobe`) and Whisper CLI executables into application binary directories (`%APPDATA%\CapStudio\bin\` or `~/.local/share/CapStudio/bin/`).

#### Mobile Native Dependency Synchronizer (`update/update_mobile_dependencies.ps1` & `.sh`)
Synchronizes compiled native libraries (`.so`, `.aar`, `.xcframework`) from build output directories into Android Gradle and iOS CocoaPods project trees.

---

### 🎨 9. Installer Artwork & Assets (`installer_assets/`)

#### Windows Inno Setup Graphics (`installer_assets/wizard_large.bmp` & `wizard_small.bmp`)
Branded visual assets embedded into the Inno Setup Windows installer compiler (`capstudio_setup.iss`):
- `wizard_large.bmp`: 164×314 24-bit bitmap displayed along the left sidebar of the welcome and finish wizard pages.
- `wizard_small.bmp`: 55×55 24-bit bitmap displayed in the upper-right corner of standard wizard pages.

---

## 🛠️ Contributor & AI Agent Synchronization Contract

Whenever a contributor or AI agent modifies, adds, or removes a script in `third_party/scripts/`:

1. **Path Resolution Rule**:
   - **NEVER hardcode absolute file paths or drive letters** (e.g. `C:\`, `A:\`, `/home/...`, `/Users/...`).
   - Dynamically anchor all paths to the repository root using `$PSScriptRoot`, `BASH_SOURCE[0]`, `os.path.dirname(__file__)`, or `Platform.script`.

2. **Dynamic Test References Rule**:
   - **NEVER hardcode brittle static test numbers or file counts** in script output messages, menus, or documentation.
   - Use dynamic descriptions (e.g., "Running full automated test suite (`flutter test`)") to ensure zero documentation drift as the test suite expands.

3. **Mandatory Documentation Synchronization**:
   - Update the **Master Script Index** table and **Detailed Script Manual** in this file (`third_party/scripts/README.md`).
   - Synchronize `.agents/skills/multi-platform-ci/SKILL.md` and `AGENTS.md`.

4. **License Compliance**:
   - All scripts must remain fully open source and state **GNU GPL v3.0 (`GPL-3.0-only`)**.
