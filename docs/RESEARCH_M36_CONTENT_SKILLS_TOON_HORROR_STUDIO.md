<!-- SPDX-License-Identifier: Apache-2.0 -->

# Milestone 36 Research Blueprint — Content-Skills Writing Intelligence Suite, ToonShorts Determinism, Folk-Art 2.5D & Series Horror Multi-Shot Studio

**Date:** 2026-12-27  
**Status:** Active Engineering Blueprint (M36.1–M36.3 in immediate parallel build; M36.4–M36.5 scheduled)  
**Compliance:** 100% Clean-Room Apache-2.0 / Zero-GPL (`deny.toml` verified)

---

## 1. Source Research Synthesis

### 1.1 `artemnovitckii/content-skills` (MIT)
- **Primary Source:** `https://github.com/artemnovitckii/content-skills` (`282` stars, `53` forks, MIT License, 5 Markdown skills, zero bundled scripts).
- **Recommended Pipeline Order:** `storytelling` + `viral-hooks` (structure + opener) → `dumbify` (cognitive load) → `anti-ai-writing` (final filter), all grounded in `voice-dna`.
- **Distilled Clean-Room Rules:**
  - **`dumbify`:** Target `~8th-grade` body readability, `~6th-grade` hooks; flag `> 3`-syllable words with plain swaps, sentences `> 25` words, nested clauses, passive voice, and filler (`basically`, `in order to`, `the fact that`) while preserving rhythm variety.
  - **`storytelling`:** Spoken runtime `~2.0–2.6 wps` (`30s ≈ 60–75w`, `45s ≈ 110–130w`, `60s ≈ 150–170w`); causal/contrastive `BUT`/`THEREFORE` beats (never `"and then"`); jagged-edge sentence-length rhythm; "last dab" replay-loop ending (ban `"Follow for more"`).
  - **`viral-hooks`:** 4 Hook Killers (`Delay`, `Confusion`, `Irrelevance`, `Disinterest`) across 6 platform deadlines (`Reel/TikTok <= 2s`, `YouTube title+30s`, `LinkedIn <= 2 lines`, `X line 1`, `Newsletter subject+line 1`, `Carousel slide 1 <= 9 words`); `you`-pivot within `2–3` lines for I-framed confessions.
  - **`anti-ai-writing`:** Strict **Written vs. Spoken** modality split; Specificity Ladder (`Level 1–4`, minimum `Level 3` concrete); Negative Parallelism (`"not X, it's Y"`) hollow-vs-earned 2-part test; em-dash (`—`), cliché/hedging/metaphor-verb/dead-transition bans; burstiness variance check.
  - **`voice-dna`:** Extract stylometric profile from `10–20` real creator samples (sentence-length distribution, punctuation habits, pronoun ratios, lexical diversity, signature/forbidden tokens) to govern all downstream linters.

### 1.2 IconikAI ToonShorts (`sannatkrdev-art/toonshorts-skill`, MIT)
- **Primary Sources:** `https://www.iconikai.com/skills/toonshorts`, `https://github.com/sannatkrdev-art/toonshorts-skill` (MIT, 17 code-only animation styles).
- **Transferable Clean-Room Patterns:**
  - **9-Stage Approval-Gated Workflow:** `Init → ResearchVerified → ScriptApproved → StyleSelected → StoryboardApproved → Built → ReviewPassed → MixedAndRendered → Delivered`.
  - **Strict Frame Purity & Triple-Order Determinism Gate:** `render_at(t)` clamped to `[0, DUR - 1e-4]`; per-entity/per-frame seeded PRNG (`hash64`); automated verification that sequential, jumped, and fresh evaluations yield bit-identical outputs.
  - **"On-2s / On-3s" Stepped Motion Quantization:** Character hold rate (`12 fps`) quantized independently of smooth `30 fps` camera/lighting/grain.
  - **Content-Addressed Restart-Safe Frame Cache:** Digest stamp over spec + style + duration + fps + resolution; auto-invalidates on spec drift.
  - **Automated Media QA Gate:** `1080×1920`, `H.264 yuv420p`, frame-count tolerance `<= 1`, `-14 LUFS`, true peak `<= -1.5 dBTP`, dark-frame scan (`mean_luma < 25.0`), and single-frame brightness spike scan (`delta > 28.0` with explicit allow-flash list), plus `-10 dB` audio ducking (`0.15s` pre-roll, `0.35s` release).

### 1.3 Kyu Gatha (`kyugatha-github-io.kyugatha.workers.dev`, Proprietary) & Sachin Tech Horror Reels (`v1.0.1` Local Reference)
- **Kyu Gatha Patterns (Clean-Room Conceptual Only — Zero Proprietary Assets Copied):**
  - Strict separation of **TTS emotion-tagged script** (`[whispers]`, `[slowly]`, `[short pause]`) from **burned-in display captions** so bracketed tags never leak on-screen.
  - 12 Indian folk-art 2.5D parallax aesthetic profiles (e.g., shadow-puppet / flat-scroll / warm-palace lighting) and turnaround character consistency sheets.
- **Sachin Tech Horror Reels (`v1.0.1`) Patterns (Clean-Room Conceptual Only):**
  - Dual-script Devanagari + Roman Hinglish caption DSL (`|` next caption, `/` line break, `*word` highlight, `<= 5` words/line, `<= 2` lines, per-speaker soft colors).
  - 6-Beat Series Horror Structure (`80–90s`, `~1.45 wps`, `2–7` word sentences max `10`, `>= 4` `...` pauses, `0–4s` impossible-fact `< 8`-word hook, world rule + countable visual clue planted before midpoint, `12–33` cuts, cliffhanger `PART 2` / `*SAMAAPT` card).
  - Piecewise `tension` curve (`0.0..=1.0`), `ghostvoice` (`whisper`/`echo`/`low`) DSP cues, and seed-locked cast consistency across parts.

---

## 2. Clean-Room CapStudio M36 Architecture (Apache-2.0 / Zero-GPL)

| Task | Target Crate(s) | New / Updated Modules (`< 445 LOC`) | Key Capabilities |
| :--- | :--- | :--- | :--- |
| **M36.1** | `capstudio-skills` | `src/writing_intelligence.rs`, `src/toon_horror_studio.rs`, `tests/m36_content_toon_e2e.rs` | 5-skill Writing Intelligence Suite (`dumbify`, `anti-ai-writing`, `viral-hooks`, `voice-dna`) + Character-Consistent ToonShorts & Series Horror Multi-Shot Studio with TTS-tag sanitizer and dual-script caption DSL validator. |
| **M36.2** | `capstudio-code2video` | `src/toon_horror_archetypes.rs`, `tests/m36_toon_horror_e2e.rs` | Stepped "on-2s" character quantization, per-entity deterministic seed hash, triple-order determinism gate, and 4 clean-room 9:16 archetypes (`ToonDialogueTwoShot`, `ClueDetailInsert`, `TechHorrorShadowReveal`, `FolkArtParallaxScroll`). |
| **M36.3** | `capstudio-autopilot` | `src/studio_shot_bridge.rs`, `tests/m36_studio_bridge_e2e.rs` | Multi-speaker `MultiRollDirectorPlan` lowering (`-10 dB` ducking envelope), 9-stage approval-gated state machine, content-addressed restart-safe frame cache stamp, and pre-delivery Media QA gate (`-14 LUFS`, `<= -1.5 dBTP`, dark/spike frame scans). |
| **M36.4** | `capstudio-bridge`, `capstudio-cli`, `capstudio-qa` | `ffi_m36_writing_studio.rs`, `m36_cmd.rs`, `dhat_m36_heap_zero_leak.rs` | Panic-safe C-ABI FFI expansion (after M34/M35), headless CLI probes (`writing-audit`, `hook-score`, `voice-dna`, `media-qa-gate`), and zero-leak `dhat-heap` gate. |
| **M36.5** | `apps/capstudio_app` | Dart FFI M36 bindings, Script Intelligence & Character Bible Studio UI cards, 12-locale + `ar` RTL L10n | Interactive Script Intelligence Linter, Character Bible Consistency Inspector, and Media QA Gate Dashboard (`4-viewport` + RTL verified). |
