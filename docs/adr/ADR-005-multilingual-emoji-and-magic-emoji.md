# ADR-005: Multilingual Emoji Mapping & Magic-Emoji Director (CLDR + Local AI Hybrid)

- **Status:** Accepted
- **Date:** 2026-12-14
- **License:** `SPDX-License-Identifier: Apache-2.0`

## Context
CapStudio targets creators across all major languages (Hindi, Hinglish, English, Arabic, Spanish, Japanese, Korean, Chinese, French, German, Russian, and 100+ locales) on 6 platforms (Linux, Windows, macOS, Android, iOS, Web). Hardcoding English-only keyword tables fails on non-English scripts, Hinglish slang, and nuanced idioms, while relying solely on cloud LLMs breaks offline editing and adds latency.

## Decision
CapStudio implements a **3-Tier Hybrid Emoji & Magic-Emoji Pipeline** inside `crates/capstudio-text` and `crates/capstudio-ai-offline` with zero hardcoded paths and 100% offline graceful degradation:

### Tier 1 — Deterministic Offline Unicode CLDR Index (Default Fast Path, `< 1 ms`)
- **Data Source:** Official Unicode **CLDR** (`annotations` + `annotationsDerived`, Unicode-3.0 license, Zero-GPL compliant) covering 100+ languages plus curated Latinized/transliterated packs (e.g., Hinglish, Arabizi, Romaji).
- **Storage:** Compact, platform-agnostic SQLite FTS5 / binary trie asset resolved dynamically via `CAPSTUDIO_DATA_DIR` / standard OS app-data directories (`directories` crate).
- **Use Cases:** Instant emoji picker search, live caption keyword tagging, and guaranteed fallback on budget devices.

### Tier 2 — Local Semantic AI Fallback (Offline ONNX / Local Ollama, `~10–30 ms`)
- **Trigger:** Invoked when Tier 1 CLDR keyword lookup has low confidence (e.g., idioms, sarcasm, Hinglish phrases like *"paisa vasool"* or *"bawaal macha diya"*, or multi-word emotional context).
- **Engine:** Quantized local ONNX multilingual sentence embeddings (`multilingual-e5-small` or `paraphrase-multilingual-MiniLM-L12-v2`, Apache-2.0/MIT) performing cosine similarity against precomputed emoji concept vectors, or optional local Ollama model.
- **Privacy:** 100% on-device; zero network calls.

### Tier 3 — Optional Cloud LLM "Magic-Emoji Director" (OpenRouter `:free` / BYOK)
- **Trigger:** Opt-in when the user runs AI Magic Captions or Autopilot Storyboard styling with an active cloud provider.
- **Behavior:** Contextually selects pacing-aware emoji accents aligned to word-level timestamps and brand tone, with automatic fallback to **Tier 2 (Local ONNX)** and then **Tier 1 (Unicode CLDR)** if offline or rate-limited.

## Cross-Platform Rendering Parity
- All emojis render identically across Linux, Windows, macOS, Android, iOS, and Web via `capstudio-text` (`fontique` + `parley` + COLR v1 vector color glyphs using Noto Color Emoji `OFL-1.1` or Twemoji assets) rather than relying on inconsistent OS-native bitmap fonts.

## Consequences
- Works 100% offline in 100+ languages out of the box via Unicode CLDR.
- Understands slang, emotion, and mixed-language (Hinglish) scripts via Local ONNX without requiring paid cloud APIs.
- Zero hardcoded OS paths; all asset and model directories are configurable via environment variables and standard OS user-data paths.
