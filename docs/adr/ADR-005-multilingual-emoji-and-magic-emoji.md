# ADR-005: Multilingual Emoji Mapping, Downloadable Ultra-HD Emoji Packs & Magic-Emoji Director

- **Status:** Accepted
- **Date:** 2026-12-14
- **License:** `SPDX-License-Identifier: Apache-2.0`

## Context
CapStudio targets creators across all major languages (Hindi, Hinglish, English, Arabic, Spanish, Japanese, Korean, Chinese, French, German, Russian, and 100+ locales) on 6 platforms (Linux, Windows, macOS, Android, iOS, Web). In addition to standard Unicode emojis, CapStudio supports **creator-made downloadable Ultra-HD emoji packs** (including custom packs distributed via GitHub Releases and 1,000+ custom Ultra-HD artwork assets). Bundling gigabytes of Ultra-HD images inside the base installer is impractical, while hardcoding English-only keywords or relying solely on cloud LLMs breaks multilingual and offline editing.

## Decision
CapStudio implements a **Downloadable Emoji Pack System** paired with a **3-Tier Hybrid Multilingual Emoji & Magic-Emoji Pipeline** inside `crates/capstudio-text`, `crates/capstudio-packaging`, and `crates/capstudio-ai-offline`, with zero hardcoded OS paths and 100% offline graceful degradation.

### 1. Downloadable Ultra-HD Emoji Pack System
- **Distribution:** Packs are published as signed/hashed archives (e.g., GitHub Release assets or user-imported local `.capemoji` / `.zip` packs) and downloaded on demand into the OS-standard app data directory (`CAPSTUDIO_DATA_DIR/emoji-packs/<pack_id>/`).
- **Open Pack Manifest (`pack.json`):**
  - Metadata: `id`, `name`, `author`, `license`, `format` (`webp`, `png`, `svg`, `colrv1`), `max_resolution` (e.g. `1024x1024`, `2048x2048`), and `sha256` checksum.
  - Per-emoji entries: `shortcode` (e.g. `:fire_uhd:`), optional Unicode `codepoint` override, `file`, and multilingual `keywords` / `aliases` (supporting custom non-Unicode artwork as well as Unicode overrides).
- **Security & Storage Efficiency:**
  - Verified with SHA-256 + `typed-path` Zip-Slip rejection before extraction.
  - **Dual-Resolution Pipeline:** Lightweight mipmaps/thumbnails (`96px`/`128px`) are cached for instant 120fps picker and timeline preview (respecting the `50 MiB` Flutter `ImageCache` cap), while the GPU render graph (`capstudio-render`) composites the full Ultra-HD source asset during preview zoom and final export.

### 2. Three-Tier Multilingual Mapping & Magic-Emoji Pipeline
- **Tier 1 — Deterministic Offline Unicode CLDR + Pack Index (`< 1 ms`, 100+ languages):**
  - Combines official Unicode **CLDR** (`annotations` + `annotationsDerived`, Unicode-3.0, Zero-GPL) with installed pack `pack.json` keywords and Latinized/transliterated aliases (Hinglish, Arabizi, Romaji) in a compact SQLite FTS5 index.
- **Tier 2 — Local Semantic AI Fallback (Offline ONNX / Local Ollama, `~10–30 ms`):**
  - Triggered when Tier 1 keyword lookup has low confidence (idioms, sarcasm, Hinglish slang, or emotional tone). Runs quantized local ONNX multilingual embeddings (`multilingual-e5-small` or `paraphrase-multilingual-MiniLM-L12-v2`, Apache-2.0/MIT) against precomputed vectors for both Unicode emojis and installed Ultra-HD pack entries.
- **Tier 3 — Optional Cloud LLM Magic-Emoji Director (OpenRouter `:free` / BYOK):**
  - Opt-in pacing-aware emoji placement synced to word-level timestamps across both standard Unicode and installed Ultra-HD packs, automatically falling back to Tier 2 → Tier 1 if offline or rate-limited.

### 3. Cross-Platform Rendering Parity
- Standard vector emojis render identically across all 6 platforms via `fontique` + `parley` + COLR v1 / Noto Color Emoji (`OFL-1.1`), while installed Ultra-HD raster/vector packs render directly as premultiplied RGBA/WGSL texture layers in `capstudio-render`.

## Consequences
- Base CapStudio installer stays lightweight while unlocking thousands of creator-made Ultra-HD emojis on demand from GitHub Releases or local files.
- Works 100% offline in 100+ languages with zero hardcoded paths and zero silent telemetry.
