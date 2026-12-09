---
name: script-automation
description: >-
  Architectural guide, coding standards, and synchronization runbook for CapStudio's
  automation script suite (third_party/scripts/) across build, emoji, fonts, setup,
  and update pipelines.
---

# CapStudio Script Suite Architecture & Automation Standards

CapStudio maintains an automation script and installer asset suite in `third_party/scripts/`. These scripts orchestrate platform compilation, C++ Whisper FFI builds, asset downloading, font indexing, emoji categorization, code signing, and multi-platform packaging under the **GNU General Public License v3.0 (`GPL-3.0-only`)**.

---

## 1. Suite Inventory

The suite is organized across 7 functional domains:

### Domain Breakdown
1. **Root Packaging Entrypoints**:
   - [`capstudio_setup.iss`](../../../third_party/scripts/capstudio_setup.iss): Inno Setup 6+ script for compiling `CapStudio-Windows-x64-Setup.exe`.
   - [`create_deb.sh`](../../../third_party/scripts/create_deb.sh): Packages Flutter Linux release into a Debian/Ubuntu `.deb` installer.
   - [`README.md`](../../../third_party/scripts/README.md): Master reference manual and index for all scripts and assets.

2. **Build & Compilation (15 scripts in `build/`)**:
   - [`build/build_all.sh`](../../../third_party/scripts/build/build_all.sh): Sequential multi-platform release compiler.
   - [`build/build_and_update.ps1`](../../../third_party/scripts/build/build_and_update.ps1): Master Developer Command Suite for Windows.
   - [`build/build_and_update.sh`](../../../third_party/scripts/build/build_and_update.sh): Master Developer Command Suite for macOS/Linux.
   - [`build/build_ffmpeg_mobile.sh`](../../../third_party/scripts/build/build_ffmpeg_mobile.sh): Compiles stripped mobile FFmpeg dynamic libraries with `libass`.
   - [`build/build_production.ps1`](../../../third_party/scripts/build/build_production.ps1): Master 6-Platform Production Build & Packaging Controller.
   - [`build/build_whisper_android.sh`](../../../third_party/scripts/build/build_whisper_android.sh): Compiles JNI `libwhisper.so` and `libggml.so` for all 4 Android ABIs via NDK.
   - [`build/build_whisper_desktop_generic.ps1`](../../../third_party/scripts/build/build_whisper_desktop_generic.ps1): Compiles generic non-AVX2 fallback `whisper-cli.exe`.
   - [`build/build_whisper_ios.sh`](../../../third_party/scripts/build/build_whisper_ios.sh): Compiles iOS static libraries into `whisper.xcframework`.
   - [`build/build_with_custom_location.bat`](../../../third_party/scripts/build/build_with_custom_location.bat): Multi-drive build launcher for Windows.
   - [`build/build_with_custom_location.sh`](../../../third_party/scripts/build/build_with_custom_location.sh): Multi-drive build launcher for Unix.
   - [`build/compile_whisper_shared.ps1`](../../../third_party/scripts/build/compile_whisper_shared.ps1): Compiles whisper.cpp as a shared dynamic library (`whisper.dll`) for Windows Dart FFI.
   - [`build/compile_whisper_shared.sh`](../../../third_party/scripts/build/compile_whisper_shared.sh): Compiles whisper.cpp dynamic libraries (`.dylib`/`.so`) for macOS/Linux Dart FFI.
   - [`build/compile_whisper_windows.ps1`](../../../third_party/scripts/build/compile_whisper_windows.ps1): Compiles static MSVC `whisper-cli.exe` with AVX2 and No-AVX flags.
   - [`build/notarize_macos.sh`](../../../third_party/scripts/build/notarize_macos.sh): Automates deep-signing, Apple notarization, and DMG stapling.
   - [`build/package_whisper_windows.ps1`](../../../third_party/scripts/build/package_whisper_windows.ps1): Packages AVX2 and No-AVX CLI releases with SHA-256 checksums.

3. **Release Keystores & MSIX Certificates (`certificate/windows/` & `setup/`)**:
   - [`certificate/windows/create_cert.ps1`](../../../third_party/scripts/certificate/windows/create_cert.ps1): Generates self-signed Authenticode certificate (`CapStudio-MSIX-Certificate.cer`) and `capstudio_cert.pfx` via `$env:CAPSTUDIO_CERT_PASSWORD`.
   - [`certificate/windows/install_msix_cert.ps1`](../../../third_party/scripts/certificate/windows/install_msix_cert.ps1): Installs self-signed Authenticode certificate into `LocalMachine\Root` and `TrustedPeople`.
   - [`setup/generate_android_keystore.ps1`](../../../third_party/scripts/setup/generate_android_keystore.ps1): Generates release signing keystore (`android/app/capstudio-release.jks`) for Windows.
   - [`setup/generate_android_keystore.sh`](../../../third_party/scripts/setup/generate_android_keystore.sh): Bash equivalent for Android release keystore generation.

4. **Setup, Models & Audio Asset Synthesis (4 scripts in `setup/`)**:
   - [`setup/download_whisper_model.sh`](../../../third_party/scripts/setup/download_whisper_model.sh): Downloads GGML model weights from Hugging Face into `assets/models/`.
   - [`setup/download_whisper_source.ps1`](../../../third_party/scripts/setup/download_whisper_source.ps1): Downloads whisper.cpp source archive when Git submodules are unavailable.
   - [`setup/generate_sfx.dart`](../../../third_party/scripts/setup/generate_sfx.dart): Trigonometrically synthesizes 44.1 kHz WAV UI audio effects into `assets/sfx/`.
   - [`setup/generate_stickers.py`](../../../third_party/scripts/setup/generate_stickers.py): Generates graphic sticker callout presets into `assets/custom_stickers/`.

5. **Web & WASM Development (1 script in `web/`)**:
   - [`web/serve_web.py`](../../../third_party/scripts/web/serve_web.py): Local HTTP server with COOP/COEP isolation headers for testing Web WASM threads.

6. **Font Fetchers (4 scripts in `fonts/`)**:
   - [`fonts/download_fonts.ps1`](../../../third_party/scripts/fonts/download_fonts.ps1): Downloads 27 design fonts into `assets/fonts/design/` with size validation (>25 KB).
   - [`fonts/download_fonts.sh`](../../../third_party/scripts/fonts/download_fonts.sh): Shell equivalent with strict error collection and non-zero exit codes.
   - [`fonts/download_cjk.ps1`](../../../third_party/scripts/fonts/download_cjk.ps1): Downloads Noto CJK language fonts into `assets/fonts/languages/` with >15 MB threshold.
   - [`fonts/download_cjk_full.ps1`](../../../third_party/scripts/fonts/download_cjk_full.ps1): Comprehensive CJK glyph set downloader with >15 MB threshold.

7. **Emoji Tooling & Analysis (9 scripts in `emoji/`)**:
   - [`emoji/analyze_packs.py`](../../../third_party/scripts/emoji/analyze_packs.py): Audits emoji pack completeness, JSON integrity, and file availability.
   - [`emoji/categorize_emojis.py`](../../../third_party/scripts/emoji/categorize_emojis.py): Categorizes emoji sets into standard groups.
   - [`emoji/convert_noto_gif_to_apng.py`](../../../third_party/scripts/emoji/convert_noto_gif_to_apng.py): Converts animated Noto GIF emojis to APNG format using FFmpeg.
   - [`emoji/inspect_digit_files.py`](../../../third_party/scripts/emoji/inspect_digit_files.py): Inspects numeric and symbol emoji file mappings.
   - [`emoji/reorganize_emoji_packs.py`](../../../third_party/scripts/emoji/reorganize_emoji_packs.py): Reorganizes packs into category folders (safe dry-run by default; requires `--execute`).
   - [`emoji/verify_emoji_categories.py`](../../../third_party/scripts/emoji/verify_emoji_categories.py): Validates emoji pack integrity against category manifests with `--quiet` and `--json`.
   - [`emoji/keyword/generate_emoji_index.py`](../../../third_party/scripts/emoji/keyword/generate_emoji_index.py): Generates multi-language search indices from `emoji_base.json`.
   - [`emoji/keyword/generate_emoji_registry.py`](../../../third_party/scripts/emoji/keyword/generate_emoji_registry.py): Compiles emoji keyword registry Dart code from CLDR catalogs with string escaping.
   - [`emoji/keyword/pretty_print_emoji_files.py`](../../../third_party/scripts/emoji/keyword/pretty_print_emoji_files.py): Formats and validates emoji JSON mapping files with strict exit codes.

8. **Update & Sync (4 scripts in `update/`)**:
   - [`update/update_binaries.ps1`](../../../third_party/scripts/update/update_binaries.ps1): Audits CPU capabilities (AVX2) and downloads/repairs required CLI binaries.
   - [`update/update_binaries.sh`](../../../third_party/scripts/update/update_binaries.sh): Shell-based CLI setup and permissions manager (`chmod +x`).
   - [`update/update_mobile_dependencies.ps1`](../../../third_party/scripts/update/update_mobile_dependencies.ps1): Syncs compiled mobile library targets to Gradle/CocoaPods.
   - [`update/update_mobile_dependencies.sh`](../../../third_party/scripts/update/update_mobile_dependencies.sh): Shell equivalent to sync compiled mobile libraries into Flutter targets.

9. **Package Artwork & Identity Assets (2 files in `installer_assets/`)**:
    - [`installer_assets/wizard_large.bmp`](../../../third_party/scripts/installer_assets/wizard_large.bmp): 164×314 24-bit BMP sidebar branding graphic for the Inno Setup wizard.
    - [`installer_assets/wizard_small.bmp`](../../../third_party/scripts/installer_assets/wizard_small.bmp): 55×55 24-bit BMP header logo graphic for the Inno Setup wizard.

---

## 2. Mandatory Engineering Rules for Scripts

Every script created or modified in `third_party/scripts/` must strictly adhere to these seven rules:

### Rule 1: 100% Dynamic Path Anchoring
Never hardcode absolute paths, drive letters (`C:\`, `A:\`), or user directories (`/home/user`, `~`, `C:\Users\...`). Always anchor paths dynamically from the script's own physical location:

- **PowerShell (`.ps1`)**:
  ```powershell
  # For scripts in third_party/scripts/
  $RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path

  # For scripts in third_party/scripts/build/
  $RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..\..")).Path
  ```

- **POSIX Bash (`.sh`)**:
  ```bash
  # For scripts in third_party/scripts/build/
  REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
  ```

- **Python (`.py`)**:
  ```python
  from pathlib import Path
  # For scripts in third_party/scripts/emoji/
  REPO_ROOT = Path(__file__).resolve().parent.parent.parent
  ```

- **Dart (`.dart`)**:
  ```dart
  final scriptDir = File(Platform.script.toFilePath()).parent;
  final repoRoot = scriptDir.parent.parent.parent.path;
  ```

- **Windows Batch (`.bat`)**:
  ```batch
  set "REPO_ROOT=%~dp0..\.."
  ```

---

### Rule 2: Universal Help Flag Convention
Every script must intercept help flags, print clean syntax and parameter options, and **exit with code 0**:
- **Bash**: Intercept `-h`, `--help`, or `help` before executing any pre-build commands or validations.
- **PowerShell**: Provide comment-based help (`<# .SYNOPSIS ... .EXAMPLE #>`), add `[CmdletBinding()]`, and accept `param([switch]$Help)`.
- **Python**: Use standard `argparse.ArgumentParser` with descriptive `--help`.
- **Batch**: Check `%1` for `/?`, `-h`, or `--help`.

---

### Rule 3: Strict Error Handling & Non-Zero Exit Codes
- **Never mask failures**: Never append `|| true` to critical commands or swallow exceptions silently.
- **Bash**: Always declare `set -euo pipefail` at the top of scripts. If a command fails, exit with a non-zero exit code (`exit 1`).
- **PowerShell**: Declare `$ErrorActionPreference = "Stop"` and verify `$LASTEXITCODE -eq 0` after invoking external processes (`flutter`, `cmake`, `curl`). Throw terminating exceptions (`throw`) on error.
- **Python**: Catch specific exceptions and exit cleanly with `sys.exit(1)` when operations fail.

---

### Rule 4: Safe Defaults (Dry-Run First)
Any script performing potentially destructive file moves, directory restructuring, or mass renames must default to **dry-run** mode (`--dry-run`), requiring an explicit flag (e.g. `--execute`) to commit changes to disk.

---

### Rule 5: Cross-Platform UTF-8 Console Safety
Python scripts logging or parsing non-ASCII text (e.g. emoji names, multilingual typography catalogs) must reconfigure standard output and error streams at the start of `main()`:
```python
import sys
if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8")
if hasattr(sys.stderr, "reconfigure"):
    sys.stderr.reconfigure(encoding="utf-8")
```

---

### Rule 6: Mandatory GNU GPL v3.0 Header
Every code file in `third_party/scripts/` must begin with the standard CapStudio copyleft notice:
```
# Copyright (c) 2026 CapStudio Contributors
# Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
# See LICENSE in the repository root for details.
```

---

### Rule 7: AI Agent Synchronization Contract
Whenever an AI agent or contributor adds, modifies, renames, or deletes any file in `third_party/scripts/`, they **MUST** perform the following synchronization checklist in the exact same commit:
1. Update [`third_party/scripts/README.md`](../../../third_party/scripts/README.md) (Master Inventory table and Detailed Manual).
2. Update this skill file ([`.agents/skills/script-automation/SKILL.md`](SKILL.md)).
3. Update Section 3 of [`.agents/skills/multi-platform-ci/SKILL.md`](../multi-platform-ci/SKILL.md).
4. Update the repository tree diagram in [`AGENTS.md`](../../../AGENTS.md) and [`GEMINI.md`](../../../GEMINI.md).
5. Verify syntax and execution:
   - Python: `python -m py_compile <path>`
   - Bash: `bash -n <path>`
   - Dart / Project: `flutter analyze` (must be 0 issues)
