---
name: ffmpeg-pipeline
description: >-
  Architectural guide and execution runbook for CapStudio's video processing pipeline:
  hardware acceleration probing, complex filter construction, ASS subtitle burning,
  aspect ratio reframing, and audio mastering.
---

# FFmpeg Video & Audio Pipeline in CapStudio

CapStudio's high-performance video export and audio mastering pipeline relies on static FFmpeg binaries (`9.0.2` CI default) and native bindings to perform video trimming, smart aspect ratio reframing, caption burning, camera zoom keyframing (`CameraZoomCue`), studio sound enhancement, and multi-track audio mixing under GNU GPL v3.0 (`GPL-3.0-only`).

## Platform Execution Engines

CapStudio dynamically routes execution to optimal platform engines depending on runtime OS capabilities:

1. **Desktop Engine (`_FfmpegDesktopExecution` extension on `FfmpegExecutor` in [`ffmpeg_desktop_execution.dart`](../../../lib/features/exporter/data/ffmpeg_desktop_execution.dart))**:
   - Executes bundled static `ffmpeg` binaries as an asynchronous OS subprocess via `Process.start`.
   - Reads standard error streams line-by-line via line splitters, parsing real-time render metrics (`frame=`, `fps=`, `time=`, `bitrate=`, `speed=`) to compute precise export percentages and remaining time estimates.
   - Enforces clean process tree termination on task cancellation or window close.

2. **Mobile Engine (`_FfmpegMobileExecution` extension on `FfmpegExecutor` in [`ffmpeg_mobile_execution.dart`](../../../lib/features/exporter/data/ffmpeg_mobile_execution.dart))**:
   - Employs `ffmpeg_kit_flutter_new` native platform wrappers.
   - Binds directly into compiled Android NDK C/C++ shared libraries (`.so`) and iOS CocoaPods frameworks.
   - Uses `FFmpegKitConfig.enableStatisticsCallback` to dispatch frame statistics to Flutter UI streams.

## FFmpeg Discovery & Verification

Desktop binaries are discovered and loaded through [`FfmpegLocator.resolve()`](../../../lib/core/ffmpeg/ffmpeg_locator.dart):

### Discovery Hierarchy
`FfmpegLocator.resolve()` and `resolveFfprobe()` execute a prioritized search order:
1. **Explicit Setting**: Directly configured custom path from user settings (`SettingsService`).
2. **Memory Cache**: Cached path string from prior resolution passes.
3. **Dev-Mode Dirs**: Local source-tree executable folders (`bin/`, `data/flutter_assets/`).
4. **AppDirs Paths**: Dedicated application storage paths:
   - `AssetPathService.instance.binDir`
   - `AppDirs.bin`
   - `AppDirs.support/bin`
5. **App Bundle Folders**: Sibling to executable, macOS `Contents/Resources/bin` (bundles both `ffmpeg` and `ffprobe` via fast GitHub Releases CDN `ffbinaries-prebuilt`), Linux `bundle/bin` (bundles both `ffmpeg` and `ffprobe` via BtbN).
6. **System Paths**:
   - Windows: `%SystemDrive%\ffmpeg\bin`, `%PROGRAMFILES%\ffmpeg\bin`, `%ProgramFiles(x86)%\ffmpeg\bin`, `%LOCALAPPDATA%\Programs\ffmpeg\bin`.
   - Unix/macOS: `/opt/homebrew/bin`, `/usr/local/bin`, `/usr/bin`, `/snap/bin`.
7. **System PATH**: Fallback invocation to `'ffmpeg'` and `'ffprobe'`.

### Binary Verification (`BinaryVerifier`)
Before launching any local binary, [`BinaryVerifier`](../../../lib/core/downloader/binary_verifier.dart) inspects file integrity:
- **Header Magic Bytes**:
  - Windows PE: `MZ` header (`0x4D, 0x5A`).
  - Linux ELF: `\x7FELF` header (`0x7F, 0x45, 0x4C, 0x46`).
  - macOS Mach-O: Universal or 64-bit Mach-O magic numbers (`0xFEEDFACE`, `0xFEEDFACF`, `0xCAFEBABE`).
- **Platform Authenticode & Code Signatures**:
  - Windows: Executes PowerShell `Get-AuthenticodeSignature` passing file paths via environment variables (`$env:CAPSTUDIO_SIG_PATH`) to prevent command injection vulnerabilities.
  - macOS: Verifies binary integrity using `/usr/bin/codesign --verify`.

### Executable Validation (`ExecutableValidator`)
External binaries undergo smoke-testing via [`ExecutableValidator`](../../../lib/core/utils/executable_validator.dart):
- Executes with `-version` or `--help`.
- **AVX Crash Detection & Auto-Recovery**: Detects illegal instruction exceptions triggered on legacy CPUs:
  - Windows NTSTATUS: `0xC000001D` (`-1073741795`).
  - Linux & macOS: `SIGILL` exit code `-4`.
- On detection, automatically enables `SettingsService.instance.setForceNoAvx(true)` to trigger non-AVX binary fallbacks.

## Hardware Acceleration Detection

Prior to export rendering, `probeAvailableEncoders(ffmpegPath)` in [`ffmpeg_execution.dart`](../../../lib/features/exporter/data/ffmpeg_execution.dart) probes for hardware acceleration:

| Hardware Engine | Encoder Codecs | Target Platforms | Evaluation Priority |
| :--- | :--- | :--- | :--- |
| **NVIDIA NVENC** | `h264_nvenc` | Windows, Linux | High (Fastest CUDA throughput) |
| **Apple VideoToolbox** | `h264_videotoolbox` | macOS, iOS | High (Unified Metal hardware) |
| **Intel QuickSync (QSV)** | `h264_qsv` | Windows, Linux | High (Dedicated media engine) |
| **Software CPU (libx264)**| `libx264 -preset veryfast` | All platforms | Safe universal fallback |

## Complex Filter Graph Architecture (`FfmpegFilterBuilder`)

Export workflows construct unified `-filter_complex` graphs through `mixin FfmpegFilterBuilder` on `FfmpegFontPreparation` in [`ffmpeg_filters.dart`](../../../lib/features/exporter/data/ffmpeg_filters.dart#L33):

### 1. Video Processing Pipeline
1. **Trim & Concatenation**:
   - Single segment: `[0:v]trim=start=...:end=...,setpts=PTS-STARTPTS[v_trimmed]`.
   - Multi-segment cuts: `[0:v]split=N` split into parallel trims, joined sequentially or blended using `acrossfade` audio transitions.
2. **Aspect Ratio Reframing (`AspectRatioConverter.buildFilterForMode`)**:
   - **9:16 Vertical Shorts** (Fill & Crop):
     ```
     scale=1080:1920:force_original_aspect_ratio=increase,crop=1080:1920
     ```
   - **16:9 Landscape Video** (Fit & Pillarbox/Letterbox):
     ```
     scale=1920:1080:force_original_aspect_ratio=decrease,pad=1920:1080:(ow-iw)/2:(oh-ih)/2
     ```
   - **1:1 Square Feed**:
     ```
     scale=1080:1080:force_original_aspect_ratio=increase,crop=1080:1080
     ```
   - **Blur Pillarbox**: Clones the source stream, blurs background via `boxblur=luma_radius=20:luma_power=2`, and centers sharp foreground video on top.
3. **B-Roll Overlay (`buildBRollOverlayFilter`)**:
   - Fullscreen Cutaway: Rescaled and cropped to canvas dimensions with `enable='between(t,start,end)'`.
   - Picture-in-Picture (PiP): 36% width scaling anchored to corner locations (`top_left`, `bottom_right`, `bottom_left`, `top_right`).
4. **Emoji Sticker Overlays**:
   - Alpha PNG streams scaled to target dimensions, positioned via canvas pixel coordinates, and displayed with `enable='between(t,start,end)'`.
5. **Subtitle Burning**:
   - Rendered using `subtitles=filename='assPath':fontsdir='fontsDir'` for karaoke animations and word-level styling.
6. **Retention Progress Bar (`buildRetentionProgressBarFilter`)**:
   - Renders animated progress bars using FFmpeg `drawbox` filters:
     ```
     drawbox=x=0:y=...:w='min(iw,iw*(t/duration))':h=...:color=...:t=fill
     ```

### 2. Audio Processing Pipeline
CapStudio features a complete broadcast-grade audio mastering pipeline:
1. **Studio Sound Filter (`buildStudioSoundFilter`)**:
   - `highpass=f=80`: Eliminates sub-audible HVAC rumble and microphone handling noise.
   - `lowpass=f=12000`: Removes harsh sibilant hiss and power supply coil whine.
   - `afftdn=nf=-25`: Adaptive FFT noise reduction cleaning ambient room tone without vocal artifacts.
   - `deesser=i=0.40:m=0.5:f=0.5:s=o`: Intelligently tames harsh vocal "s" sibilants.
   - `compand=attacks=0.02:decays=0.2:points=-60/-60|-24/-12|0/-3:gain=3`: Multi-stage vocal compression with +3dB makeup gain.
   - `loudnorm`: Professional platform loudness normalization:
     - Social Platforms (Shorts, TikTok, Reels): `-14 LUFS` (`loudnorm=I=-14:TP=-1.5:LRA=11`).
     - Podcasts & Web Broadcast: `-16 LUFS` (`loudnorm=I=-16:TP=-1.5:LRA=11`).
     - Cinematic Delivery: `-23 LUFS` (`loudnorm=I=-23:TP=-2.0:LRA=7`).
2. **Background Music & Ducking**:
   - Loops music tracks indefinitely: `aloop=loop=-1:size=2e+09`.
   - Dynamic sidechain ducking attenuates music whenever dialogue is active:
     ```
     sidechaincompress=threshold=0.08:ratio=4:attack=50:release=300
     ```
3. **SFX Mixing**:
   - Uses `adelay=delay_ms|delay_ms` for microsecond timeline synchronization and `afade` for smooth fades.
4. **Final Mixdown**:
   - Mixes processed dialogue, ducked background music, and sound effects: `amix=inputs=N:duration=first:normalize=0[a_final]`.

## Font Resolution & Subtitle Preparation

- Subtitles require ASS font extraction on disk. `mixin FfmpegFontPreparation` in [`ffmpeg_font_preparer.dart`](../../../lib/features/exporter/data/ffmpeg_font_preparer.dart) extracts bundled TTF/OTF fonts to `AssetPathService.instance.fontsDir` (and resolves user-installed fonts from `AppDirs.fonts`).
- Escapes ASS path strings and points `fontsdir` directly to the extraction directory:
  ```
  ass=subtitles.ass:fontsdir='/path/to/fonts'
  ```
- Always verify `AppDirs.isInitialized` prior to querying font directories to prevent `LateInitializationError` in unit tests.

## Video Proxy Service (`VideoProxyService`)

High-resolution 4K ProRes or HEVC files induce scrubbing lag during desktop editing:
- [`VideoProxyService`](../../../lib/core/video/video_proxy_service.dart) transcodes 4K footage down to lightweight 720p H.264 proxies cached in `AppDirs.support/proxies`.
- Drastically reduces timeline scrubbing latency and eliminates frame dropouts.
- Maintains dual stream binding: preview players scrub lightweight proxies while final exports reference full-resolution source media.

## Video Probe (`probeVideoMetadata`)

`probeVideoMetadata()` in [`video_probe.dart`](../../../lib/core/video/video_probe.dart) extracts container `VideoMetadata` via a single ffprobe JSON execution:
- Extracts video container duration, width, height, and audio stream presence.
- **Display Matrix & Rotation Parsing**: Reads `side_data_list` (`Display Matrix`) and `tags.rotate`.
- **Dimension Swapping**: Automatically swaps `width` and `height` when rotation metadata equals 90° or 270°.
- **Stderr Fallback**: Parses raw `ffmpeg -i` stderr text streams when ffprobe is missing or returns invalid JSON.
- **Mobile Native Delegation**: On Android and iOS (where standalone desktop CLI binaries are absent), transparently delegates to `FfmpegService.instance.probeVideo()` using FFprobeKit native bindings.
