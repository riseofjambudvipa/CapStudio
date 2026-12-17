# CapStudio — Milestone 16 Research Blueprint: Next-Gen Pro NLE, 10-Bit HDR, Multilingual On-Device Audio AI & Agentic Collaboration

- **Date:** 2026-12-17
- **Status:** Proposed Blueprint (`M16.1`–`M16.6`) — Research Only (No code or `MASTER_BUILD_PLAN.md` modified)
- **Compliance Policy:** Strictly **Zero-GPL** (`MIT` / `Apache-2.0` / `BSD-2-Clause` / `BSD-3-Clause` / `BSD-3-Clause-Clear` / `CC-BY-4.0` weights only); zero hardcoded OS paths; `<500 LOC`/file modular ceiling; 6-platform parity (`Linux`, `Windows`, `macOS`, `Android`, `iOS`, `Web/WASM`).

---

## 1. Executive Research Update: What Changed in 2026 vs. Milestones 12–15

Milestones 12–15 established CapStudio's Zero-GPL foundation: Vello sparse-strip vector captions (`M12.1`), WebGPU/WebCodecs/OPFS browser export (`M12.2`), 3-tier SDR video encoder routing (`M12.3`), `<150 MiB` ONNX TTS + lip-sync (`M12.4`), broadcast voice DSP + `DeepFilterNet3`/`GTCRN` denoising + Apache-2.0 portrait matting (`M13.1`–`M13.2`), retention pacing (`M13.3`), `<128 MiB` 4K60 NV12 scrub ring (`M13.4`), and unified 36-symbol C-ABI FFI + 6-platform shell polish (`M14`–`M15`).

Between late 2025 and December 2026, six concrete ecosystem shifts have opened the next tier of professional NLE capability without violating CapStudio's Zero-GPL firewall:

1. **Streaming Edge ASR & Indic Code-Switching Maturity:** Whisper `large-v3-turbo` (`MIT`) remains the 99-language multilingual baseline, while **Moonshine v2** (`MIT` for streaming English/new streaming checkpoints) introduced an Ergodic Streaming Encoder running in `165–269 ms` on desktop CPU (27M–245M params). Critically for Indian creators, **AI4Bharat `IndicConformer-600M-Multi`** (`MIT`, 22 scheduled Indian languages, Hybrid CTC+RNNT ONNX) and **ARTPARK/IISc `SraVaani-1.0`** (`MIT`, Aug 2026, 60+ Indian languages/dialects, Hybrid TDT-CTC) now close the Hindi/Hinglish and regional dialect accuracy gap that European-only models (`Parakeet-TDT 0.6B v3`, `CC-BY-4.0`, 25 European languages, no Devanagari) cannot cover.
2. **Permissive 48 kHz Neural Dereverb & Speech Separation (Without Demucs/UVR License Traps):** `M13.2` shipped speech denoising (`DeepFilterNet3` + `GTCRN`), but creators still lack neural dereverb and voice/music separation. In 2026, **ClearerVoice-Studio `MossFormer2`** (`Apache-2.0`, Tongyi Lab — `MossFormer2_SE_48K`, `MossFormer2_SS_16K`, `MossFormer2_SR_48K`) provides commercially safe ONNX dereverb, speech separation, and 48 kHz super-resolution—avoiding the widely misunderstood research-only weight restrictions on `Demucs` (MusDB training restriction) and undocumented `BS-RoFormer`/`UVR5` checkpoints.
3. **10-Bit HDR (`Rec.2100 PQ` / `HLG`) & `ACES 2.0` / `AgX` Color Pipelines:** `capstudio-render` currently outputs 8-bit TV-range `BT.709` (`rgba_to_yuv420p_bt709.wgsl`). In 2025–2026, **ACES 2.0** (JMh output transform, bundled in OpenColorIO 2.5.2, May 2026) and **Troy Sobotka's `AgX`** (`MIT`, Benjamin Wrensch polynomial approximation) became the pro standard for log/HDR grading without hue-skew artifacts. Pure WGSL implementations in `wgpu 31` / `naga 31` over `Rgba16Float` linear surfaces deliver 1:1 preview=export HDR across all 6 platforms with zero C++ OCIO build bloat.
4. **6-Platform 10-Bit Hardware Encoding & Vulkan Video (`gpu-video`):** On Linux, `vk-video` (`MIT`, Software Mansion) graduated in 2026 to **`gpu-video`** with zero-copy `wgpu::Texture` Vulkan Video encode/decode (`VK_KHR_video_encode_*`). Combined with `P010` 10-bit paths in VideoToolbox, Media Foundation, `AMediaCodec`, VA-API, and `shiguredo_mp4` HDR box signaling (`colr`/`nclx`, `mdcv`, `clli`), CapStudio can ship native 10-bit HDR export on desktop/mobile while cleanly capability-probing WebCodecs (`av01.0.08M.10` / `hev1.2.4.L120.B0`) and falling back to AgX-tonemapped 8-bit SDR when browsers lack hardware HBD encode.
5. **OTIO `0.18.1` / FCPXML `1.11–1.13` Conform Parity & C2PA `2.5` Conformance:** `capstudio-interchange` handles basic `Timeline.1`/`Clip.2`/`Gap.1`/`Transition.1`, but pro conform with DaVinci Resolve and Final Cut Pro requires time-warps (`LinearTimeWarp`, `FreezeFrame`, FCPXML `<timeMap>` / `<conform-rate>`), nested compound clips, and audio role/lane metadata with structured lossy-conversion warnings. Simultaneously, C2PA deprecated its Interim Trust List on `2025-12-31` in favor of the **C2PA Conformance Program** and **C2PA Specification 2.5** (`c2pa-rs 0.92+`, `MIT OR Apache-2.0`), making strict Trust List validation, `c2pa.actions.v2` ingredient chains, and `c2pa.hash.bmff.v3` hard bindings mandatory for platform verification.
6. **Stateless MCP `2026-07-28` & Loro `1.0` CRDT Live Review:** On `2026-07-28`, the Linux Foundation Agentic AI Foundation finalized the **stateless MCP `2026-07-28`** spec: sessions/initialize handshakes were removed, `server/discover` became mandatory, `tools/list` became deterministic and cacheable (`ttlMs`, `cacheScope`), change notifications unified under `subscriptions/listen`, and long-running jobs moved to the `io.modelcontextprotocol/tasks` extension. Meanwhile, **Loro `1.0`** (`MIT`, Oct 2026) stabilized its binary CRDT format across Rust, WASM, and Swift—enabling frame-accurate live review branches and delta sync on top of `capstudio-collab`.

---

## 2. Verified License & Feasibility Matrix (Zero-GPL Firewall)

All approved models, specifications, and crates below were audited against `deny.toml` and CapStudio's commercial Zero-GPL policy as of December 2026.

### 2.1 Approved Commercial-Safe Stack (`MIT` / `Apache-2.0` / `BSD` / `CC-BY-4.0`)

| Domain | Component / Model / Spec | Verified License | Size / Runtime Budget | 6-Platform Feasibility | Primary Source |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Streaming Edge ASR** | **Moonshine v2** (Streaming Tiny/Small/Medium ONNX) | `MIT` (streaming v2 & English checkpoints only) | `27M–245M` (`~30–180 MiB` INT8), `165–269 ms` CPU | All 6 (ONNX via `ort` / WASM) | [Moonshine AI / Micdrop 2026 Audit](https://micdrop.dev/blog/top-open-source-speech-to-text-models) |
| **Multilingual / Hinglish ASR** | **Whisper `large-v3-turbo`** (ONNX INT4/INT8) | `MIT` | `809M` (`~450 MiB` INT4 desktop / `tiny`/`base` mobile) | Desktop + Mobile (tier-gated) | [Northflank 2026 STT Audit](https://northflank.com/blog/best-open-source-speech-to-text-stt-model-in-2026-benchmarks) |
| **Indian Languages / Hindi-Hinglish** | **AI4Bharat `IndicConformer-600M-Multi`** & **ARTPARK `SraVaani-1.0`** | `MIT` (both) | `600M` (`~300–450 MiB` INT8 ONNX); 22 / 60+ Indian langs | Desktop + high-RAM Mobile | [AI4Bharat HF](https://huggingface.co/ai4bharat/indic-conformer-600m-multilingual), [Simplismart 2026](https://simplismart.ai/blog/voice-ai-models-indian-languages) |
| **European Fast Offline ASR** | **NVIDIA `Parakeet-TDT 0.6B v3`** (ONNX INT8) | `CC-BY-4.0` (permissive w/ attribution; no Devanagari) | `600M` (`~320 MiB` INT8), `18–30x` RT CPU | Optional European pack | [NVIDIA HF Card](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3) |
| **Neural Dereverb & Stem/Speech Sep** | **ClearerVoice-Studio `MossFormer2`** (`SE_48K`, `SS_16K`, `SR_48K`) | `Apache-2.0` | `~45–95 MiB` ONNX FP16/INT8 | Desktop + Mobile | [ClearerVoice-Studio](https://github.com/modelscope/ClearerVoice-Studio), [audio.cpp License Audit](https://github.com/0xShug0/audio.cpp/blob/main/docs/model_licenses.md) |
| **Real-Time Speech Denoise** | **DeepFilterNet3** & **GTCRN** (`gtcrn_simple.onnx`) | `MIT OR Apache-2.0` / `MIT` | `2.14M` (`~9 MiB`, `30 ms` latency) / `<1 MiB` (`0.038` RTF) | All 6 (incl. Web/WASM) | [DeepFilterNet](https://github.com/rikorose/deepfilternet), [Voice Focus 2026](https://dev.to/lovestaco/primary-speaker-isolation-voice-focus-models-for-developers-tested-hands-on-18m1) |
| **HDR Tone Mapping** | **AgX** (Troy Sobotka + Wrensch polynomial) & **ACES 2.0 JMh** | `MIT` / Open Academy Spec (`BSD-3` OCIO reference) | `<5 KiB` pure WGSL (`naga 31`, zero C++ deps) | All 6 (`wgpu 31` / WebGPU) | [ThreeRT Notices](https://github.com/meshy-dev/ThreeRT/blob/main/THIRD_PARTY_NOTICES.md), [Color Spaces ACES 2.0](https://color-space.io/aces2-jmh) |
| **Vulkan Video 10-Bit HW** | **`gpu-video`** (renamed from `vk-video` in 2026) | `MIT` | Pure Rust + `ash` + zero-copy `wgpu::Texture` | Linux + Windows Vulkan | [lib.rs `vk-video` -> `gpu-video`](https://lib.rs/crates/vk-video) |
| **NLE Interchange** | **OpenTimelineIO `0.18.1`** JSON schema & **FCPXML `1.11–1.13`** | `Apache-2.0` / Open XML spec | Pure Rust (`serde_json` + `quick-xml 0.39`) | All 6 | [ASWF OTIO Releases](https://github.com/PixarAnimationStudios/OpenTimelineIO/releases) |
| **Content Provenance** | **C2PA `2.5` Spec** (`c2pa.hash.bmff.v3` + `c2pa-rs 0.92+` parity) | `MIT OR Apache-2.0` | Pure Rust (`ed25519-dalek 3` + `sha2 0.11`) | All 6 | [C2PA 2.5 Spec](https://spec.c2pa.org/specifications/specifications/2.5/specs/C2PA_Specification.html), [docs.rs `c2pa`](https://docs.rs/c2pa/latest/src/c2pa/crypto/cose/time_stamp_storage.rs.html) |
| **Agentic Protocol** | **MCP `2026-07-28`** (Stateless JSON-RPC + `tasks` extension) | Open Spec (Agentic AI Foundation / Linux Foundation) | Pure Rust localhost HTTP/1.1 + `json-patch 6` | Desktop (+ optional loopback) | [MCP `2026-07-28` Spec](https://modelcontextprotocol.io/specification/2026-07-28) |
| **Live CRDT Collab** | **Loro `1.0`** (`loro = "1"`) | `MIT` | Stable binary delta/snapshot format | All 6 (Rust + WASM + FFI) | [Loro 1.0 Release](https://loro.dev/blog/v1.0) |

### 2.2 Explicit Ban List (Enforced by `SpdxModelLicenseFirewall` & `deny.toml`)

| Banned Component / Model | Reason for Hard Ban | Safe Replacement in M16 |
| :--- | :--- | :--- |
| **Moonshine legacy non-English models** (v1 non-streaming) | **Moonshine Community License** — expires above `$1M` annual revenue + mandatory attribution badge | Moonshine v2 streaming (`MIT`) + Whisper `large-v3-turbo` (`MIT`) + IndicConformer (`MIT`) |
| **Facebook/Meta `Demucs` pre-trained weights** | Code is `MIT`, but **pre-trained weights are research-only** due to MusDB dataset terms ([Issue #327](https://github.com/facebookresearch/demucs/issues/327)) | ClearerVoice-Studio `MossFormer2` (`Apache-2.0`) |
| **`BS-RoFormer` / `UVR5` / `MDX-Net` community weights** | Undocumented checkpoint provenance or `CC-BY-NC` terms; re-tagged mirrors are legally unsafe ([Subtitld Audit](https://subtitld.org/addons/audio-separator)) | `MossFormer2_SE_48K` / `SS_16K` (`Apache-2.0`) + `DeepFilterNet3` (`MIT`/`Apache-2.0`) |
| **Meta `MMS` / `NLLB-200` / `SeamlessM4T v2`** | `CC-BY-NC 4.0` (non-commercial) | `IndicConformer-600M-Multi` (`MIT`) / `SraVaani-1.0` (`MIT`) |
| **Alibaba `SenseVoice-Small` / `FunASR` checkpoints** | Custom FunASR license ("reference and learning purposes only") | Whisper `large-v3-turbo` (`MIT`) + `DeepFilterNet3` |
| **NVIDIA `canary-1b` (v1) / `nemotron-speech-streaming-en`** | `CC-BY-NC` (v1) / restrictive NVIDIA Open Model License guardrail termination clause | `Parakeet-TDT 0.6B v3` (`CC-BY-4.0`) or `Moonshine v2` (`MIT`) |
| **IBM `granite-speech-5.0-470m-turboctc-nc` / Vosk NC** | `CC-BY-NC-SA 4.0` (copyleft + non-commercial) | `Whisper` (`MIT`) / `Moonshine v2` (`MIT`) |
| **`FFmpeg` (`GPL`/`LGPL`), `x264`/`x265`, `RMBG-2.0/3.0`, `RVM`** | `GPL`/`LGPL` or `CC-BY-NC` (already banned in M12–M15) | OS HW Encoders + `gpu-video` (`MIT`) + `shiguredo_svt_av1` (`BSD-3-Clause-Clear`) |

---

## 3. Milestone 16 (`M16.1`–`M16.6`) Implementation Blueprint

All tasks enforce CapStudio's `<500 LOC`/file modularity rule, zero hardcoded OS paths (resolved via runtime config/env/app-data directories), and 100% panic-safe C-ABI FFI boundaries.

### M16.1 — Multi-Engine Streaming ASR & Hindi/Hinglish Code-Switching Router
- **Goal:** Upgrade offline transcription from single-engine Whisper to a license-firewalled multi-engine `AsrEngineRouter` supporting sub-300 ms live streaming captions (Moonshine v2), 99-language Hinglish (`Whisper large-v3-turbo` INT4), and 22–60+ Indian languages (`IndicConformer-600M-Multi` / `SraVaani-1.0`) with deterministic word-level timestamps.
- **Exact Targets & `<500 LOC` Breakdown:**
  - `crates/capstudio-ai-offline/src/asr_router.rs` (`<350 LOC`): `AsrEngineKind` (`MoonshineV2Streaming`, `WhisperTurboInt4`, `IndicConformerMulti`, `SraVaaniTdt`, `ParakeetTdtV3`), language/script router (Devanagari + Latin Hinglish detection), and `SpdxModelLicenseFirewall` rules banning Moonshine Community License / `CC-BY-NC`.
  - `crates/capstudio-ai-offline/src/moonshine_stream.rs` (`<320 LOC`): Chunked 16 kHz Ergodic Streaming Encoder ring buffer + incremental word-timestamp emitter over `ort 2.0.0-rc.15`.
  - `crates/capstudio-ai-offline/src/indic_code_switch.rs` (`<280 LOC`): Hybrid CTC/TDT token merger + Hinglish script normalizer (Devanagari ↔ Romanized Hinglish dual-script caption emission).
  - `crates/capstudio-bridge/src/ffi_ai_offline.rs` (`<150 LOC` delta): Export `capstudio_asr_route_and_probe_json` and `capstudio_asr_stream_chunk_json`.
  - `apps/capstudio_app/lib/features/editor/transcription_panel.dart` (`<180 LOC` delta): Add engine selector (`Auto`, `Moonshine v2 Live`, `Whisper Turbo INT4`, `IndicConformer`), Hinglish script toggle (`Devanagari` / `Romanized` / `Dual`), and live license badge.
- **Verification Criteria:**
  - `cargo test -p capstudio-ai-offline` passes unit tests verifying: (1) license firewall rejects `MoonshineCommunity`, `CC-BY-NC`, and `FunASR` manifests; (2) Hinglish utterance routes deterministically to `IndicConformerMulti`/`WhisperTurboInt4` rather than `ParakeetTdtV3`; (3) streaming chunk overlap produces monotonic non-overlapping word timestamps.
  - `cargo deny check` and Flutter widget tests on `TranscriptionPanel` pass with zero warnings.

### M16.2 — Zero-GPL 48 kHz Neural Dereverb & Permissive Speech Separation (`MossFormer2`)
- **Goal:** Extend `M13.2` speech denoising with commercially safe 48 kHz neural dereverb, two-speaker/dialogue-vs-noise separation, and 16 kHz→48 kHz bandwidth super-resolution using `Apache-2.0` `MossFormer2` ONNX models.
- **Exact Targets & `<500 LOC` Breakdown:**
  - `crates/capstudio-ai-offline/src/mossformer_onnx.rs` (`<360 LOC`): `MossFormer2Profile` (`Se48kDereverb`, `Ss16kSeparate`, `Sr48kSuperRes`), chunked overlap-add STFT framing (`<120 MiB` peak RAM budget), and strict SHA-256 + `Apache-2.0` manifest enforcement (explicitly rejecting `Demucs` weights and undocumented `BS-RoFormer` checkpoints).
  - `crates/capstudio-audio/src/stem_mixer.rs` (`<280 LOC`): Pure-Rust 2-bus dialogue/background stem gain, phase-aligned dry/wet dereverb blend, and LUFS-locked auto-makeup (`-14 LUFS` / `-16 LUFS`).
  - `crates/capstudio-bridge/src/ffi_denoise_depth.rs` (`<140 LOC` delta): Export `capstudio_audio_dereverb_separate_json` with bounded buffer ceilings.
  - `apps/capstudio_app/lib/features/editor_panels/denoise_depth_panel.dart` (`<160 LOC` delta): Add Dereverb intensity slider, Dialogue Isolation toggle, and 48 kHz Super-Res switch with before/after audition toggle.
- **Verification Criteria:**
  - `cargo test -p capstudio-ai-offline -p capstudio-audio` verifies overlap-add reconstruction error `< -60 dB` on unity pass-through, peak memory estimate `< 128 MiB`, and hard rejection of `Demucs-MusDB` / `BS-RoFormer-Unknown` model descriptors.
  - FFI roundtrip test in `capstudio-bridge` validates panic safety on invalid sample rates and oversized buffers.

### M16.3 — 10-Bit HDR (`Rec.2100 PQ` / `HLG`) & `AgX` / `ACES 2.0 JMh` WGSL Color Pipeline
- **Goal:** Upgrade `capstudio-shaders` and `capstudio-render` from 8-bit `BT.709` to a scene-referred linear `Rgba16Float` HDR color pipeline with pure-WGSL `AgX` and `ACES 2.0 JMh` tone-mapping plus `P010` 10-bit YUV compute packing.
- **Exact Targets & `<500 LOC` Breakdown:**
  - `crates/capstudio-shaders/src/wgsl/hdr_transfer_pq_hlg.wgsl` (`<220 LOC`): SMPTE ST 2084 (PQ) and ARIB STD-B67 (HLG) OETF/EOTF + `BT.709` ↔ `BT.2020` gamut matrix transforms.
  - `crates/capstudio-shaders/src/wgsl/tonemap_agx_aces2.wgsl` (`<300 LOC`): Troy Sobotka `AgX` (inset matrix + Benjamin Wrensch 6th-order polynomial + punchy look) and `ACES 2.0` JMh perceptual tone-scale approximation for SDR/HDR target peak nits (`100` / `600` / `1000` nits).
  - `crates/capstudio-shaders/src/hdr_color.rs` (`<260 LOC`): `ColorWorkingSpace` (`SdrBt709`, `HdrRec2100Pq`, `HdrRec2100Hlg`), `ToneMapOperator` (`None`, `AgX`, `AgXPunchy`, `Aces2Jmh`), `naga 31` WGSL validation, and uniform buffer structs.
  - `crates/capstudio-render/src/wgsl/rgba16f_to_p010_bt2020.wgsl` (`<180 LOC`): Compute shader packing linear/PQ `Rgba16Float` into 10-bit narrow-range `BT.2020` `P010` (`Y` 16-bit LE top-aligned + interleaved `UV`).
  - `crates/capstudio-render/src/hdr_pipeline.rs` (`<320 LOC`): `HdrRenderPipeline` extending `GpuBudgetPolicy` (`Rgba16Float` VRAM accounting) + CPU reference oracle for 1:1 preview=export pixel parity.
  - `apps/capstudio_app/lib/features/studio/pro_m7_inspector.dart` (`<150 LOC` delta): Add Color Space (`Rec.709` / `Rec.2100 PQ` / `HLG`), Tone Mapper (`AgX` / `ACES 2.0`), and Target Peak Nits selector.
- **Verification Criteria:**
  - `naga 31` validates all three new `.wgsl` shaders with zero errors in `cargo test -p capstudio-shaders`.
  - Numerical accuracy tests in `capstudio-render` assert PQ EOTF/OETF roundtrip `< 1e-4`, monotonic highlight roll-off for `AgX` and `ACES 2.0` from `0.0` to `100.0` linear, and exact `P010` bit-packing against the CPU reference oracle.

### M16.4 — 6-Platform 10-Bit HDR Hardware Encoding & `shiguredo_mp4` HDR Box Signaling
- **Goal:** Enable 10-bit `HEVC Main10` / `AV1 Main10` hardware export across all 6 platforms (adding Linux Vulkan Video `gpu-video` alongside VA-API) and write compliant ISO-BMFF HDR metadata boxes (`colr`/`nclx`, `mdcv`, `clli`).
- **Exact Targets & `<500 LOC` Breakdown:**
  - `crates/capstudio-container/src/hdr_boxes.rs` (`<280 LOC`): Pure-Rust serializers/validators for `colr` (`nclx` primaries `9`, transfer `16` PQ / `18` HLG, matrix `9` BT.2020nc), `mdcv` (SMPTE ST 2086 mastering display primaries & min/max luminance), and `clli` (MaxCLL / MaxFALL) integrated with `shiguredo_mp4`.
  - `crates/capstudio-container/src/hw_codec/linux_vulkan_video.rs` (`<340 LOC`): Feature-gated (`vulkan-video`) runtime probe and 10-bit `P010` encoder adapter targeting `gpu-video` (`MIT`) zero-copy `wgpu::Texture` surfaces, slotted cleanly ahead of VA-API when supported.
  - `crates/capstudio-container/src/hw_codec/hdr10_profiles.rs` (`<300 LOC`): 6-platform 10-bit capability descriptors (`VideoToolbox` 10-bit BiPlanar, `Media Foundation` `P010`, `AMediaCodec` `YUVP010`, Linux Vulkan/VA-API, `WebCodecs` `av01.0.08M.10`/`hev1.2.4.L120.B0` probe with automatic SDR AgX fallback) + Tier-2 `shiguredo_svt_av1` 10-bit software fallback.
  - `crates/capstudio-bridge/src/ffi_export_jobs.rs` (`<120 LOC` delta): Accept `HdrExportConfig` JSON (`transfer`, `max_cll`, `max_fall`, `bit_depth`) in export job creation.
  - `apps/capstudio_app/lib/features/exporter/export_studio_cards.dart` (`<140 LOC` delta): Add `10-bit HDR (PQ / HLG)` toggle, Mastering Luminance preset (`1000 nits` / `4000 nits`), and live hardware capability badge.
- **Verification Criteria:**
  - `cargo test -p capstudio-container` verifies binary layout of `colr`/`mdcv`/`clli` boxes against ITU-T H.273 / SMPTE ST 2086 byte vectors, router selection order (`VulkanVideo` -> `VaApi` -> `SvtAv1` 10-bit on Linux; SDR AgX fallback when WebCodecs 10-bit probe returns false), and zero `openh264/source` regression.

### M16.5 — Lossless OTIO `0.18` / FCPXML `1.11–1.13` Roundtrip Bridge & C2PA `2.5` Hard-Bound Provenance
- **Goal:** Eliminate pro NLE conform gaps (speed ramps, freeze frames, nested compounds, audio roles) and bring `capstudio-c2pa` to full C2PA `2.5` Conformance Trust List & `c2pa.actions.v2` compliance.
- **Exact Targets & `<500 LOC` Breakdown:**
  - `crates/capstudio-interchange/src/otio_effects.rs` (`<320 LOC`): Serialize/deserialize OTIO `0.18` `LinearTimeWarp.1`, `FreezeFrame.1`, nested `Stack.1` compound clips, and `Clip.2` `available_range`, emitting structured `ConformDiagnostic` warnings when a target format cannot represent an effect losslessly.
  - `crates/capstudio-interchange/src/fcpxml_conform.rs` (`<340 LOC`): Bidirectional FCPXML `1.11`–`1.13` `<timeMap>`, `<conform-rate>`, `<ref-clip>` compound resources, and audio `role` / `lane` preservation for DaVinci Resolve and Final Cut Pro.
  - `crates/capstudio-c2pa/src/actions_v2.rs` (`<300 LOC`): C2PA `2.5` `c2pa.actions.v2` ingredient graph (linking source clips, AI ASR/TTS/matting models, and `digitalSourceType`), plus `TrustListPolicy` verifier enforcing the post-`2025-12-31` C2PA Conformance Trust List (rejecting expired Interim Trust List test roots in production mode).
  - `crates/capstudio-c2pa/src/jumbf_embed.rs` (`<280 LOC`): Pure-Rust ISO-BMFF `uuid` (`c2pa` JUMBF box) writer/reader paired with `c2pa.hash.bmff.v3` exclusion hashing for exported MP4/fMP4 files.
  - `apps/capstudio_app/lib/features/exporter/export_studio_screen.dart` (`<150 LOC` delta): Add NLE Conform Report sheet (showing lossless vs. downgraded items on OTIO/FCPXML import/export) and C2PA `2.5` Content Credentials toggle + Trust Status badge.
- **Verification Criteria:**
  - Golden roundtrip tests in `capstudio-interchange` (`CapStudio -> OTIO 0.18 -> CapStudio` and `CapStudio -> FCPXML 1.11 -> CapStudio`) assert 0-frame drift across `23.976`, `29.97 DF`, `30`, and `60 fps` timelines with speed ramps and nested compounds.
  - `cargo test -p capstudio-c2pa` signs a synthetic MP4 with `c2pa.hash.bmff.v3` + `c2pa.actions.v2`, verifies integrity passes, flips 1 byte in `mdat`, and asserts tamper detection fails deterministically.

### M16.6 — Stateless MCP `2026-07-28` Multi-Tool Orchestrator (`tasks`) & Loro `1.0` Live CRDT Review
- **Goal:** Upgrade `capstudio-mcp` to the finalized stateless `2026-07-28` MCP spec with durable async `tasks` and transactional multi-tool editing, and expose Loro `1.0` live review branches, frame-accurate comments, and binary delta sync in `StudioManager`.
- **Exact Targets & `<500 LOC` Breakdown:**
  - `crates/capstudio-mcp/src/protocol_2026.rs` (`<340 LOC`): Implement stateless `server/discover` capability card, deterministic `tools/list` with `ttlMs` & `cacheScope`, `subscriptions/listen` change stream, and removal of legacy session-init assumptions while keeping `127.0.0.1` + constant-time bearer security.
  - `crates/capstudio-mcp/src/tasks_ext.rs` (`<320 LOC`): Implement `io.modelcontextprotocol/tasks` extension (`tasks/create`, `tasks/get`, `tasks/cancel`, progress polling) for long-running transcription, HDR export, and multi-tool RFC 6902 dry-run batch plans with atomic rollback.
  - `crates/capstudio-collab/src/review_branch.rs` (`<300 LOC`): Loro `1.0` review branch manager (`LoroDoc` frontier checkpoints, frame-accurate review comment threads with resolved/unresolved state, and compact binary delta import/export).
  - `crates/capstudio-bridge/src/ffi_pro_nle.rs` (`<150 LOC` delta): Export `capstudio_collab_export_delta_json`, `capstudio_collab_merge_delta_json`, and `capstudio_collab_review_comments_json`.
  - `apps/capstudio_app/lib/features/studio_manager/studio_manager_collab_views.dart` (`<220 LOC` delta): Add Live Review timeline comment rail, frontier snapshot diff switcher, and 1-click `.loro` delta share/merge controls.
- **Verification Criteria:**
  - `cargo test -p capstudio-mcp` verifies stateless `server/discover`, cacheable `tools/list` determinism, async `tasks/*` lifecycle (`pending -> running -> completed/cancelled`), and atomic rollback when step 2 of a 3-tool RFC 6902 batch fails validation.
  - `cargo test -p capstudio-collab` verifies concurrent two-peer Loro `1.0` timeline edits + frame comment mutations converge identically after binary delta exchange regardless of merge order.

---

## 4. Architecture & Governance Guardrails for Builders

- **Zero Hardcoded Paths:** All model caches, C2PA trust-store bundles, and `.loro` review snapshots must resolve via platform app-data resolvers (`capstudio-storage`), never literal OS paths.
- **Strict `<500 LOC` Ceiling:** Every new `.rs`, `.wgsl`, and `.dart` module above is scoped well below `500 LOC`; split further if tests or schemas grow.
- **License Gate:** Any new crate added to `Cargo.toml` during M16 implementation must pass `cargo deny check` against `deny.toml`, and every ONNX model weight must carry an explicit verified SPDX entry in `SpdxModelLicenseFirewall`.
