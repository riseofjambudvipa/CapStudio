# CapStudio — Milestone 20 Blueprint: Next-Gen Pro Studio Engines, `71/71` C-ABI FFI, Modular UI & Security Hardening

- **Date:** `2026-12-22`
- **Status:** Complete (`M20.1`–`M20.9` Complete; see `docs/RESEARCH_M21_BROADCAST_PRO_STUDIO.md` for M21)
- **Compliance Policy:** Strictly **Zero-GPL** (`Apache-2.0` / `MIT` / `BSD-2-Clause` / `BSD-3-Clause`), zero new workspace crates (`34/34`), zero new external dependencies, `< 500 LOC`/file modular ceiling, version locked at `0.1.0` (`0.1.0+1`), zero hardcoded OS paths, 6-platform parity (`Linux`, `Windows`, `macOS`, `Android`, `iOS`, `Web/WASM`).

---

## 1. Zero-GPL Engine Architecture (5 New Modules, 0 New Crates, 0 New Deps)

All five Milestone 20 core engines land inside existing Layer 2 / Layer 3 crates with pure-Rust deterministic CPU oracles, fail-closed validation, and `naga`-validated WGSL compute shaders where GPU acceleration applies.

| Task | Crate / Module | Key Contracts & Algorithms | LOC |
|---|---|---|---|
| **M20.1** | `crates/capstudio-shaders/src/camera_idt_lut.rs` + `src/wgsl/camera_idt_tetrahedral_lut.wgsl` | `CameraLogProfile` (`Linear`, `Sony S-Log3`, `ARRI LogC4`, `Panasonic V-Log`), `CameraIdtLutConfig` (`MIN_IDT_EXPOSURE_EV = -12.0`, `MAX_IDT_EXPOSURE_EV = 12.0`), `CubeLut1D` shaper (`2..=4096`, `parse_cube_str`), `decode_camera_log_to_linear`, `sample_tetrahedral_3d` (6-simplex tetrahedral 3D `.cube` interpolation), `validate_camera_idt_lut_wgsl`, `apply_camera_idt_lut_rgba8`. | `435` |
| **M20.2** | `crates/capstudio-timeline/src/compound_clips.rs` | Nested / compound timeline clips with `CompoundRegistry`, 3-color DFS cycle detection (`validate_acyclic`), `MAX_NEST_DEPTH = 8`, exact `RationalTime` duration & flattening (`ChildCompoundRef`, `CompoundClipDef`, `FlattenedClipInstance`, `compute_compound_duration`, `flatten_compound_instance`, `CompoundClipError`). | `419` |
| **M20.3** | `crates/capstudio-audio/src/spatial_binaural.rs` | Spatial / binaural mono-to-stereo panning (`BinauralPanConfig`, Woodworth spherical-head ITD/ILD, `MAX_SAMPLE_RATE_HZ = 384_000`, `MAX_HIGH_SHELF_DB = 6.0`, `apply_binaural_pan_mono_to_stereo`) + Mid/Side stereo field phase correlation analyzer (`StereoFieldReport`, `analyze_stereo_field`). | `367` |
| **M20.4** | `crates/capstudio-vfx/src/scene_cut_detector.rs` | Smart scene-cut / shot-boundary detector (`SceneCutConfig`, `SceneCutKind`, `SceneCutEvent`, `detect_scene_cuts_luma_rgba8`) combining 64-bin luma χ² histogram divergence, 3×3 Sobel edge-change ratio (ECR), and camera-flash suppression. | `391` |
| **M20.5** | `crates/capstudio-render/src/parallax_25d.rs` + `src/wgsl/parallax_25d_camera.wgsl` | 2.5D parallax camera & multi-plane Circle-of-Confusion (CoC) layer projection (`ParallaxCamera25D`, `ParallaxLayerSpec`, `ParallaxCompositeReport`, `MAX_PARALLAX_DIM = 4_096`, `NEAR_PLANE_CULL_EPS = 0.05`, `MAX_COC_BLUR_RADIUS_PX = 12.0`, `validate_parallax_25d_wgsl`, `composite_parallax_25d_rgba8`). | `365` |

---

## 2. `M20.6` — `71/71` C-ABI FFI Surface, Lifecycle Guards, `deny.toml` Zero-GPL Sync & Production Key Enforcement

- **`71/71` C-ABI FFI Target (`crates/capstudio-bridge/src/ffi_m20_pro.rs`):** Expands the panic-safe `extern "C" fn capstudio_*` C-ABI router from `66` to `71` symbols (`#67–#71`), covering Camera IDT/Tetrahedral LUT (`M20.1`), Compound Clips (`M20.2`), Spatial Binaural Audio (`M20.3`), Scene-Cut Detection (`M20.4`), and 2.5D Parallax Camera (`M20.5`).
- **`surface_lifecycle.rs` Slice Bounds Guard:** Hardens slice length and pointer-bounds checks before reading RGBA buffers across zero-copy surface presentation calls.
- **Full 71-Symbol Boundary Audit Matrix:** Extends fail-closed FFI verification to all 71 symbols, including `> 4 MiB` JSON DoS payloads, null/invalid UTF-8 inputs, and extreme float (`NaN`/`±Inf`/out-of-range) boundary cases.
- **`deny.toml` Zero-GPL & Advisory Sync (verified in repo):** Enables `yanked = "deny"` under `[advisories]` and adds **8** banned media/TTS crates to `[bans]`: `ffmpeg-next`, `ffmpeg-sys`, `ffmpeg-sys-next`, `x264`, `x265`, `espeak-ng`, `piper-tts`, and `loqui`.
- **CLI Production Key Gate (`crates/capstudio-cli/src/main.rs`, verified in repo):** Adds `capstudio-cli c2pa-sign --require-prod-key <in.mp4> <out.mp4>` (plus `C2PA_REQUIRE_PROD_KEY_ENV_VAR=1` env gate) to fail closed when `CAPSTUDIO_C2PA_SEED_HEX` is unset instead of falling back to the ephemeral dev seed.

---

## 3. `M20.7` — Flutter `ProM7Inspector` Modularization & Live-FFI M19 Pro UI Cards

- **`ProM7Inspector` Modular Split (`485 -> 207 LOC`):** Decomposed the monolithic inspector into 5 cohesive `< 210 LOC` modules preserving public contracts:
  - `apps/capstudio_app/lib/features/studio/pro_m7_inspector.dart` (`207 LOC`)
  - `apps/capstudio_app/lib/features/studio/pro_m7_inspector_audio_tab.dart` (`120 LOC`)
  - `apps/capstudio_app/lib/features/studio/pro_m7_inspector_curves_reframe_tabs.dart` (`168 LOC`)
  - `apps/capstudio_app/lib/features/studio/pro_m7_inspector_helpers.dart` (`151 LOC`)
  - `apps/capstudio_app/lib/features/studio/pro_m7_inspector_lutfx_tab.dart` (`195 LOC`)
- **4 Live-FFI M19 Pro UI Cards (with `Semantics` & 4-viewport tests in `test/m20_m19_cards_live_ffi_4vp_test.dart`):**
  - `apps/capstudio_app/lib/features/studio/film_emulation_card.dart` (`290 LOC`)
  - `apps/capstudio_app/lib/features/studio/assist_overlay_card.dart` (`269 LOC`)
  - `apps/capstudio_app/lib/features/studio/multiband_dynamics_card.dart` (`270 LOC`)
  - `apps/capstudio_app/lib/features/timeline/smart_cache_plan_card.dart` (`269 LOC`)

---

## 4. Follow-Up Roadmap (`M20.8`–`M20.9`)

- **`M20.8` — Flutter `71/71` Dart FFI Bindings, M20 Pro UI Panels & Timeline Zoom/Snap/A11y/L10n Modularization:**
  - Bind all 5 new M20 C-ABI symbols (`#67–#71`) in `apps/capstudio_app/lib/core/ffi/` for `71/71` Dart↔Rust parity.
  - Build live-FFI Liquid Glass UI cards for Camera IDT/Tetrahedral LUT, Compound Clip Nesting, Spatial Binaural Pan + Phase Correlation, Scene-Cut Detector, and 2.5D Parallax Camera.
  - Add timeline zoom/snap ergonomics, expand `Semantics` accessibility annotations, localize new strings in `CapStudioL10n`, and modularize oversized timeline/editor widgets below `450 LOC`.
- **`M20.9` — CLI M19/M20 Parity, Visual/Audio Golden + `dhat` Leak Gate Expansion & Rust `470–492 LOC` Hotspot Modularization:**
  - Add headless `capstudio-cli` subcommands covering M19/M20 engine checks (JSON output, fail-closed path/param guards, E2E smoke tests).
  - Expand `capstudio-qa` perceptual visual goldens (Camera IDT/LUT, 2.5D Parallax, Film Emulation), audio DSP goldens (Binaural ITD/ILD, LR4 Multiband), and `dhat` zero-leak heap gate coverage.
  - Split remaining `470–492 LOC` Rust hotspot files into cohesive `< 450 LOC` modules with preserved public re-exports.

---

## 5. Non-Overlapping Recurring Schedule Fleet Plan

To keep parallel automated maintenance collision-free across the monorepo:
- **Lane A — Core Engine & WGSL / Shader Parity:** Exclusively owns `crates/capstudio-{shaders,timeline,audio,vfx,render}/` and their `*_e2e.rs` tests.
- **Lane B — C-ABI FFI, Security & CLI Gates:** Exclusively owns `crates/capstudio-bridge/`, `crates/capstudio-cli/`, `crates/capstudio-qa/`, `deny.toml`, and `tools/`.
- **Lane C — Flutter UI, Dart FFI & Viewport/A11y QA:** Exclusively owns `apps/capstudio_app/` (`lib/core/ffi/`, `lib/features/`, `test/`).
- **Lane D — Living Docs & Governance Sync:** Exclusively owns `docs/`, `ARCHITECTURE.md`, `CHANGELOG.md`, and `docs/api/README.md` (serialized after Lanes A–C land).
- **Shared Guardrails:** Zero overlapping file ownership per cycle; run `python3 -B tools/capstudio-arch-guard.py` before handoff; never bump `0.1.0` (`0.1.0+1`); never touch `/home/spark/CapStudio-retired`.
