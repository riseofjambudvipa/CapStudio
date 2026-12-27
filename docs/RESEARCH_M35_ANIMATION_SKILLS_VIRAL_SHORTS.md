<!-- SPDX-License-Identifier: Apache-2.0 -->

# Milestone 35 Research Blueprint — Viral 3D/Gameplay Short-Form Blueprints, Structured Animation Skills & Word-Sync Voice-Warp Engine

**Date:** 2026-12-27  
**Status:** Active Engineering Blueprint (M35.1–M35.3 in immediate parallel build; M35.4–M35.5 scheduled)  
**Compliance:** 100% Clean-Room Apache-2.0 / Zero-GPL (`deny.toml` verified)

---

## 1. Source Research Synthesis

### 1.1 Kreelux `$0` Viral 3D Roblox Shorts + DeepSeek Pipeline
- **Primary Source:** `https://kreelux.com/resources/roblox-shorts-deepseek-free` (Dec 23, 2026; companion walkthrough `https://www.youtube.com/watch?v=7p-f58Voe04`; sibling workflow `https://kreelux.com/resources/roblox-story-shorts-claude-blender`).
- **Core Architecture:** Not a split-screen gameplay commentary template—it is a **$0 3D animated short-form story pipeline** where an LLM (`DeepSeek V4.1 Flash Free` via OpenCode) drives 3D scene assembly via official **Blender MCP**, paired with local **Kokoro** TTS, Roblox Starter Rigs, and CC-BY Sketchfab assets.
- **Quantitative Viral Production Specs:**
  - **Duration & Pacing:** `20s` vertical Shorts (`02-idea-and-script.txt` using the 1-sentence hook `"My [person] can [impossible thing]"`) or `~44s` (`217` words ≈ `296 WPM`, or `~180` words sped `1.5×` with `+45%` pitch ≈ `48s` / `225 WPM`).
  - **Beat Cadence:** `< 2s` opening hook stating the impossible premise; `6–7` relatable characters × `4` beats (*Setup → Power → Payoff → Reaction*); new camera shot every `~1.2s`; `1080×1920` or `1440×2560` (`9:16`), `24 fps`; single-material integer `face` custom property for deterministic facial-expression swaps.
  - **Word-Level Action Sync (`03-voice-and-timings.txt`):** Bind SFX, flash frames, freeze frames, camera punch-ins, and face swaps to exact word timestamps (e.g., `"clap"` at `5.92s`).
  - **Prototype-First QA Gate:** Render and inspect the **first 5 seconds** (DeepSeek) or **first 10 seconds** (Claude) before full render; enforce 3 hard checks: active speaker on screen, every face unobstructed, zero mesh clipping.
- **2025–2026 Policy, IP & Practitioner Traps:**
  - **YouTube:** Repetitious/inauthentic content policy (Jul 2025) penalizes templated mass-produced shorts; Mar 2026 Shocking Content policy demonetizes young-appearing characters (including non-human rigs) in distress/gore; Nov 2026 gaming ad-suitability rule restricts graphic gameplay in the **first 7 seconds**.
  - **TikTok Creator Rewards (2026):** Requires **`>= 60s`** duration (`20s`/`44s` Shorts ineligible), penalizes unoriginal AIGC/split-screen/slide templates, and excludes non-eligible regions.
  - **IP / Attribution:** Roblox Terms of Use grant no commercial ownership of catalog items; Sketchfab CC-BY assets require an explicit attribution manifest.

### 1.2 `artemnovitckii/claude-animation-skills` (MIT)
- **Primary Source:** `https://github.com/artemnovitckii/claude-animation-skills` (`4.1k` stars, `611` forks, MIT license; SIL OFL-1.1 fonts; Natural Earth + NOAA ETOPO1 public-domain map data).
- **Scope:** 16 Claude Code animation skills (15 styles + 1 alias) producing `1080×1920` (`9:16`), `30 fps` code-rendered MP4 reels across 2D, 3D, retro-HUD, exploded hardware breakdown, self-drawing data graphs, binary decision trees, and stick-figure explainers (`libx264 -crf 17`, `loudnorm=I=-14:TP=-1.5`).
- **5 High-Leverage Clean-Room Engineering Patterns:**
  1. **Stateless Pure-Time Contract `render_at(t)`:** Every frame is a pure function of timestamp `t` (no mutable frame-to-frame state), enabling deterministic parallel rendering and random seeking.
  2. **Stills-First + Safe-Zone Contact Sheet QA (`--snap`):** Sample key timestamps onto a contact sheet overlaid with `9:16` UI safe-zone bounds (`x: 0.111..0.722`, `y: 0.150..0.650`) before full video encoding.
  3. **Typed Spec-Driven Templating:** Separate structured motion/scene specs from rendering code (`spec.json` / typed `Motion.md` directives).
  4. **Voice-Warp Retiming (`words_ref` → `words_new`):** Piecewise-linear monotonic warping of shot/action keyframes whenever a TTS voice take is replaced or sped up.
  5. **Anti-Slop Taste Guardrails:** Never fabricate chart numbers or unrequested growth chips; ban stray em dashes on-screen; enforce clean 6-beat explainer arcs and narrow vertical camera FOV (~`19°` horizontal on `9:16`).

---

## 2. Clean-Room CapStudio M35 Architecture (Apache-2.0 / Zero-GPL)

| Task | Target Crate(s) | New / Updated Modules (`< 450 LOC`) | Key Capabilities |
| :--- | :--- | :--- | :--- |
| **M35.1** | `capstudio-skills` | `src/motion_spec.rs`, `src/gameplay_story.rs`, `tests/m35_skills_e2e.rs` | Typed `Motion.md` parser/validator (`<= 64` directives); Viral Short Blueprint Engine (`20s`/`44s`/`62s` presets, `<2s` hook, 4-beat arc, `face_expression_id`, CC-BY manifest, YouTube/TikTok policy + anti-slop linter). |
| **M35.2** | `capstudio-code2video` | `src/easing.rs`, `src/choreography.rs`, `src/archetypes.rs`, `src/compiler.rs`, `tests/m35_choreography_e2e.rs` | `CubicBezier` + `EaseOutBack` + 3-regime `AnalyticalSpring`; stateless `render_at(t)` choreography (`sequence`/`stagger`/`parallel` + 9:16 safe-zone clamp + `--snap` contact sheet); 5 parametric 9:16 archetypes; payload-sensitive FNV-1a fingerprint. |
| **M35.3** | `capstudio-autopilot` | `src/word_sync_warp.rs`, `src/short_blueprint_bridge.rs`, `tests/m35_word_sync_bridge_e2e.rs` | Word-level action/FX cue binder (`clap`, flash, freeze, camera, face-swap) + piecewise-linear `words_ref -> words_new` voice-warp retimer; Short-Blueprint-to-`MultiRollDirectorPlan` lowering + `5s`/`10s` prototype window slicer. |
| **M35.4** | `capstudio-bridge`, `capstudio-cli`, `capstudio-qa` | `ffi_m35_skills_motion.rs` (`#137–#139`), `m35_cmd.rs`, `dhat_m35_heap_zero_leak.rs` | Panic-safe C-ABI FFI expansion (after M34 `#133–#136`), headless CLI probes (`motion-spec-probe`, `viral-short-lint`, `voice-warp-probe`, `contact-sheet-snap`), and zero-leak `dhat-heap` gate. |
| **M35.5** | `apps/capstudio_app` | Dart FFI M35 bindings, 4 Liquid Glass M35 creator tools, 12-locale + `ar` RTL L10n | Interactive Viral Short Blueprint Studio, Voice-Warp Cue Editor, Contact-Sheet Safe-Zone Previewer, and Code2Video Archetype Gallery (`4-viewport` + RTL verified). |
