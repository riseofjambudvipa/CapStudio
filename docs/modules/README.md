# CapStudio Modules Registry

## Workspace Crates & Application

| Crate / App | Responsibility | Allowed Dependencies | Forbidden Imports |
|---|---|---|---|
| `crates/capstudio-api` | Pure typed contracts, `RationalTime`, `TimelineCommand`, `CommandBus`, `LlmProvider`, `SecretRedactor` | `serde`, `serde_json`, `thiserror` | UI, GPU, SQLite, OS, CLI |
| `crates/capstudio-timeline` | Exact rational timeline state + atomic grouped Undo/Redo engine | `capstudio-api`, `serde`, `serde_json` | CLI, AI Provider, GPU, UI |
| `crates/capstudio-ai-provider` | OpenRouter (`:free`/BYOK) + Local OpenAI-compatible provider + `LocalSecretRedactor` | `capstudio-api`, `serde`, `serde_json` | CLI, GPU, UI |
| `crates/capstudio-cli` | Headless CLI automation sharing the exact Command Bus | `capstudio-api`, `capstudio-timeline`, `capstudio-ai-provider`, `serde_json` | Flutter UI |
| `apps/capstudio_app` | Flutter 3.50.3 6-platform thin UI shell (`package:material_ui/material_ui.dart`, `120x240dp`–`4K`, `50 MiB` `ImageCache`) | Latest Flutter/Dart packages | Direct timeline business math |

## Developer Tooling (`tools/`)

| Script | Responsibility |
|---|---|
| `tools/capstudio-arch-guard.py` | Enforces `<500 LOC`, `Apache-2.0` headers, crate layer isolation, zero hardcoded OS paths, zero stubs/hollow tests, and required living docs (`ADR-001`–`ADR-005`). |
| `tools/capstudio-verify.sh` | Unified verification runner (`--guard`, `--rust`, `--crate <path>`, `--flutter`, `--all`) with `BASH_ENV` isolation and dynamic temp build caching. |
| `tools/capstudio-commit.sh` | Lock-protected (`flock`), path-scoped Git commit wrapper for safe concurrent builds. |
| `tools/capstudio-backup.py` | Cross-platform repository backup utility creating professionally named Git bundles (`capstudio-backup-YYYYMMDD-HHMMSS.bundle`). |
