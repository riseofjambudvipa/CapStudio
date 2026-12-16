<!-- SPDX-License-Identifier: Apache-2.0 -->
# 2026 Research: Zero-Flake 6-Platform Real GUI Screenshot CI Gallery

**Date:** 2026-12-16 | **Scope:** Linux, Web, macOS, Windows, iOS Simulator, Android Emulator on GitHub Actions  
**Policy Alignment:** CapStudio Low-Frequency GitHub Safety Protocol (manual `workflow_dispatch` / milestone-only triggers; zero bot API spam).

---

## 1. Verified 2026 GitHub-Hosted Runner Specs & Billing

Per GitHub's 2026 runner reference and Jan 1, 2026 hosted-runner price cuts (public repos remain free/unlimited; private repos draw from monthly Linux-equivalent allowances: Free \$12 / 2,000 min, Pro & Team \$18 / 3,000 min; every job rounds **up** to the next whole minute):

| Runner Label (2026) | Arch | Public (CPU / RAM / SSD) | Private (CPU / RAM / SSD) | Private Rate | Multiplier | Nested Virt / KVM |
| --- | --- | --- | --- | --- | --- | --- |
| `ubuntu-24.04` / `ubuntu-latest` | x64 | 4 vCPU / 16 GB / 14 GB | 2 vCPU / 8 GB / 14 GB | \$0.006/min | 1x | **Yes** (`/dev/kvm`) |
| `ubuntu-24.04-arm` | arm64 | 4 vCPU / 16 GB / 14 GB | 2 vCPU / 8 GB / 14 GB | \$0.005/min | ~0.83x | **No** |
| `windows-2025` / `windows-latest` | x64 | 4 vCPU / 16 GB / 14 GB | 2 vCPU / 8 GB / 14 GB | \$0.010/min | ~1.67x–2x | No |
| `macos-15` / `macos-26` / `macos-latest` | arm64 (M1) | 3 CPU / 7 GB / 14 GB | 3 CPU / 7 GB / 14 GB | \$0.062/min | **~10x** | **No** (HVF blocked) |
| `macos-15-intel` / `macos-26-intel` | x64 | 4 CPU / 14 GB / 14 GB | 4 CPU / 14 GB / 14 GB | \$0.062/min | **~10x** | Legacy only |

### macOS `10x` Billing Survival Rules
1. **Merge macOS Desktop + iOS Simulator into ONE job** on `macos-15` (or pinned `macos-26`): avoids paying twice for VM boot, checkout, and per-job whole-minute rounding (e.g., two 1m10s jobs bill 4 macOS mins = ~40 Linux-equiv mins; one 2m20s job bills 3 macOS mins).
2. **Pin OS labels (`macos-15`, `ubuntu-24.04`, `windows-2025`)** instead of `-latest` to prevent sudden Xcode/OS image shifts from breaking capture scripts.
3. **Never run Android Emulator on macOS**: M1/M2 hosted runners cannot run nested VMs (`HVF error: HV_UNSUPPORTED`) and cost 10x more than `ubuntu-24.04` x64 with KVM.
4. **Build/test locally first**: Gate the 6-platform gallery workflow behind `workflow_dispatch` (with optional `platforms` matrix filter) or rare consolidated release tags.

---

## 2. Platform-by-Platform Zero-Flake Capture Architecture

### 2.1 Linux Desktop (`ubuntu-24.04` x64 — Xvfb + `scrot` / ImageMagick `import`)
- **Pitfalls:** Bare `Xvfb` has no window manager (apps open at 0×0 or mispositioned), GPU/GLX contexts crash without Mesa software rendering, and blind `sleep` races app paint.
- **Zero-Flake Setup:**
  - Install `xvfb`, `openbox` (or `fluxbox`), `scrot`, `imagemagick`, `xdotool`, `x11-utils`, and `libgl1-mesa-dri`.
  - Launch deterministic 24-bit display with GLX + software rendering:
    ```bash
    Xvfb :99 -screen 0 1920x1080x24 -ac +extension GLX +render -noreset &
    export DISPLAY=:99 LIBGL_ALWAYS_SOFTWARE=1
    openbox &
    ```
  - Launch the app, poll with `xdotool search --sync --onlyvisible --name "<Title>"` (plus a 500 ms post-expose settle or app `--ready-file` sentinel), then capture:
    - Full desktop: `scrot -z gallery-linux-x64.png` or `import -window root gallery-linux-x64.png` (`magick import` on IM7).
    - Target window only: `import -window "$WIN_ID" gallery-linux-x64.png`.

### 2.2 Web (`ubuntu-24.04` x64 — Playwright + COOP/COEP Local Server)
- **Pitfalls:** Modern WASM/SharedArrayBuffer/FFmpeg.wasm apps silently fail or fall back to broken single-threaded paths unless the local server sends cross-origin isolation headers; web fonts and CSS animations cause visual flake.
- **Zero-Flake Setup:**
  - Serve the built bundle via a tiny local Node/Python static server injecting:
    - `Cross-Origin-Opener-Policy: same-origin`
    - `Cross-Origin-Embedder-Policy: require-corp`
    - `Cross-Origin-Resource-Policy: same-origin`
  - Install only Chromium (`npx playwright install chromium --with-deps`) and cache `~/.cache/ms-playwright`.
  - Lock viewport (`1440x900`, `deviceScaleFactor: 1`), assert `await page.evaluate(() => self.crossOriginIsolated === true)`, wait for `networkidle` + `document.fonts.ready` + app-ready test ID, then capture with `await page.screenshot({ path: 'gallery-web-chromium.png', animations: 'disabled' })`.

### 2.3 macOS Desktop (`macos-15` / `macos-26` arm64 — `screencapture` & TCC Pitfalls)
- **Pitfalls:** On macOS 15+ and macOS 26 (Tahoe), Screen Recording TCC permissions (`ScreenCaptureKit` / `CGWindowListCreateImage`) restrict capturing other processes' window contents from non-interactive CLI shells—`screencapture -x` frequently produces **wallpaper + menu bar only** or black frames with exit code `0`.
- **Zero-Flake Setup:**
  - **Primary (100% TCC-proof):** Add a built-in `--screenshot-out=<path>` (or test harness hook) inside the macOS app that renders its own `NSWindow.contentView` / `CALayer` / offscreen framebuffer to PNG after layout settles. Self-window rendering never triggers Screen Recording TCC prompts.
  - **Fallback (`screencapture`):** Only if self-capture is unavailable, launch the signed `.app` via `open -a`, wait for window ID via AppleScript/Quartz, run `screencapture -x -o -l "$WID" gallery-macos-arm64.png`, and **fail the job** if the blank/wallpaper pixel gate triggers.

### 2.4 Windows Desktop (`windows-2025` x64 — Interactive Session vs `CopyFromScreen`)
- **Pitfalls:** `.NET Graphics.CopyFromScreen` / GDI `BitBlt` reads the physical front buffer; in GitHub Actions or detached/non-interactive desktop sessions it fails with `"The handle is invalid"` or outputs solid black frames—especially for hardware-composited WinUI/WPF/DirectComposition/WebView2 windows or occluded/minimized windows.
- **Zero-Flake Setup:**
  - **Primary:** Use Win32 `PrintWindow(hwnd, hdc, PW_RENDERFULLCONTENT)` (`0x00000002`) from a DPI-aware helper (`SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)`), or an in-app framebuffer export. `PrintWindow` + `PW_RENDERFULLCONTENT` captures DWM/WinUI/WPF surfaces even without physical front-buffer blit.
  - Ensure the window is **not minimized** (`ShowWindow(hwnd, SW_RESTORE)`) and positioned on-screen (`MoveWindow` within `0,0,1920,1080`) before capture.
  - Never trust exit code `0` alone—run the universal blank/black-frame detector immediately after capture.

### 2.5 iOS Simulator (`macos-15` / `macos-26` arm64 — `xcrun simctl`)
- **Pitfalls:** Calling `booted` when multiple simulators exist, racing boot completion with `sleep`, inconsistent clock/battery status bars, or failing with `Invalid argument` on multi-display/foldable iOS 27+ runtimes.
- **Zero-Flake Setup (runs in the same macOS job as §2.3):**
  ```bash
  sudo xcode-select -s /Applications/Xcode.app/Contents/Developer
  xcrun simctl shutdown all
  UDID=$(xcrun simctl list devices available -j | jq -r '.. | objects | select(.name=="iPhone 16 Pro") | .udid' | head -n1)
  xcrun simctl boot "$UDID"
  xcrun simctl bootstatus "$UDID" -b
  xcrun simctl status_bar "$UDID" override --time "9:41" --batteryState charged --batteryLevel 100
  xcrun simctl install "$UDID" ./build/App.app
  xcrun simctl launch "$UDID" com.capstudio.app
  # Poll app-ready log/file, then capture:
  xcrun simctl io "$UDID" screenshot gallery-ios-sim.png
  ```
  *(Pass `--display=LCD` if targeting dual-display/foldable Simulator runtimes.)*

### 2.6 Android Emulator (`ubuntu-24.04` x64 — KVM + `reactivecircus/android-emulator-runner`)
- **KVM Reality (2026):** `ubuntu-24.04` / `ubuntu-latest` **x64** runners expose `/dev/kvm`; `ubuntu-24.04-arm` and macOS M1/M2 do **not**. Enable KVM permissions before launching the AVD:
  ```bash
  echo 'KERNEL=="kvm", GROUP="kvm", MODE="0666", OPTIONS+="static_node=kvm"' | sudo tee /etc/udev/rules.d/99-kvm4all.rules
  sudo udevadm control --reload-rules && sudo udevadm trigger --name-match=kvm
  ```
- **Zero-Flake Setup:**
  - Use `reactivecircus/android-emulator-runner@v2` with `arch: x86_64`, `target: google_apis`, `disable-animations: true`, `emulator-options: -no-window -gpu swiftshader_indirect -noaudio -no-boot-anim -no-snapshot`, and cache `~/.android/avd` + Gradle.
  - Inside `script:`, wait for `adb shell getprop sys.boot_completed` == `1`, unlock/dismiss system dialogs (`adb shell input keyevent 82`), install & launch APK, poll UI/logcat readiness, and capture via `adb exec-out screencap -p > gallery-android-x64.png`.
  - **Non-KVM / ARM Fallback:** Use `redroid/redroid:15.0.0-latest` (or `16.0.0-latest`) Docker container with `--privileged` + `adb connect` (uses host kernel, zero `/dev/kvm` dependency).

---

## 3. Universal Zero-Flake Quality Gate (Run on All 6 Platforms)

Before uploading any screenshot, run a lightweight Python/Pillow check (fails the job on silent black/blank/corrupt captures):
1. File exists, valid PNG signature, size `> 10 KB`, dimensions `>= 320x320`.
2. **Blank/uniform guard:** Compute dominant color fraction and luma std-dev; reject if `dominant_fraction > 0.96` or `std_dev < 4.0` (catches all-black `CopyFromScreen`, blank Xvfb, and solid splash screens).
3. Save suspect PNG as `debug-failed-<platform>.png` on failure so root cause is inspectable without re-running CI.

---

## 4. Publishing Gallery Without Bot-Like GitHub API Spam

Per the **CapStudio Low-Frequency GitHub Safety Protocol**:
- **Zero Bot Noise:** Never auto-create PRs (`create-pull-request`), never auto-post PR comments, never run tight `gh run watch` API polling loops, and never trigger on every commit or cron schedule.
- **Tier 1 (Default — Zero Git Writes): Direct Non-Zipped Artifacts (`actions/upload-artifact@v7`, Feb 2026)**
  - Use `archive: false` to upload each single PNG directly so it renders natively in the browser without unzipping:
    ```yaml
    - uses: actions/upload-artifact@v7
      with:
        path: gallery-linux-x64.png
        archive: false
        retention-days: 30
    ```
  - **2026 Gotchas:** (a) `archive: false` accepts **one file only** and **ignores `name:`** (uses the basename as the artifact name—always use unique ASCII filenames like `gallery-<platform>.png` across matrix jobs to avoid name collisions and CJK encoding bugs); (b) pair with `actions/download-artifact@v8` in downstream jobs.
- **Tier 2: `$GITHUB_STEP_SUMMARY` Audit Table**
  - GitHub strips `data:image` URIs and cannot resolve local runner paths in `$GITHUB_STEP_SUMMARY` (1 MB cap). Write a concise Markdown table listing platform, resolution, file size, luma std-dev, and SHA-256—referencing the non-zipped artifacts directly below the summary.
- **Tier 3 (Milestone-Only Optional): Single-Commit Orphan Gallery Branch**
  - Only on explicit milestone `workflow_dispatch` (`publish_gallery: true`), run one final `ubuntu-slim` (\$0.002/min) job using `actions/download-artifact@v8` to assemble all 6 PNGs + static `index.html` and force-push **one** squashed commit to an orphan `gallery` branch (zero PRs, zero commit-history bloat, zero main-branch noise). Then `$GITHUB_STEP_SUMMARY` can optionally render `raw.githubusercontent.com/<owner>/<repo>/gallery/<file>.png` for public repos.
