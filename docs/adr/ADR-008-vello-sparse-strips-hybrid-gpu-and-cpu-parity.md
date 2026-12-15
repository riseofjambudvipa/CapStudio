# ADR-008: Vello Sparse Strips (`vello_cpu` + `vello_gpu` + `glifo`) for Compute-Free 6-Platform Vector Parity

- **Status:** Proposed
- **Date:** 2026-12-15
- **License:** `SPDX-License-Identifier: Apache-2.0`

## Context
CapStudio's Layer 3 renderer (`crates/capstudio-render`, `crates/capstudio-text`) requires deterministic **1:1 Preview = Export** parity across all 6 target platforms (Windows, macOS, Linux, Android, iOS, Web) plus headless CPU-only CI environments. The original compute-centric `vello` crate requires GPU compute shaders, which limits fallback coverage on WebGL2-only browsers, entry-level Android GPUs, and headless software rendering paths.

In October–December 2026 (including the December 6, 2026 release with `glifo v0.6.0`, `PreparedFilter::chain`, and `AtlasPacking`, `MSRV 1.89`), Linebender stabilized the **Sparse Strips** renderer family (`vello_cpu`, `vello_gpu`—renamed from `vello_hybrid`—and `vello_common`) under dual **`Apache-2.0 OR MIT`** licensing:
- `vello_gpu` performs CPU-side path preprocessing and GPU rasterization/compositing over both `wgpu` and native **WebGL2** without requiring GPU compute shaders.
- `vello_cpu` provides a SIMD- and multithreading-optimized CPU renderer sharing the same Sparse Strips imaging model (`vello_common`) and glyph pipeline (`glifo`).

## Decision
Adopt the **Vello Sparse Strips** architecture (`vello_cpu`, `vello_gpu`, `glifo`, `Apache-2.0 OR MIT`) as the proposed 2D vector, caption, SVG stroke-draw, and UI-overlay rendering backend for `crates/capstudio-render` and `crates/capstudio-text`:

1. **Broad 6-Platform GPU Path (`vello_gpu`):** Use `vello_gpu` over `wgpu` on native desktop/mobile and native WebGL2 on browsers lacking full WebGPU compute shaders, eliminating compute-shader hardware exclusions on budget Android and older browsers.
2. **Deterministic CPU Reference & Headless Fallback (`vello_cpu`):** Use `vello_cpu` as the deterministic CPU reference oracle for automated pixel-diff golden tests and headless server/CI renders, sharing the exact same `vello_common` imaging model and `glifo` glyph-run path.
3. **Composable Filters & Atlas Efficiency:** Leverage `PreparedFilter::chain` for kinetic caption glow/blur pipelines and `AtlasPacking` (guillotine/shelf packing) to stay strictly inside CapStudio's budget VRAM and `50 MiB` UI cache envelopes.

## Consequences
- Eliminates GPU compute-shader lock-in for 2D motion graphics, SVG overlays, and animated captions across WebGL2 and entry-level mobile GPUs.
- Unifies CPU golden-test parity and GPU production rendering under a single `Apache-2.0 OR MIT` codebase (`MSRV 1.89`), preserving CapStudio's Zero-GPL firewall (`ADR-001`).
- `vello_gpu` APIs remain pre-1.0 and will be isolated behind CapStudio's internal Layer 3 render traits so upstream minor releases cannot leak into Layer 1 (`capstudio-api`) or Layer 5 (`apps/capstudio_app`).
