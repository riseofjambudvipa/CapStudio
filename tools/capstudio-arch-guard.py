#!/usr/bin/env python3
"""
CapStudio — Mechanical Architecture & Quality Guard
Module:      tools/capstudio-arch-guard.py
Purpose:     Enforce CapStudio engineering standards across Rust, Dart, WGSL,
             and Docs:
             - Max 500 LOC per source file
             - Mandatory SPDX-License-Identifier: Apache-2.0 header
             - Zero forbidden version tags in branding
             - Zero AI-meta/noob naming (wave_, batch_, lane_, team_, run_, w_1)
             - Zero stubs (todo!, unimplemented!, UnimplementedError)
             - Zero hollow tests (assert!(true), expect(true, isTrue))
             - Strict crate layer isolation
             - Mandatory A-to-Z living documentation files present
Platforms:   Windows, macOS, Linux (CI & Local)
Invariants:  Exits non-zero on any architectural, naming, or license violation.
License:     SPDX-License-Identifier: Apache-2.0
Copyright:   2026 CapStudio Contributors
"""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MAX_LOC = 500

REQUIRED_DOCS = [
    "LICENSE",
    "NOTICE",
    "README.md",
    "ARCHITECTURE.md",
    "SECURITY.md",
    "CONTRIBUTING.md",
    "CHANGELOG.md",
    "deny.toml",
    "docs/MASTER_BUILD_PLAN.md",
    "docs/DEFECT_PREVENTION.md",
    "docs/api/README.md",
    "docs/modules/README.md",
    "docs/adr/ADR-001-apache-2-and-zero-gpl-firewall.md",
    "docs/adr/ADR-002-software-api-first-command-bus-and-rational-timeline.md",
    "docs/adr/ADR-003-provider-agnostic-ai-openrouter-and-offline-onnx.md",
    "docs/adr/ADR-004-opt-in-anonymous-github-diagnostics-and-real-qa.md",
]

SOURCE_EXTS = {".rs", ".dart", ".wgsl"}
IGNORE_DIRS = {"target", ".dart_tool", "build", ".git", "linux", "macos", "windows", "android", "ios", "web"}
STUB_PATTERN = re.compile(r"\b(todo!|unimplemented!|UnimplementedError)\b")
FORBIDDEN_BRAND_PATTERN = re.compile(r"\bCapStudio[\s_-]?v2\b", re.IGNORECASE)
NOOB_FILENAME_PATTERN = re.compile(r"(^|[_-])(wave|batch|lane|team|schedule|w_\d+|run_\d+)([_.-]|$)", re.IGNORECASE)
HOLLOW_TEST_PATTERN = re.compile(r"(assert!\(\s*true\s*\)|expect\(\s*true\s*,\s*isTrue\s*\))")

FORBIDDEN_IMPORTS = {
    "capstudio-api": ["capstudio_timeline", "capstudio_ai_provider", "capstudio_cli", "rusqlite", "wgpu"],
    "capstudio-timeline": ["capstudio_cli", "capstudio_ai_provider", "wgpu"],
    "capstudio-ai-provider": ["capstudio_cli", "wgpu"],
}


def check_file(path: pathlib.Path, errors: list[str]) -> None:
    rel = path.relative_to(ROOT).as_posix()
    text = path.read_text(encoding="utf-8", errors="replace")
    lines = text.splitlines()

    if NOOB_FILENAME_PATTERN.search(path.name):
        errors.append(f"[NAMING] {rel} uses forbidden AI-meta filename (wave/batch/lane/team/schedule/w_)")

    if len(lines) > MAX_LOC:
        errors.append(f"[LOC>{MAX_LOC}] {rel} has {len(lines)} lines")

    head = "\n".join(lines[:25])
    if "SPDX-License-Identifier: Apache-2.0" not in head:
        errors.append(f"[HEADER] {rel} missing SPDX-License-Identifier: Apache-2.0 in top 25 lines")

    if FORBIDDEN_BRAND_PATTERN.search(text):
        errors.append(f"[BRAND] {rel} contains forbidden versioned CapStudio brand tag")

    if STUB_PATTERN.search(text):
        errors.append(f"[STUB] {rel} contains stub macro/error (todo!/unimplemented!/UnimplementedError)")

    if HOLLOW_TEST_PATTERN.search(text):
        errors.append(f"[HOLLOW_TEST] {rel} contains a meaningless green-pass assertion")

    parts = path.relative_to(ROOT).parts
    if len(parts) >= 2 and parts[0] == "crates":
        crate_name = parts[1]
        for forbidden in FORBIDDEN_IMPORTS.get(crate_name, []):
            if re.search(rf"\buse\s+{re.escape(forbidden)}\b", text):
                errors.append(f"[LAYER] {rel} ({crate_name}) imports forbidden crate {forbidden}")


def main() -> int:
    errors: list[str] = []

    for doc in REQUIRED_DOCS:
        if not (ROOT / doc).is_file():
            errors.append(f"[DOCS] Missing required living doc: {doc}")

    checked = 0
    for path in ROOT.rglob("*"):
        if not path.is_file():
            continue
        if any(part in IGNORE_DIRS for part in path.parts):
            continue
        if path.suffix in SOURCE_EXTS:
            checked += 1
            check_file(path, errors)

    if errors:
        print(f"CapStudio Arch Guard FAILED ({len(errors)} violations across {checked} source files):")
        for err in errors:
            print(f"  - {err}")
        return 1

    print(f"CapStudio Arch Guard PASSED ({checked} source files, {len(REQUIRED_DOCS)} required docs verified).")
    return 0


if __name__ == "__main__":
    sys.exit(main())
