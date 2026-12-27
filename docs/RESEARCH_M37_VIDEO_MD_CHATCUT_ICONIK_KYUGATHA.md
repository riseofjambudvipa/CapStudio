# Milestone 37 Research Dossier — `VIDEO.md` Progressive-Disclosure IR, ChatCut Conversational NLE + Two-Pass Verification, `iconik-ai` Canvas Short-Film / Skill Preflight & `kyugatha` Pause-Aligned Resumable Rendering

**Date**: 2026-12-26  
**Scope**: Clean-room Apache-2.0 / Zero-GPL technical study of 5 creator-AI & video-engineering ecosystems and direct integration into `/home/spark/capstudio-monorepo` (`v0.1.0`).

---

## 1. Source Matrix & Commercial-Safe License Firewall

| Source | Repository / URL | License | Clean-Room Adoption Status |
| :--- | :--- | :--- | :--- |
| **`JuneYaooo/rea-video`** | `https://github.com/JuneYaooo/rea-video` (22,098★, Python) + `videomd/videomd` | **Apache-2.0** (spec CC BY 4.0) | **ADOPT (Clean-Room Rust)**: `VIDEO.md` Progressive-Disclosure IR, Two-Stage Hierarchical Log-Pooling Fusion, Agent-as-VLM Review Loop, 4-Axis Camera Tracker (`CannotTell` abstention). **DO NOT BUNDLE**: `BandIt v2` (CC BY-SA 4.0), unverified `UVR MDX-Net` weights, `Remotion` (commercial license), or GPL FFmpeg builds. |
| **`chatcut.io` + `ChatCut-Inc/*`** | `https://chatcut.io/`, `ChatCut-Inc/agent-plugin` (1,229★), `ChatCut-Inc/viral-video-cloner` | **Apache-2.0** (plugins); core app closed-source | **ADOPT (Clean-Room Rust)**: Frame-native Asset/Instance NLE model (gap-preserving by default unless same-track ripple requested), Two-Pass Structural + Visual Verification Gate, Selection Mode Annotate Reference Chips, Speech Cleanup presets (`Natural`/`Tight`/`Relaxed`), Checkpoint/Undo ledger. |
| **`iconik-ai` Org & `iconikai.com/skills/toonshorts`** | `https://github.com/iconik-ai/agent-skills`, `iconik-ai/plugin`, `sannatkrdev-art/toonshorts-skill` | **MIT** | **ADOPT (Clean-Room Rust)**: `canvas-short-film` pure seeded `drawFrame(n)` contract, `0.1s` text-region collision auditor, loop-seam continuity check, `--frames A-B` partial re-render chunking, and `skill_check` offline pre-publish skill validator. |
| **`kyugatha/kyugatha.github.io`** | `https://github.com/kyugatha/kyugatha.github.io` (60 files + free skill ZIPs) | Root `license: null`; free packs prohibit reselling/brand reuse | **ADOPT PATTERNS ONLY (Zero assets/brand reuse)**: Pause-based narration line alignment (`samay` pattern without LLM audio hearing), declarative scene JSON -> contact-sheet gate (`--sheet`) -> resumable per-scene chunked rendering (`--mp4` skip-done). |

---

## 2. CapStudio Gap Audit (Pre-M37)

1. **`capstudio-mcp/src/http_server/rpc_dispatch.rs` (116 LOC)**: Only 4 of 16 tools executed real logic (`ai.dry_run_patch`, `timeline.add_track`, `diagnostics.redacted_report`, stubbed `skills.list`); the remaining 12 returned dummy `{ "status": "ok" }`, and `dispatch_json_rpc` did not yet route `server/discover`, conditional ETag `tools/list`, `subscriptions/listen`, or `io.modelcontextprotocol/tasks`.
2. **No `VIDEO.md` Progressive-Disclosure IR or Multi-Signal Shot Fusion**: `capstudio-skills` lacked a token-budgeted `VIDEO.md` IR emitter/validator separating observed facts from `~`-inferred estimates, a log-opinion pooling fusion engine with hard temporal constraints, an Agent-as-VLM review loop, and an offline `skill_check` preflight validator.
3. **No Chat-to-Edit Reference Chips or Two-Pass Verification Gate**: `capstudio-mcp` lacked typed Annotate Reference Chips (`ClipRef`, `FrameRangeRef`, `TranscriptSpanRef`, `RegionBoxRef`, `PenMaskRef`), gap-preserving vs. same-track ripple edit planning, and a fail-closed Two-Pass Structural + Visual Verification Gate.
4. **No Canvas Short-Film Loop-Seam / Text-Collision / 4-Axis Camera / Pause-Alignment QA**: `capstudio-code2video` lacked a `0.1s` text-region collision auditor, loop-seam continuity verifier, 4-axis segmented camera classifier with explicit `CannotTell` abstention, pause-based line-timestamp aligner (`samay`), and resumable `--frames A-B` chunk planner.

---

## 3. Milestone 37 Clean-Room Architecture (`M37.1–M37.5`)

- **M37.1 (`crates/capstudio-skills/src/video_md_ir.rs`)**: `VIDEO.md` Progressive-Disclosure IR emitter & validator, Two-Stage Hierarchical Log-Pooling Shot Fusion (`fuse_shot_evidence`), Agent-as-VLM Review Loop (`build_review_tasks` / `merge_review_answers`), and `validate_skill_bundle_preflight`.
- **M37.2 (`crates/capstudio-mcp/src/chat_edit_verifier.rs` + `src/http_server/rpc_dispatch.rs`)**: Live MCP `2026-07-28` RPC dispatch (`server/discover`, ETag `tools/list`, `subscriptions/listen`, `tasks/create|get`, plus live state-backed timeline/caption/audio/render/export/skills handlers) + ChatCut-grade Annotate Reference Chips, Gap-Preserving vs. Same-Track Ripple planner, and Two-Pass Structural + Visual Verification Gate.
- **M37.3 (`crates/capstudio-code2video/src/canvas_film_qa.rs`)**: `canvas-short-film` pure seeded `drawFrame(n)` loop-seam verifier, `0.1s` text-region collision auditor, 4-axis segmented camera motion classifier with `CannotTell` abstention, pause-based narration line aligner (`samay`), and resumable partial frame-range `--frames A-B` chunk planner.
- **M37.4 (`crates/capstudio-bridge`, `crates/capstudio-cli`, `crates/capstudio-qa`)**: Queued — Export `#144–#146` C-ABI FFI symbols, CLI `m37-probe`, and `dhat_m37_heap_zero_leak` CI gate.
- **M37.5 (`apps/capstudio_app/`)**: Queued — Bind M37 FFI in Dart and ship `VIDEO.md` Inspector, Chat-to-Edit Annotate Chips + Two-Pass Proof Panel, and Canvas Short-Film QA Board (`58 -> 62` tools, 12-locale + `ar` RTL).
