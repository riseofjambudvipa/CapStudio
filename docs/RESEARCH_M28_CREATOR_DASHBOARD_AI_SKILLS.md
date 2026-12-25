# Milestone 28 Research & Architecture Blueprint — Creator Dashboard 2.0, Faceless Story & Horror AI Skill Studio + ZapCap/Submagic Parity

**Date:** 2026-12-25  
**Scope:** Clean-Room Apache-2.0 (`0` new external crates, `34/34` workspace crates, `106/106 -> 111/111` C-ABI FFI, `16 -> 24` categorized Creator Tools, `565/565` Flutter tests, `dhat-heap` zero-leak gate).

## 1. Evaluation of "Horror Story Studio" & "AI Horror Video with Antigravity" AI Skill Workflows

### Public Architecture Findings
- **Horror Story Studio (81 Rooms + Puppets) AI Skill** (`https://www.youtube.com/watch?v=OTfSwwLJauU`, `https://www.youtube.com/shorts/RrUTuzPUXXU`, `https://www.youtube.com/watch?v=rTIoovPwMZw`): Packages an entire faceless horror production pipeline into a single portable AI Skill (`SKILL.md` / ZIP) — story ideation, beat-by-beat script, Hindi/multilingual narration, procedural **"81 Rooms + Puppets"** 2D/3D room/set + puppet rig sequencing, tension-paced ambience/SFX cues, and auto-captions without paid cloud credits.
- **AI Horror Video with Antigravity** (`https://www.youtube.com/watch?v=Vqi303gRD1Q`, `https://www.youtube.com/shorts/xbNy175YjtY`, `https://www.youtube.com/watch?v=NFGxdgvT-cg`): Uses a single Skill ZIP upload to run Script Generation -> Voice-to-Video -> Automated Scene Assembly. Cloud-hosted workflows frequently hit remote upload/codec restrictions (e.g., `"Mp3 not supported because Remote is on"`), whereas CapStudio compiles and executes `.vskill` / `SKILL.md` blueprints **100% locally and offline** with Ed25519 manifest verification and fail-closed sandboxing.

### Fit for CapStudio
- **High-leverage fit:** CapStudio already had `capstudio-skills` (`SKILL.md` / `Motion.md` / `.vskill`), `capstudio-autopilot`, `capstudio-captions`, and `ContentToolsCatalog` (16 tools). Extending `capstudio-skills` into a multi-genre **Faceless Story & Genre AI Skill Studio** (`Horror`, `Documentary`, `Explainer`, `Motivation`, `KidsStory`) directly turns that viral creator workflow into a deterministic, zero-credit, offline-first CapStudio superpower.

## 2. Competitor Creator Dashboard Benchmark (2025–2026)

| Platform | Standout Creator Dashboard Tools | CapStudio M28 Parity & Advantage |
| :--- | :--- | :--- |
| **ZapCap** (`https://zapcap.ai/`) | 50+ caption styles, Auto B-Roll, SFX/Music, Auto Tags & Description, Silence/Filler removal, Viral Clipper (`$0.10/min`) | `141/141` caption styles + `plan_viral_auto_edit` (silence + filler + retake cuts + zoom keyframes) + `generate_seo_pack`, `$0` offline |
| **Submagic (Iris)** (`https://www.submagic.co/`) | Iris 1-click Auto-Edit, Magic Clips, Title/Hook/Description/Hashtag generators, Faceless Video Studio (`$12–$69/mo`) | `StoryBlueprint` 5-genre Faceless Studio + `plan_viral_auto_edit` + `generate_seo_pack` + 24 categorized tools in `ContentToolsCatalog` |
| **StoryCut** (`https://www.storycut.com/alternatives/submagic`) | AI Clips, Auto Edit, Magic Zoom, Silence/Filler/Retake removal | Combined silence + filler + `>= 75%` overlap retake-duplicate cutter + 3s hook punch-in & cadence zoom keyframes |
| **Exemplary AI** (`https://exemplary.ai/vidyo-alternative`) | Script/URL/PDF/PPT-to-Video, Audiogram Generator, Chapters & Show Notes | `compile_source_to_video_recipe` (ScriptText / `https://` URL / traversal-guarded `.pdf`) + `build_audiogram_recipe` + `MM:SS` YouTube Chapters |

## 3. Milestone 28 Shipped Architecture (`M28.1`–`M28.6`)

1. **`M28.1` Faceless Story & Genre AI Skill Studio (`crates/capstudio-skills/src/story_studio.rs`):** Deterministic 5-genre (`Horror`, `Documentary`, `Explainer`, `Motivation`, `KidsStory`) scene compiler with procedural Room/Set + Puppet Rig rotation, contiguous `[0, target_duration_ms]` timing, tension curve (`0.0..=1.0`), camera motion (`KenBurnsZoomIn`/`Out`, `PanLeftToRight`/`RightToLeft`, `DutchTiltCreep`, `StaticHold`), ambience/SFX cues, and self-verified Apache-2.0 `SKILL.md` + `Motion.md` frontmatter.
2. **`M28.2` 1-Click Viral Auto-Edit & Creator Tools Engine (`crates/capstudio-autopilot/src/creator_tools.rs`):** 4 pure-Rust engines: `plan_viral_auto_edit`, `generate_seo_pack`, `build_audiogram_recipe`, and `compile_source_to_video_recipe` with fail-closed validation.
3. **`M28.3` `111/111` C-ABI Bridge (`crates/capstudio-bridge/src/ffi_m28_pro.rs`):** Exported 5 panic-safe symbols (`#107`–`#111`): `capstudio_story_blueprint_json`, `capstudio_viral_auto_edit_json`, `capstudio_seo_pack_json`, `capstudio_audiogram_recipe_json`, `capstudio_source_to_video_json`; verified `111/111` symbol audit (`ffi_all_44_symbols_audit.rs`) and `5/5` E2E tests (`ffi_m28_pro_e2e.rs`).
4. **`M28.4` Flutter Creator Dashboard 2.0 (`apps/capstudio_app/`):** Expanded `ContentToolsCatalog` `16 -> 24` tools (6 per category), added `StoryStudioScreen` (5 genres, Room/Set + Puppet + tension preview, `SKILL.md` badge, Auto-Edit/SEO preview), wired `ProAiHubTab.storyStudio` & 7th `StudioHomeDashboard` glass tile, bound `111/111` Dart FFI, shipped 12-locale + `ar` RTL L10n (`capstudio_l10n_m28_strings.dart`), and passed `565/565` Flutter tests.
5. **`M28.5` CLI Parity & `dhat-heap` Zero-Leak Gate (`crates/capstudio-cli/src/m28_cmd.rs`, `crates/capstudio-qa/tests/dhat_m28_heap_zero_leak.rs`):** Added 5 `--json` CLI subcommands (`story-blueprint`, `viral-auto-edit`, `seo-pack`, `audiogram-recipe`, `source-to-video`) and verified `dhat-heap` `curr_blocks == 0 && curr_bytes == 0`.
6. **`M28.6` Living Docs Sync & Local Verification:** Synced `docs/MASTER_BUILD_PLAN.md`, `CHANGELOG.md`, `ARCHITECTURE.md`, and this research blueprint (`+214 Done / -1 Remaining`, `M9.10` GitHub push remains paused awaiting user confirmation).
