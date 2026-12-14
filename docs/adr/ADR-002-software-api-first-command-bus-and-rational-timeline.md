# ADR-002: Software-API-First Command Bus & Exact Rational64 Timeline

- **Status:** Accepted
- **Date:** 2026-12-14

## Context
Prompt-stitched video editors fail as real products when UI widgets directly mutate floating-point clip timestamps and maintain ad-hoc undo stacks, leading to frame drift and broken undo/redo after AI edits.

## Decision
1. Define all mutations as typed `TimelineCommand` variants in `capstudio-api` executed exclusively through a `CommandBus`.
2. Represent every timestamp and duration as exact `RationalTime` (`num: i64, den: i64` reduced to canonical form).
3. Wrap every user drag or multi-step AI edit turn in an atomic transaction group (`begin_group` / `commit_group`) inside `capstudio-timeline` so Undo/Redo is 100% atomic and reversible in 1 click.

## Consequences
- UI, CLI, MCP, and AI agents share 100% identical semantics and validation invariants.
- Zero 29.97/23.976 NTSC drift across multi-hour timelines.
