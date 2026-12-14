# CapStudio

**CapStudio** is an open-source (`Apache-2.0`), privacy-first, 6-platform (**Windows, macOS, Linux, Android, iOS, Web**) AI Video Studio engineered in **Rust + WGSL + Flutter**.

## Core Principles
1. **Single Official License (`Apache-2.0`):** Strict Zero-GPL & commercial-safe dependency firewall enforced mechanically via `deny.toml`.
2. **100% Software-API-First:** Every UI action, CLI command, MCP tool call, and AI edit flows through the exact same typed `capstudio-api` Command Bus and Trait Registries—zero hardcoded `if/else` spaghetti.
3. **Real Product Engineering (Zero Drift, Atomic Undo/Redo):** Exact `Rational64` timebase (zero 29.97/23.976 drift), atomic grouped transactions (1-click Undo/Redo of entire multi-step AI turns), `<500 LOC`/file, zero stubs, zero warnings.
4. **BYOK + OpenRouter Free AI + Offline ONNX:** Connect **OpenRouter `:free` models**, local Ollama/`llama.cpp`, or offline ONNX models through the provider-agnostic `LlmProvider` trait, protected by local PII/secret redaction.
5. **Budget Hardware & Micro-Screen Survival:** Runs smoothly on 2–3 GB RAM Android phones (`50 MiB` `ImageCache` cap) with zero `RenderFlex` overflow from `120x240dp` to `3840x2160dp`.

## Repository Layout
- `crates/capstudio-api` — Pure typed contracts (`RationalTime`, `Command`, `CommandBus`, `LlmProvider`, errors).
- `crates/capstudio-timeline` — Exact `Rational64` timeline engine with atomic grouped Undo/Redo transactions.
- `crates/capstudio-ai-provider` — Provider-agnostic AI registry (`OpenRouterProvider` `:free` + local OpenAI-compatible + local secret redactor).
- `crates/capstudio-cli` — Headless automation CLI sharing the exact same Command Bus.
- `apps/capstudio_app` — Flutter 3.50+ 6-platform UI shell (`120x240dp` to `4K` zero-overflow verified).
- `docs/` — Complete A-to-Z living documentation (`ARCHITECTURE.md`, `MASTER_BUILD_PLAN.md`, `DEFECT_PREVENTION.md`, ADRs, API specs, module docs).
- `tools/capstudio-arch-guard.py` — Automated architectural, license, header, stub, and LOC gate.

## Quick Verification
```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
python3 tools/capstudio-arch-guard.py
cd apps/capstudio_app && flutter analyze --fatal-infos --fatal-warnings && flutter test
```
