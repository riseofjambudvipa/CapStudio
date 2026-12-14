# ADR-004: Zero Silent Telemetry, Opt-In Redacted GitHub Bug Reports & Real Visual/E2E QA

- **Status:** Accepted
- **Date:** 2026-12-14

## Context
1. CapStudio is strictly privacy-first and must never phone home with silent background telemetry. However, when a real crash or export error occurs, users may want an effortless way to share sanitized diagnostic logs on GitHub Issues.
2. AI-generated test suites frequently fall into the "green-pass trap"—writing shallow unit tests that pass without running real binaries, testing negative failure modes, or visually verifying rendered UI frames.

## Decision
1. **Zero Silent Telemetry + Opt-In GitHub Diagnostics:** Never transmit analytics or crash data automatically. Provide an explicit user-initiated "Create Anonymous Bug Report" flow that runs every log line through `LocalSecretRedactor` (removing user paths, API keys, project titles, and PII), shows the user the exact redacted payload to review, and either exports a local `.json`/`.txt` bundle or opens a pre-filled GitHub Issue template URL.
2. **Professional Big-Tech Naming Discipline:** Ban AI-meta names (`wave_`, `batch_`, `lane_`, `team_`, `schedule_`, `w_1`, `run_1`) across all source filenames, modules, types, and commit messages; enforce mechanically in `tools/capstudio-arch-guard.py`.
3. **Real End-to-End & Visual Verification:** Every subsystem must include positive + negative invariant tests, live binary execution checks, and Flutter golden/screenshot visual verification across `120x240`, `360x640`, and `1920x1080` viewports. Hollow assertions (`assert!(true)`, `expect(true, isTrue)`) are mechanically rejected.

## Consequences
- Users stay in 100% control of their data while still getting 1-click redacted bug reporting to GitHub.
- Green CI guarantees real behavioral and visual correctness, not superficial test theater.
