---
name: multi-platform-ci
description: >-
  Runbook and reference for CapStudio's GitHub Actions build matrix, multi-architecture packaging,
  signing scripts, and release distribution pipeline.
---

# Multi-Platform CI/CD Build & Release Runbook

CapStudio builds, tests, packages, and distributes binaries across 6 operating platforms and both x64 and ARM64 architectures via unified GitHub Actions pipelines (`.github/workflows/build.yml`). CapStudio is licensed under **GNU GPL v3.0 (`GPL-3.0-only`)**.

---

## 1. Workflow Structure & Triggers

The primary build pipeline is triggered via `workflow_dispatch` with granular control toggles:
- **Pipeline Controls**:
  - `create_release` (`bool`): Compiles deliverables and attaches artifacts to GitHub Releases.
  - `tag_name` (`string`): Target release tag identifier (e.g., `v1.2.0` or `test`).
  - `run_tests` (`bool`): Determines whether the pre-build validation job executes.
- **Pre-Build Validation Job (`analyze_and_test`)**:
  - When `run_tests=true`, this job runs **FIRST** before any platform build matrix jobs trigger.
  - Executes `flutter analyze` and `flutter test` across the full automated test suite.
  - Any test failure or lint error fails the workflow before costly multi-platform builds spin up.
- **Platform Matrix Toggles**: `build_windows`, `build_android`, `build_web`, `build_macos`, `build_linux`, `build_ios`, `build_whispers`, `pack_ffmpeg`, `pack_source_code`.

---

## 2. Platform Packaging Specifications

### 1. Windows Desktop (`windows-latest`)
- **Deliverables**:
  - `CapStudio-Windows-x64.zip`: Portable standalone directory package.
  - `CapStudio-Windows-x64-MSIX-Bundle.zip`: Windows App Package bundle supporting 12 languages, `capstudio` execution alias, `capstudio://` protocol activation, and `.capstudio`/`.cappreset` file extensions (`pubspec.yaml`).
  - `CapStudio-Windows-x64-Setup.exe`: Professional Inno Setup installer package (`third_party/scripts/capstudio_setup.iss`) with multilingual support (8 languages), high-DPI scaling, running process mutex detection (`CapStudioAppMutex`), `App Paths` registry integration, Explorer video context menus, and `.capstudio` file associations.
- **Dependencies**: Static FFmpeg essentials (`ffmpeg.exe`, `ffprobe.exe`, `9.0.2` CI default) and Whisper CLI (`v1.9.5` CI default).

### 2. Linux Desktop (`ubuntu-24.04`)
- **Deliverables**:
  - `CapStudio-Linux-amd64.deb`: Debian/Ubuntu package with Freedesktop desktop entry, icon hierarchy, custom MIME type registration (`application/x-capstudio`), AppStream metadata, and cache hooks (`third_party/scripts/create_deb.sh`).
  - `CapStudio-Linux-x64.tar.gz`: Portable binary tarball for RedHat/Arch/openSUSE.
  - `CapStudio-Linux-x86_64.AppImage`: Standalone AppImage with official AppStream 0.16 specification (`linux/com.capstudio.app.metainfo.xml`).
- **Dependencies**: Bundled static amd64 FFmpeg and FFprobe (from official BtbN builds) and fontconfig integration.

### 3. macOS Desktop (`macos-14` Apple Silicon runner)
- **Deliverables**:
  - `CapStudio-macOS-Universal.dmg`: Universal Fat DMG supporting Apple Silicon (M1-M4) and Intel (x86_64) with custom volume naming (`-volname "CapStudio"`), `/Applications` symlink, and Gatekeeper onboarding guide.
- **Code Signing, Document Types & Entitlements**:
  - Registered `CFBundleDocumentTypes` and `UTExportedTypeDeclarations` for `.capstudio` project bundles and `.cappreset` presets, plus `capstudio://` custom URL scheme.
  - Categorized under `public.app-category.video`.
  - Ad-hoc code signed via `codesign --force --deep --sign - CapStudio.app`.
  - App Sandbox is explicitly disabled (`com.apple.security.app-sandbox=false`) in both `DebugProfile.entitlements` and `Release.entitlements` to allow spawning child processes (`ffprobe`, `ffmpeg`, `whisper-cli`, `sysctl`) and media engine subprocesses without sandbox violation crashes.
  - Hardened runtime flags enabled: `com.apple.security.cs.allow-jit`, `com.apple.security.cs.allow-unsigned-executable-memory`, and `com.apple.security.cs.disable-library-validation` for `media_kit` (libmpv) and Isar FFI.
- **Dependencies**: Static `ffmpeg` and `ffprobe` binaries bundled into `CapStudio.app/Contents/Resources/bin/` sourced from GitHub Releases CDN (`ffbinaries-prebuilt` v6.1 to eliminate `evermeet.cx` HTTP 429 rate limits), and native Metal Whisper bindings.

### 4. Android Mobile (`ubuntu-24.04`)
- **Deliverables**:
  - `CapStudio-Android-Universal.apk`: Universal Fat APK covering all hardware ABIs.
  - `CapStudio-Android-arm64-v8a.apk`: Modern 64-bit ARM devices.
  - `CapStudio-Android-armeabi-v7a.apk`: 32-bit legacy devices.
  - `CapStudio-Android-x86_64.apk`: Chromebooks and Android Studio emulators.
  - `CapStudio-Android.aab`: Optimized Google Play Store App Bundle.
- **Toolchain & System Integration**:
  - Android NDK `28.2.13676358` (`r28b`), `splits.abi` enabled, `org.gradle.vfs.watch=false`.
  - Android 12+ (API 31+) SplashScreen API integration via `values-v31/styles.xml` to prevent launch flash.
  - Intent filters for direct opening of `.capstudio` project bundles, `.cappreset` files, and `capstudio://` deep links.

### 5. iOS Mobile (`macos-14`)
- **Deliverables**:
  - `CapStudio-iOS.ipa`: Packaged iOS application archive.
  - `CapStudio-iOS-arm64.tar.gz`: Un-codesigned `Runner.app` archive for ad-hoc re-signing or AltStore/TrollStore.
- **System Integration**:
  - Uniform Type Identifiers (UTI) and document types for `.capstudio` and `.cappreset` files with AirDrop and Files app document sharing support.
  - Pre-compiles `third_party/whisper.cpp` into universal `whisper.xcframework` using `third_party/scripts/build/build_whisper_ios.sh`.

### 6. Web Application (`ubuntu-24.04`)
- **Deliverables**:
  - `CapStudio-Web.zip`: Compiled CanvasKit/WASM web application bundle built with `--no-wasm-dry-run`.
- **WASM & Branding Polish**:
  - High-performance branded splash loader in `web/index.html` preventing blank screen delays during WASM initialization.
  - Open Graph (`og:*`) and Twitter Card (`twitter:*`) social sharing metadata.
  - Multi-action PWA shortcuts in `manifest.json` ("New Caption Project", "Open Video Editor").
  - Database engine: `WebDbHelper` transparently backs client-side IndexedDB persistence.
  - Multithreading: `coi-serviceworker.js` provides cross-origin isolation (COOP/COEP headers) required for `SharedArrayBuffer`.
  - Deployment rules: Pre-configured headers in `netlify.toml`, `vercel.json`, and `nginx_headers.conf`.
- **Model Distribution**: Excludes 75 MB native models; browser dynamically downloads ONNX weights via Hugging Face.

### 7. Standalone Binaries (Category B)
- **Whisper CLI**:
  - Windows: AVX2, No-AVX, and ARM64 builds (`whisper-cli-win-*.zip`).
  - macOS: Universal Metal accelerated binary (`whisper-cli-mac-universal.zip`). Runs in parallel with Windows/Linux jobs.
  - Linux: x64 and ARM64 binaries (`whisper-cli-linux-*.zip`).
- **FFmpeg Binaries**:
  - Windows: x64 (GyanD), ARM64 (BtbN GPL).
  - macOS: Universal `ffmpeg` + `ffprobe` bundle (`ffbinaries-prebuilt` v6.1 GitHub CDN).
  - Linux: amd64 and aarch64 (BtbN GPL `ffmpeg` + `ffprobe`).

---

## 3. Automation & Maintenance Scripts (`third_party/scripts/`)

Project maintenance, compilation, and asset pipelines are orchestrated by the automation scripts and installer artwork documented in [`third_party/scripts/README.md`](../../../third_party/scripts/README.md):

- **Root Packaging Entrypoints (3 files)**:
  - `capstudio_setup.iss`: Inno Setup installer script for Windows x64 desktop setup (`CapStudio-Windows-x64-Setup.exe`).
  - `create_deb.sh`: Debian/Ubuntu `.deb` installer packager with FreeDesktop desktop entries and icon staging.
  - `README.md`: Master reference manual and index for all scripts and installer assets.

- **Build & Compilation (15 scripts in `build/`)**:
  - `build_all.sh`: Compiles release builds sequentially across target platforms.
  - `build_and_update.ps1` & `.sh`: Master Developer Command Suite (clean, test suite, compile, binary update).
  - `build_ffmpeg_mobile.sh`: Compiles stripped mobile FFmpeg dynamic libraries with `libass` support.
  - `build_production.ps1`: Master 6-platform production build and packaging controller.
  - `build_whisper_android.sh`: Compiles native JNI `libwhisper.so` and `libggml.so` libraries for all 4 Android ABIs via NDK.
  - `build_whisper_desktop_generic.ps1`: Compiles fallback generic (non-AVX2) static builds of `whisper-cli.exe`.
  - `build_whisper_ios.sh`: Compiles iOS static libraries and packages `whisper.xcframework`.
  - `build_with_custom_location.bat` & `.sh`: Interactive multi-drive build launchers for storage-constrained environments.
  - `compile_whisper_shared.ps1` & `.sh`: Compiles `whisper.cpp` as shared dynamic libraries (`whisper.dll`, `.dylib`, `.so`) for Dart FFI.
  - `compile_whisper_windows.ps1`: Compiles static MSVC `whisper-cli.exe` with AVX2 and non-AVX fallback flags.
  - `notarize_macos.sh`: Submits macOS applications to Apple Notary Service and staples notarization tickets to DMGs.
  - `package_whisper_windows.ps1`: Packages AVX2 and No-AVX `whisper-cli.exe` release archives with SHA-256 manifests.

- **Release Keystores & MSIX Certificates (`setup/` & `certificate/windows/`)**:
  - `generate_android_keystore.ps1` & `.sh`: Generates release signing keystores (`android/app/capstudio-release.jks`) and prints base64 secrets for CI.
  - `create_cert.ps1` (in `certificate/windows/`): Dynamically generates self-signed Authenticode certificate (`CapStudio-MSIX-Certificate.cer`) and exports `capstudio_cert.pfx` using `$env:CAPSTUDIO_CERT_PASSWORD`.
  - `install_msix_cert.ps1` (in `certificate/windows/`): Installs self-signed Authenticode certificate for MSIX packaging into `LocalMachine\TrustedPeople` and `LocalMachine\Root`.

- **Setup, Models & Asset Synthesis (4 scripts in `setup/`)**:
  - `download_whisper_model.sh`: Downloads Whisper GGML model files (`tiny` to `large-v3-turbo`) from Hugging Face into `assets/models/`.
  - `download_whisper_source.ps1`: Fetches and extracts `whisper.cpp` release source when submodules are unavailable.
  - `generate_sfx.dart`: Trigonometrically synthesizes built-in 44.1 kHz WAV sound effects into `assets/sfx/`.
  - `generate_stickers.py`: Generates custom sticker graphic presets into `assets/custom_stickers/`.

- **Web & WASM Development (1 script in `web/`)**:
  - `serve_web.py`: Lightweight Python HTTP dev server with `COOP: same-origin` and `COEP: require-corp` headers for WASM.

- **Installer Artwork & Assets (2 files in `installer_assets/`)**:
  - `wizard_large.bmp`: 164×314 Inno Setup sidebar bitmap for welcome/finish installer pages.
  - `wizard_small.bmp`: 55×55 Inno Setup top-right header branding icon bitmap.

- **Font Fetchers (4 scripts in `fonts/`)**:
  - `download_fonts.ps1` & `.sh`: Batch downloaders for Google design typography into `assets/fonts/design/`.
  - `download_cjk.ps1` & `download_cjk_full.ps1`: Downloads Noto CJK language fonts into `assets/fonts/languages/`.

- **Emoji Tooling & Analysis (9 scripts in `emoji/`)**:
  - `analyze_packs.py`: Audits emoji pack completeness, JSON integrity, and image file availability.
  - `categorize_emojis.py`: Ingests Unicode emoji database and categorizes emojis into standard groups.
  - `convert_noto_gif_to_apng.py`: Converts animated Noto GIF emojis to APNG format using FFmpeg.
  - `inspect_digit_files.py`: Audits digit and keycap emoji mappings across packs.
  - `reorganize_emoji_packs.py`: Normalizes pack directory layouts into category folders.
  - `verify_emoji_categories.py`: Validates emoji pack integrity against category manifests.
  - `keyword/generate_emoji_index.py`: Generates multi-language search indices from `emoji_base.json`.
  - `keyword/generate_emoji_registry.py`: Compiles emoji keyword registry Dart code from CLDR catalogs.
  - `keyword/pretty_print_emoji_files.py`: Formats and validates emoji mapping files.

- **Update & Sync (4 scripts)**:
  - `update_binaries.ps1` & `.sh`: Audits CPU capabilities (AVX2) and downloads/repairs required CLI binaries.
  - `update_mobile_dependencies.ps1` & `.sh`: Refreshes mobile native toolchains and syncs compiled libraries into Flutter targets.

---

## 4. CI Operational Rules & Constraints

- **Dependency Enforcement**: Build commands must pass `--no-pub` because an explicit `flutter pub get` step runs beforehand with error trapping.
- **Pub Cache Standardization**: Cache paths must match target platform conventions:
  - Windows: `~\AppData\Local\Pub\Cache`
  - Linux & macOS: `~/.pub-cache`
- **Emoji Localization Data**: Unicode CLDR JSON dictionaries are staged in `third_party/cldr-json-main/` and bundled into assets during packaging.
- **Reproducible Binaries**: Offline-first bundling ensures end-user installations require zero initial downloads to transcribe with tiny GGML weights.
- **Authoritative Upstream Binary Sources**: All CI workflows MUST download external FFmpeg and Whisper binaries strictly from authoritative upstream CDN mirrors (GyanD, BtbN, ffbinaries, ggml-org/whisper.cpp). Never point CI jobs to personal repository release URLs.
- **Concurrent Whisper Compilation**: Whisper CLI matrix jobs (`whisper_windows`, `whisper_macos`, `whisper_linux`) run concurrently without blocking or waiting on GUI desktop app compilation jobs.
