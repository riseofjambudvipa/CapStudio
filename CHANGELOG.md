# Changelog

## [0.1.0] - 2026-12-14
### Added
- Clean-slate `Apache-2.0` CapStudio monorepo foundation (`LICENSE`, `NOTICE`, `deny.toml`, `tools/capstudio-arch-guard.py`).
- Big-Tech A-to-Z living docs suite (`README.md`, `ARCHITECTURE.md`, `MASTER_BUILD_PLAN.md`, `DEFECT_PREVENTION.md`, `ADR-001`–`ADR-003`, `SECURITY.md`, `CONTRIBUTING.md`).
- `capstudio-api`: Exact `RationalTime`, `TimelineCommand`, `CommandBus`, `LlmProvider`, and `SecretRedactor` contracts.
- `capstudio-timeline`: Exact rational timeline engine with atomic grouped Undo/Redo transactions.
- `capstudio-ai-provider`: `OpenRouterProvider` (`:free` + BYOK), `LocalOpenAiCompatibleProvider`, and `LocalSecretRedactor`.
- `capstudio-cli`: Headless CLI verifying end-to-end Command Bus transactions and provider routing.
- `apps/capstudio_app`: Zero-warning Flutter 3.50.3 6-platform UI shell with `50 MiB` `ImageCache` cap and `120x240dp`–`4K` overflow tests.
