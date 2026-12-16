<!-- SPDX-License-Identifier: Apache-2.0 -->
# CapStudio — Milestone 13 Deep Engineering Research Blueprint (Studio Pro Next-Gen)

> **Date:** 2026-12-16 | **Target:** `/home/spark/capstudio-monorepo` (Rust + Flutter 6-Platform Video Studio, `v0.1.0` frozen)
> **Scope:** (1) Offline Neural Speech Enhancement (`<50 MiB` ONNX), (2) Offline AI Portrait Matting (`<80 MiB` ONNX), (3) 2026 Short-Form Retention Analytics & Automated Pacing, (4) Zero-Copy 4K60 Scrubbing Frame-Cache Ring (`<128 MiB` GPU LRU).
> **License Firewall:** Strictly `Apache-2.0`, `MIT`, `BSD-2-Clause`, `BSD-3-Clause` / `BSD-3-Clause-Clear`, `CC0-1.0`. **Zero-GPL, Zero-LGPL, Zero-AGPL, Zero-CC-BY-NC, Zero-Non-Commercial.**
> **Memory Gate:** `<150 MiB` total mobile runtime RAM (enforced via `SequentialSessionOrchestrator`), `<128 MiB` GPU frame-cache ring.

---

## 1. Offline Neural Speech Enhancement & Denoising (Zero-GPL, `<50 MiB` ONNX)

CapStudio needs studio-grade offline voice cleanup (de-noise, fan/hum/room-tone removal) across 16 kHz (STT pre-filter) and 48 kHz (broadcast mastering) without shipping GPL libraries or blowing the `<150 MiB` mobile RAM budget.

### 1.1 Candidate Audit & 2026 License Firewall

| Model / Crate | Verified 2026 Source & Version | Exact SPDX License | Sample Rate | Disk Size | Peak RAM (Est.) | CPU RTF (1 core) | Firewall & Gate Verdict |
|---|---|---|---|---|---|---|---|
| **`DeepFilterNet3`** (ONNX) | `Rikorose/DeepFilterNet` (`DeepFilterNet3_onnx.tar.gz`: `enc.onnx` 1.9 MB, `erb_dec.onnx` 3.3 MB, `df_dec.onnx` 3.3 MB) | `MIT OR Apache-2.0` (code **and** weights explicitly dual-licensed) | 48 kHz native (16 kHz via resample) | **~8.5 MB** (~7.7 MB `.tar.gz`; `_ll_` variant 35 MB) | ~28–36 MiB (`ort` / `tract`) | `~0.145–0.15` (~7× RT) | **PASS — Primary 48 kHz Studio Winner** |
| **`GTCRN`** (Streaming ONNX) | `Xiaobin-Rong/gtcrn` (ICASSP 2024; 2026 `sherpa-onnx` & CoreAI streaming exports; 48.2K params, 33 MMACs/s) | `MIT` | 16 kHz mono | **~0.6–1.0 MB** (`611 kB` ckpt) | ~8–14 MiB | `0.07` (i5-12400) | **PASS — Primary 16 kHz Mobile/STT Pre-Filter** |
| **`UL-UNAS`** (Streaming ONNX) | `Xiaobin-Rong/ul-unas` (2025/2026 successor to GTCRN; 256-sample / 16 ms hop) | `MIT` | 16 kHz mono | **~1–2 MB** (FP32) | ~12–18 MiB | `<0.10` | **PASS — Optional 16 kHz Upgrade** |
| **`MossFormer2_SE_48K`** (INT8 ONNX) | `alibabasglab/MossFormer2` / `ipsilondev/MossFormer2-SE-48K-ONNX` (Opset 17 INT8) | `MIT` | 48 kHz mono (4.0 s window) | **94.3 MB** (down from 221.5 MB FP32) | ~160–210 MiB | `0.13` (7.6× RT) | **FAIL Mobile `<50 MiB` Gate** (Optional Desktop-Pro offline export only) |
| **`nnnoiseless`** (Pure Rust) | `crates.io/crates/nnnoiseless` `v0.5.2` (pure-Rust RNNoise port, zero C/ONNX deps) | `BSD-3-Clause` | 48 kHz mono (10 ms / 480 samples) | **~130 KiB** crate (built-in weights) | `<2 MiB` | `<0.02` | **PASS — Instant Zero-Download / WASM Fallback** |

**Verified 2026 Rust Inference Runtimes:**
- **`ort = "2.0.0-rc.15"`** (`Apache-2.0 OR MIT`, MSRV `1.92`, ONNX Runtime `1.31`, `load-dynamic` feature already standardized in M12) — primary native runtime for `DeepFilterNet3` & `GTCRN`.
- **`tract-onnx = "0.23.11"`** (`Apache-2.0 OR MIT`, MSRV `1.91`, Nov 2026, pure Rust) — optional zero-C++ fallback for `wasm32` / lightweight builds where `libonnxruntime` dynamic loading is unavailable.

### 1.2 Exact Architecture: 3-Tier `SpeechEnhancerRouter`
- **Crate Layout:** `crates/capstudio-ai-offline/src/denoise_onnx.rs` + `crates/capstudio-audio/src/voice_enhance.rs`.
- **Pipeline Contract:**
  1. **Tier 1 (Studio Voice 48 kHz):** `DeepFilterNet3` 3-stage streaming graph (`STFT 480-sample / 10 ms hop` → `enc.onnx` → `erb_dec.onnx` + `df_dec.onnx` → `iSTFT`, ~40 ms algorithmic latency compensated via `-D` lookahead offset). Exposes `atten_lim_db: f32` (`6.0..=100.0 dB` dry/wet blend) and `post_filter: bool`.
  2. **Tier 2 (STT Pre-Filter 16 kHz):** `GTCRN` streaming STFT (`[1, 257, 1, 2]` real/imag frame + recurrent state cache) runs inline before `earshot` VAD + Moonshine/Whisper STT on noisy mobile clips (`<14 MiB` RAM).
  3. **Tier 3 (Instant / WASM Fallback):** Pure-Rust `nnnoiseless 0.5.2` + `rustfft 6.4.0` 80 Hz 2nd-order Butterworth high-pass filter → feeds existing M7 `ebur128` (`-14/-16 LUFS`, `-1.0 dBTP`) mastering chain.
- **Mobile `<150 MiB` Gate:** Registered in `SpdxModelLicenseFirewall` + `SequentialSessionOrchestrator` with SHA-256 manifest enforcement; `DeepFilterNet3` (~36 MiB peak) is explicitly dropped before loading STT or Matting sessions.

*Sources:* [Rikorose/DeepFilterNet](https://github.com/Rikorose/DeepFilterNet), [bitsydarel/deepfilternet3-onnx](https://huggingface.co/bitsydarel/deepfilternet3-onnx), [Xiaobin-Rong/gtcrn](https://github.com/Xiaobin-Rong/gtcrn), [apple/coreai-models#325](https://github.com/apple/coreai-models/issues/325), [ipsilondev/MossFormer2-SE-48K-ONNX](https://huggingface.co/ipsilondev/MossFormer2-SE-48K-ONNX), [crates.io/nnnoiseless](https://crates.io/crates/nnnoiseless), [crates.io/ort](https://crates.io/crates/ort), [crates.io/tract-onnx](https://crates.io/crates/tract-onnx).

---

## 2. Offline AI Portrait Matting & Background Removal (Zero-GPL, `<80 MiB` ONNX)

Powers CapStudio's **"Giant Words Behind Subject"** viral caption depth effect and **Virtual Green Screen / Bokeh Background** across 6 platforms with zero cloud calls.

### 2.1 Strict SPDX License & Size Audit (2026)

| Model | Verified Upstream Source | Exact SPDX License (Code / Weights) | Input Resolution | ONNX Size | Peak RAM (Est.) | Firewall Verdict |
|---|---|---|---|---|---|---|
| **`MediaPipe Selfie Segmentation`** | Google / `qualcomm/MediaPipe-Selfie-Segmentation` | `Apache-2.0` / `Apache-2.0` | `256×256` | **0.45 MB** (`454 kB`) | ~8–12 MiB | **PASS — 60fps Live Scrub/Preview Winner** |
| **`MODNet`** (Photographic / Webcam) | `ZHKKKe/MODNet` / `yakhyo/modnet` (AAAI 2022) | `Apache-2.0` / `Apache-2.0` (explicitly covers code, models & demos) | `512×512` (dynamic 32-aligned) | **25.9 MB** FP32 (~13 MB FP16) | ~55–72 MiB | **PASS — Primary Pro Hair-Matting Export Winner** |
| **`U²-Netp`** | `xuebinqin/U-2-Net` / `BritishWerewolf/U-2-Netp` | `Apache-2.0` / `Apache-2.0` | `320×320` | **4.57 MB** FP32 | ~25–35 MiB | **PASS — General Object / Product Cutout Tier** |
| **`U²-Net`** (Full) | `xuebinqin/U-2-Net` | `Apache-2.0` / `Apache-2.0` | `320×320` | **176.3 MB** | >220 MiB | **FAIL `<80 MiB` Gate** (Use `U²-Netp` or `MODNet`) |
| **`BiRefNet` / `BiRefNet_lite`** | `ZhengPeng7/BiRefNet` / `birefnet-lite-512` | `MIT` / `MIT` | `512×512` (`lite`) / `1024×1024` | **183 MB** FP32 (~92 MB FP16; no validated INT8) | `>300 MiB` (`1024` OOMs WASM/mobile; `deform_conv2d` opset-22) | **FAIL `<80 MiB` Mobile Gate** (Optional Desktop-only still/thumbnail mode) |
| **`BRIA RMBG-2.0` & `RMBG-3.0`** | `briaai/RMBG-2.0` / `briaai/RMBG-3.0` | **`CC-BY-NC-4.0`** (Commercial requires paid BRIA contract) | `1024×1024` | ~176 MB (`2.0`) | >350 MiB | **HARD BAN — Non-Commercial (`CC-BY-NC-4.0`)** |
| **`rembg` (Default Config)** | `danielgatis/rembg` | Wrapper `MIT`, **default weights `bria-rmbg` (`CC-BY-NC-4.0`)** | Varies | Varies | Varies | **HARD BAN Default** (Never bundle `rembg` defaults) |
| **`RobustVideoMatting` (RVM)** | `PeterL1n/RobustVideoMatting` | **`GPL-3.0`** (re-licensed Sep 16, 2021) | Dynamic | ~15 MB | ~45 MiB | **HARD BAN — Copyleft (`GPL-3.0`)** |

### 2.2 Winning Apache-2.0 Pipeline: "Giant Words Behind Subject" & Virtual Green Screen
- **Dual-Tier Matte Inference (`crates/capstudio-ai-offline/src/matting_onnx.rs`):**
  - **Interactive 60fps Preview:** `MediaPipe Selfie Segmentation` (`0.45 MB`, `Apache-2.0`) already registered in M7, upgraded with a **temporal EMA + One-Euro filter** (`alpha_t = lerp(alpha_{t-1}, raw_t, w_motion)`) to eliminate frame-to-frame edge flicker.
  - **High-Fidelity Export & Fine Hair Strands:** **`MODNet` (`modnet_webcam_portrait_matting.onnx`, `25.9 MB` FP32 / `~13 MB` FP16, `Apache-2.0`)** — trimap-free continuous 8-bit alpha matte (`[0.0..1.0]`), fitting well under both `<80 MiB` ONNX and `<150 MiB` mobile RAM gates. Switchable to **`U²-Netp` (`4.57 MB`, `Apache-2.0`)** for non-human object/product isolation.
- **3-Pass Zero-Copy WGSL Depth Compositor (`crates/capstudio-shaders/src/matte_composite.wgsl`):**
  1. **Layer 0 (Background):** Original decoded NV12 frame (or solid chroma `#00B140` virtual green screen / separable Gaussian bokeh background).
  2. **Layer 1 (Midground — Giant Captions):** M12 `vello_gpu 0.5.0` Sparse Strips kinetic caption texture rendered at full frame resolution **behind** the foreground alpha.
  3. **Layer 2 (Foreground Subject):** Original frame sampled via `R8Unorm` refined alpha matte (upscaled with joint bilateral edge-preserving filter against frame luma + 1 px color-decontamination spill suppression) composited `PREMULTIPLIED_ALPHA` over Layer 1.
- **Compliance Enforcement:** Add `rmbg-2.0`, `rmbg-3.0`, `bria-rmbg`, and `robustvideomatting` / `rvm` to `SpdxModelLicenseFirewall` denylist and `tools/capstudio-arch-guard.py`.

*Sources:* [ZHKKKe/MODNet](https://github.com/ZHKKKe/MODNet), [yakhyo/modnet](https://github.com/yakhyo/modnet), [briaai/RMBG-2.0](https://huggingface.co/briaai/RMBG-2.0), [Bria 2026 License Audit](https://bria.ai/blog/self-hostable-background-removal-model-licenses), [ZhengPeng7/BiRefNet](https://github.com/zhengpeng7/birefnet), [birefnet-lite-512](https://www.modelscope.cn/models/sangsq/birefnet-lite-512), [BritishWerewolf/U-2-Netp](https://huggingface.co/BritishWerewolf/U-2-Netp), [qualcomm/MediaPipe-Selfie-Segmentation](https://huggingface.co/qualcomm/MediaPipe-Selfie-Segmentation), [PeterL1n/RobustVideoMatting](https://github.com/PeterL1n/RobustVideoMatting).

---

## 3. 2026 Short-Form Viral Retention Analytics & Automated Pacing

CapStudio M6 shipped 5-platform `SafeZonePlatform` overlays and M11 shipped filler-word ripple cuts. M13 upgrades this into an **offline, deterministic Retention & Pacing Engine** grounded in verified December 2026 platform specs.

### 3.1 Verified 2026 Vertical Safe-Zone Matrix (`1080×1920`; double for 4K `2160×3840`)

| Platform (Dec 2026 Specs) | Top Clear | Bottom Clear | Left Clear | Right Clear | Special Exclusion / Feed Crop |
|---|---|---|---|---|---|
| **YouTube Shorts** (Google ad template) | `288 px` (15%) | `672 px` (35%) | `48 px` | `192 px` | Safe box `840×960 px` |
| **Instagram Reels** (Meta 2026 guidance) | `269–270 px` (14%) | `670–672 px` (35%) | `65 px` (6%) | `65 px` (+ right icons) | Profile grid crops to `3:4` (`1080×1440`) & legacy `1:1` (`1080×1080`) center |
| **TikTok In-Feed** (Ad template / Organic) | `240 px` (org `210`) | `660 px` (org `540–620`) | `120 px` (org `60`) | `120 px` + button col (`180×420` at `x:780–960, y:840–1260`; org `205`) | Long captions / Shop links push bottom to `620–660 px` |
| **Universal Cross-Post Safe Box** (All 3) | **`288 px`** | **`672 px`** | **`120 px`** | **`192 px`** (+ TikTok button col) | **Default CapStudio auto-layout clamp for Vello captions** |

### 3.2 2026 Retention Benchmarks & Methodological Guardrails
- **Verified Large-Sample Engagement (Socialinsider 2026, 69M videos):** TikTok `2.60%` avg (`6.0%` for 15–30 s brand clips), Instagram Reels `0.45%`, YouTube Shorts `0.30%` (only platform rising YoY from `0.27%`).
- **Retention & Loop Targets (Increditors / ByteCap 2026):** YouTube Shorts `70–80%+` APV on 30 s (`>100%` APV via circular loop on 15 s); TikTok `<30 s` `60–85%` completion (`1.2+` loops); Instagram Reels `<30 s` `25–50%` completion + `>0.5%` saves-to-plays.
- **3-Second Hook Reality Check:** As audited by Fastlane (Sep 2026), **no primary study substantiates a single universal "3-second hook %" cutoff** (commonly quoted percentages originate from unsourced blogs). What *is* verified across platform retention curves is the **0–3 s Swipe Zone** — requiring a visual motion, cut, or on-screen text pattern interrupt within the **first 2 frames (`<= 33–67 ms`)**, eliminating silent intros, and replacing verbal sign-offs ("thanks for watching") with seamless circular loop cuts.

### 3.3 Pure-Rust Automated Pacing & Retention Engine Design
- **Crate:** `crates/capstudio-timeline/src/retention_analytics.rs` + `crates/capstudio-audio/src/silence_cut.rs` (zero extra ML weights; reuses M6 `earshot 2.0.0` VAD, M7 `BlazeFace` subject bbox, M10 DTW word timestamps, M7 `kurbo` keyframes).
- **4 Deterministic Heuristics:**
  1. **Auto Dead-Air Ripple Trimmer:** Flags segments where `VAD == false` AND RMS `< -38 dBFS` for `>= 280 ms` (user range `150–500 ms`). Retains `40 ms` pre-roll + `60 ms` post-roll natural breath padding and applies a `15 ms` equal-power cosine audio crossfade to prevent zero-crossing clicks.
  2. **Pattern-Interrupt Watchdog (`3–5 s` Pacing Rule):** Scans combined cut, B-roll, zoom-keyframe, and graphic-overlay tracks for static intervals `> 3.5 s` (configurable `2.5–5.0 s`). Emits `RetentionWarning::StaticShot` timeline markers with 1-click auto-fix.
  3. **Automated Emphasis-Zoom Injector:** Detects vocal emphasis peaks (`>= +4.5 dB` above 2.0 s rolling RMS mean aligned to a DTW word boundary, `>= 2.5 s` cooldown) and writes atomic `TimelineCommand` `kurbo` cubic-Bézier / damped-spring `1.00× → 1.12×` punch-in keyframes centered on the M7 `BlazeFace` eye-line (kept inside the upper-third safe zone).
  4. **Local Retention Readiness Score (`0–100`):** Weighted pure-Rust diagnostic panel (no deceptive "viral %" predictions) scoring: (a) **0–3 s Hook Readiness** (caption/motion present within first `100 ms`), (b) **Dead-Air Ratio** (`%` silence `> 280 ms`), (c) **Pacing Variance** (longest static shot `<= 4.0 s`), (d) **Universal Safe-Zone Overlap** (0 px Vello caption collision against `288/672/120/192`), and (e) **Loop-Cut Check** (flags trailing silence or sign-off phrases in final `1.5 s`).

*Sources:* [Chipscat Dec 2026 Safe Zones](https://www.chipscat.com/en/blog/safe-zone-tiktok-reels-shorts/), [CreateThat Dec 2026 Pixel Guide](https://www.createthat.ai/blog/reels-tiktok-shorts-safe-zones), [Fastlane 2026 Short-Form Benchmarks](https://www.fastlane.ai/blog/short-form-video-benchmarks), [Increditors 2026 Retention Benchmarks](https://increditors.com/video-retention-benchmarks/), [ByteCap 2026 Retention Analysis](https://www.bytecap.io/blog/optimal-short-form-video-length-retention-analysis), [HeyMark Oct 2026 Retention Guide](https://heymark.ai/en/guides/short-form-video-retention/).

---

## 4. Zero-Copy 4K60 Scrubbing Frame-Cache Ring & Hardware Decode Bridge (`<128 MiB`)

M7 implemented 6-platform hardware decoder traits (`apple_vt`, `win_mf`, `android_mc`, `linux_vaapi`, `web_codecs`) and M10 implemented the 3-slot output swap ring (`ExternalTextureTarget`). M13 bridges **decoded hardware video frames directly into `wgpu 31.0.1` (`MIT OR Apache-2.0`) GPU textures** with zero CPU `memcpy` and a hard `<128 MiB` VRAM/RAM cap.

### 4.1 Exact 4K60 Memory Math & Dual-Tier `<128 MiB` Budget

| Texture Format | Resolution | Bytes / Frame | MiB / Frame | Slots in `128 MiB` | CapStudio M13 Allocation |
|---|---|---|---|---|---|
| **RGBA8 (Avoid for Ring)** | `3840×2160` | `33,177,600 B` | `31.64 MiB` | `4` (too small) | **Banned** for frame-cache ring; only 1–2 final composite outputs |
| **NV12 Biplanar (`R8` Y + `Rg8` UV)** | `3840×2160` | `12,441,600 B` | **`11.87 MiB`** | `10` | **8 active playback slots = `94.9 MiB`** (`2` back + `1` current + `5` lookahead) |
| **NV12 Scrub Proxy (540p I-Frames)** | `960×540` | `777,600 B` | **`0.74 MiB`** | `172` | **32 GOP-keyframe scrub slots = `23.7 MiB`** |
| **Combined Ring Total** | Dual-Tier | — | — | **40 cached frames** | **`118.6 MiB` (`9.4 MiB` safety headroom under `128 MiB` cap)** |

**Why NV12 Native Import Matters:** Importing decoded YUV420 biplanar surfaces directly into WGSL (`texture_2d<f32>` `R8Unorm` + `Rg8Unorm`, or `texture_external` on WebGPU) cuts VRAM bandwidth and footprint by **2.67×** vs RGBA8 and performs BT.709/BT.2020 color-matrix conversion for free inside the existing M6/M7 compositor shader pass.

### 4.2 6-Platform Zero-Copy Decode → `wgpu 31.0.1` Import Matrix

Evaluate **`wgpu-external-frame = "0.5.0"`** (`Apache-2.0 OR MIT`, Dec 2026, `water-rs/wgpu-external-frame`) as a verified zero-copy `wgpu-hal` adapter (or vendor its thin `hal` bridge inside `crates/capstudio-render/src/hw_import/`):

| Platform | Hardware Decoder | Native Zero-Copy Handle | `wgpu 31.0.1` / GPU Import Path | Synchronization & Release Contract |
|---|---|---|---|---|
| **macOS / iOS** | `VideoToolbox` (`VTDecompressionSession`) | `CVPixelBuffer` (`420v`/`420f` or 10-bit `x420`) → `IOSurfaceRef` | `MTLDevice::newTextureWithDescriptor:iosurface:plane:` (`R8Unorm` Y + `Rg8Unorm` UV; `R16`/`Rg16` 10-bit) | Retain `CVPixelBuffer` in ring slot; `CVPixelBufferRelease` only after `wgpu::SubmissionIndex` completes |
| **Windows** | `Media Foundation` (`IMFDXGIDeviceManager` + D3D11) | `ID3D11Texture2D` (NV12) → `IDXGIResource1::CreateSharedHandle` (`HANDLE`) | `ID3D12Device::OpenSharedHandle` → `wgpu-hal` D3D12 texture views (Y/UV subresources) | Cross-API `ID3D11Fence` / `ID3D12Fence` wait before WGSL sample; `CloseHandle` on eviction |
| **Android** | `AMediaCodec` → `AImageReader` (`USAGE_GPU_SAMPLED_IMAGE`) | `AHardwareBuffer` (`AImage_getHardwareBuffer`) | Vulkan `VK_ANDROID_external_memory_android_hardware_buffer` + `VkSamplerYcbcrConversion` | Import acquire sync FD into `VkSemaphore`; call `AImage_delete` / `AHardwareBuffer_release` post-fence |
| **Linux** | `VA-API` (`cros-libva 0.0.13`, `BSD-3-Clause`) | `vaExportSurfaceHandle(DRM_PRIME_2)` → DMA-BUF FD | Vulkan `VK_EXT_external_memory_dma_buf` (fallback: EGL `EGL_LINUX_DMA_BUF_EXT`) | Explicit `vaSyncSurface` / DMA-BUF `SYNC_IOC_WAIT`; `close(fd)` + return `VASurfaceID` to pool on eviction |
| **Web (`wasm32`)** | `WebCodecs` (`web_sys::VideoDecoder`) | `web_sys::VideoFrame` | WebGPU `GPUDevice::importExternalTexture({ source: videoFrame })` (`WGSL texture_external`) | Strictly invoke `videoFrame.close()` on LRU eviction (prevents Chromium/Safari GPU OOM) |

### 4.3 Bounded LRU Frame-Cache Ring Architecture (`crates/capstudio-render/src/frame_cache.rs`)
- **Key & Indexing:** `FrameKey { clip_id: ClipId, pts: RationalTime }` stored in an O(1) bounded LRU map (`lru` / fixed slab, zero per-frame heap allocs verified by M8.7 `dhat` leak gate).
- **Generation-Fenced Lifecycle:** Every `CachedGpuFrame` stores `{ handle: PlatformFrameHandle, y_view, uv_view, byte_size: usize, generation: u64, last_submission: Option<wgpu::SubmissionIndex> }`.
- **Eviction & Scrub Pre-Fetch Policy:**
  - **Hard Cap Guard:** Before admitting a frame of size `S`, evict least-recently-used entries outside `[playhead - 2, playhead + 5]` until `used_bytes + S <= 128 * 1024 * 1024`. Never drop an OS handle until `device.poll(Maintain::WaitForSubmissionIndex(idx))` confirms GPU read completion.
  - **Bidirectional Scrub State Machine:** On rapid scrubber drag (`|velocity| > 2×`), cancel pending B/P-frame decodes, serve instant `540p` I-frame ring hits (`<8 ms`), and trigger async 4K GOP decode only when scrubber velocity settles (`<50 ms` debounce).
  - **Software Fallback:** When hardware decode or external memory extensions are unavailable (headless CI, software Mesa), seamlessly populate the same `CachedGpuFrame` NV12 `R8Unorm`/`Rg8Unorm` textures via `queue.write_texture()` under the exact same `128 MiB` budget.

*Sources:* [crates.io/wgpu 31.0.1](https://crates.io/crates/wgpu), [water-rs/wgpu-external-frame 0.5.0](https://github.com/water-rs/wgpu-external-frame), [MDN WebCodecs + WebGPU](https://developer.mozilla.org/en-US/docs/Web/API/WebCodecs_API/Using_the_WebCodecs_API), [Android AHardwareBuffer NDK](https://developer.android.com/ndk/reference/group/a-hardware-buffer), [Vulkan VK_EXT_external_memory_dma_buf](https://docs.vulkan.org/refpages/latest/refpages/source/VK_EXT_external_memory_dma_buf.html), [ThiyaMediaEngine Vulkan AHB 4K](https://github.com/ghimanshu383/ThiyaMediaEngine-Android_playerSDK).

---

## 5. Proposed Milestone 13 Checklist (`M13.1`–`M13.4`)

*Ready to append verbatim to `docs/MASTER_BUILD_PLAN.md`:*

```markdown
## Milestone 13 — Neural Voice Studio, Apache-2.0 Depth Captions, 2026 Retention Pacing & Zero-Copy 4K60 Scrub Ring (Planned)
- [ ] **M13.1 — Offline Neural Speech Enhancement (`crates/capstudio-ai-offline`, `crates/capstudio-audio`, `apps/capstudio_app`)**: Integrate 3-tier `SpeechEnhancerRouter` (`DeepFilterNet3` 48 kHz `MIT OR Apache-2.0` `~8.5 MB` ONNX → `GTCRN` 16 kHz `MIT` `<1 MB` STT pre-filter → pure-Rust `nnnoiseless 0.5.2` `BSD-3-Clause` instant/WASM fallback) behind `ort 2.0.0-rc.15` `SequentialSessionOrchestrator` (`<50 MiB` ONNX / `<150 MiB` mobile RAM gate) with dry/wet `atten_lim_db` control and Flutter Studio Voice Clean toggle.
- [ ] **M13.2 — Apache-2.0 Portrait Matting & "Giant Words Behind Subject" (`crates/capstudio-ai-offline`, `crates/capstudio-shaders`, `crates/capstudio-render`)**: Add `MODNet` (`Apache-2.0`, `25.9 MB` FP32 / `~13 MB` FP16) high-fidelity hair matting + `U²-Netp` (`Apache-2.0`, `4.57 MB`) object cutout alongside temporally smoothed `MediaPipe Selfie Segmentation` (`0.45 MB`, 60fps preview), wire 3-layer WGSL depth compositor (`BG` → `vello_gpu` giant captions → foreground matte + spill suppression), and hard-ban `RMBG-2.0`/`3.0` (`CC-BY-NC-4.0`) & `RobustVideoMatting` (`GPL-3.0`) in `SpdxModelLicenseFirewall` + `capstudio-arch-guard.py`.
- [ ] **M13.3 — 2026 Short-Form Retention Analytics & Automated Pacing (`crates/capstudio-timeline`, `crates/capstudio-audio`, `apps/capstudio_app`)**: Update `SafeZonePlatform` to verified Dec 2026 TikTok/Reels/Shorts + Universal (`288/672/120/192 px`) safe boxes, implement pure-Rust Auto Dead-Air Ripple Trimmer (`earshot` VAD + `-38 dBFS` / `>=280 ms` + `15 ms` cosine crossfade), `3.5 s` static-shot pattern-interrupt watchdog, BlazeFace-centered vocal emphasis-zoom keyframe injector (`1.00×→1.12×`), and deterministic `0–100` Retention Readiness Inspector.
- [ ] **M13.4 — Zero-Copy 4K60 Scrubbing Frame-Cache Ring (`crates/capstudio-render`, `crates/capstudio-container`, `crates/capstudio-qa`)**: Build `<128 MiB` dual-tier NV12 LRU GPU ring (`8×` 4K `94.9 MiB` + `32×` 540p I-frames `23.7 MiB`) bridging VideoToolbox (`IOSurface`), Media Foundation (`DXGI HANDLE`), AMediaCodec (`AHardwareBuffer`), VA-API (`DMA-BUF`), and WebCodecs (`importExternalTexture`) into `wgpu 31.0.1` via `wgpu-external-frame 0.5.0` (`Apache-2.0 OR MIT`) with generation-fenced eviction and `dhat` zero-leak CI verification.
```
