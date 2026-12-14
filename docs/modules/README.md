# CapStudio Modules Registry

| Crate / App | Responsibility | Allowed Dependencies | Forbidden Imports |
|---|---|---|---|
| `crates/capstudio-api` | Pure typed contracts, `RationalTime`, `TimelineCommand`, `CommandBus`, `LlmProvider` | `serde`, `serde_json`, `thiserror` | UI, GPU, SQLite, OS, CLI |
| `crates/capstudio-timeline` | Exact rational timeline state + atomic grouped Undo/Redo engine | `capstudio-api`, `serde`, `serde_json` | CLI, AI Provider, GPU, UI |
| `crates/capstudio-ai-provider` | OpenRouter (`:free`/BYOK) + Local OpenAI-compatible provider + local secret redactor | `capstudio-api`, `serde`, `serde_json` | CLI, GPU, UI |
| `crates/capstudio-cli` | Headless CLI automation sharing the exact Command Bus | `capstudio-api`, `capstudio-timeline`, `capstudio-ai-provider`, `serde_json` | Flutter UI |
| `apps/capstudio_app` | Flutter 3.50+ 6-platform thin UI shell (`120x240dp`–`4K`, `50 MiB` `ImageCache`) | Latest Flutter/Dart packages | Direct timeline business math |
