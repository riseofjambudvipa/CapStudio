# CapStudio Documentation Hub

Central index for CapStudio's architecture, API specifications, Architecture Decision Records (ADRs), milestone research, and compliance guides.

## Architecture & Engineering Specs
- [Architecture Overview](architecture/README.md) — 5-layer workspace design, dependency rules, and core invariants
- [Software API & FFI Specification](api/README.md) — `capstudio-api` contracts and full `158/158` C-ABI FFI registry
- [Modules & Crates Registry](modules/README.md) — All 34 Rust workspace crates and Flutter feature modules
- [Flutter App Guide](../apps/capstudio_app/README.md) — Cross-platform Flutter 3.50.3 UI, conditional Web/FFI runtime, and L10n
- [Master Build Plan](MASTER_BUILD_PLAN.md) — Milestone tracker (`M1–M40`) and verification gates

## Architecture Decision Records (ADRs)
- [ADR Index](adr/) — Formal architectural decisions including `ADR-004` (Zero Silent Telemetry), `ADR-005` (Ultra-HD Emoji Packs), and `ADR-008` (Mobile GPU Memory Ceilings)

## Trust, Governance & Release
- [Contributing Guide](../CONTRIBUTING.md) — Setup, coding invariants, and PR checklist
- [Security Policy](../SECURITY.md) — Threat model, parser/FFI hardening, and private disclosure
- [Privacy Policy](../PRIVACY_POLICY.md) — Local-first data guarantee and platform permissions
- [Code of Conduct](../CODE_OF_CONDUCT.md) — Contributor Covenant v2.1
- [Credits & Attributions](../CREDITS.md) — Zero-GPL third-party libraries and datasets
- [Changelog](../CHANGELOG.md) — Detailed milestone-by-milestone history

## Milestone Research & Audits
- Browse `docs/RESEARCH_M*.md` for deep technical specifications covering M18–M40 (optical flow, ACES 2.0, dotLottie v2.0, ADM EAR, rolling-shutter rectification, Dugan automixer, tetrahedral LUTs, and perceptual rate control).
