#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""
CapStudio — Mechanical Architecture & Quality Guard
Module:      tools/capstudio-arch-guard.py
Purpose:     Enforce CapStudio engineering standards across Rust, Dart, WGSL,
             Tool Scripts, and Docs:
             - Max 500 LOC per source/tool file
             - Mandatory SPDX-License-Identifier: Apache-2.0 header
             - Zero forbidden version tags in branding (v2, v3, v4, v5...)
             - Zero AI-meta/noob naming (wave_, batch_, lane_, team_, run_, w_1)
             - Zero stubs (todo!, unimplemented!, UnimplementedError)
             - Zero hollow tests (assert!(true), expect(true, isTrue))
             - Zero hardcoded OS user paths in production source code & tool scripts
             - Strict crate layer isolation
             - Mandatory A-to-Z living documentation files present (including ADR-001..ADR-008)
Platforms:   Windows, macOS, Linux (CI & Local)
Invariants:  Exits non-zero on any architectural, naming, portability, or license violation.
License:     SPDX-License-Identifier: Apache-2.0
Copyright:   2026 CapStudio Contributors
"""

from __future__ import annotations

import json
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
    "docs/adr/ADR-005-multilingual-emoji-and-magic-emoji.md",
    "docs/adr/ADR-006-offline-tts-and-permissive-ai-media-models.md",
    "docs/adr/ADR-007-mit-synchronized-audio-video-generation-and-upscaling.md",
    "docs/adr/ADR-008-vello-sparse-strips-hybrid-gpu-and-cpu-parity.md",
]

SOURCE_EXTS = {".rs", ".dart", ".wgsl"}
TOOL_SCRIPT_EXTS = {".py", ".sh"}
IGNORE_DIRS = {
    "target",
    ".dart_tool",
    "build",
    ".git",
    "linux",
    "macos",
    "windows",
    "android",
    "ios",
    "web",
    "capstudio-backups",
}
STUB_PATTERN = re.compile(r"\b(?:todo!|unimplemented!)|\bUnimplementedError\b")
FORBIDDEN_BRAND_PATTERN = re.compile(r"\bCapStudio[\s_-]?v\d+\b", re.IGNORECASE)
NOOB_FILENAME_PATTERN = re.compile(
    r"(^|[_.-])(m\d+|milestone\d*|sprint\d*|wave\d*|batch\d*|lane\d*|team\d*|schedule\d*|w_?\d+|run_?\d+|phase_?\d+|v\d+_parity)([_.-]|$)",
    re.IGNORECASE,
)
NAMING_ALLOWLIST = {
    "sound_wave.png",
    "phase_vocoder_stretch.rs",
    "phase_vocoder_types.rs",
    "phase_vocoder_stretch_e2e.rs",
}
RATCHET_PATH = ROOT / "tools" / "naming_debt_ratchet.json"
HEADER_RATCHET_PATH = ROOT / "tools" / "header_debt_ratchet.json"
REQUIRED_HEADER_FIELDS = ("Module:", "Purpose:", "Invariants:")


def load_naming_ratchet() -> set[str]:
    if not RATCHET_PATH.is_file():
        return set()
    data = json.loads(RATCHET_PATH.read_text(encoding="utf-8"))
    return set(data.get("files", []))


def load_header_ratchet() -> set[str]:
    if not HEADER_RATCHET_PATH.is_file():
        return set()
    data = json.loads(HEADER_RATCHET_PATH.read_text(encoding="utf-8"))
    return set(data.get("files", []))


def missing_rich_header_fields(head: str) -> list[str]:
    missing: list[str] = []
    if "copyright" not in head.lower():
        missing.append("Copyright")
    for field in REQUIRED_HEADER_FIELDS:
        if field not in head:
            missing.append(field)
    return missing
HOLLOW_TEST_PATTERN = re.compile(r"(assert!\(\s*true\s*\)|expect\(\s*true\s*,\s*isTrue\s*\))")
HARDCODED_PATH_PATTERN = re.compile(r'["\'](/home/[A-Za-z0-9._-]+/|/Users/[A-Za-z0-9._-]+/|[A-Za-z]:\\\\Users\\\\[A-Za-z0-9._-]+\\\\)')

BANNED_CARGO_CRATES = (
    "ffmpeg-next",
    "ffmpeg-sys",
    "ffmpeg-sys-next",
    "x264",
    "x265",
    "espeak-ng",
    "piper-tts",
    "loqui",
    "evalexpr",
    "vst3-sys",
    "zenquant",
    "imagequant",
    "ttf-parser",
    "smartstring",
)
OPENH264_SOURCE_PATTERN = re.compile(
    r'openh264/source'
    r'|openh264\s*=\s*\{[^}]*features\s*=\s*\[[^\]]*["\']source["\']'
    r'|\[[^\]]*\.openh264\][^\[]*features\s*=\s*\[[^\]]*["\']source["\']',
    re.IGNORECASE | re.DOTALL,
)

FORBIDDEN_IMPORTS = {
    "capstudio-api": ["capstudio_timeline", "capstudio_ai_provider", "capstudio_cli", "rusqlite", "wgpu"],
    "capstudio-timeline": ["capstudio_cli", "capstudio_ai_provider", "wgpu"],
    "capstudio-ai-provider": ["capstudio_cli", "wgpu"],
}


def strip_rust_test_module(text: str) -> str:
    """Exclude #[cfg(test)] blocks when checking for hardcoded test fixture paths."""
    idx = text.find("#[cfg(test)]")
    return text[:idx] if idx != -1 else text


def check_file(
    path: pathlib.Path,
    errors: list[str],
    naming_ratchet: set[str] | None = None,
    header_ratchet: set[str] | None = None,
) -> None:
    rel = path.relative_to(ROOT).as_posix()
    text = path.read_text(encoding="utf-8", errors="replace")
    lines = text.splitlines()

    if path.name not in NAMING_ALLOWLIST and NOOB_FILENAME_PATTERN.search(path.name):
        if naming_ratchet is None or rel not in naming_ratchet:
            errors.append(f"[NAMING] {rel} uses forbidden roadmap/meta filename (m#/milestone/wave/sprint/v#_parity)")

    if len(lines) > MAX_LOC:
        errors.append(f"[LOC>{MAX_LOC}] {rel} has {len(lines)} lines")

    head = "\n".join(lines[:25])
    if "SPDX-License-Identifier: Apache-2.0" not in head:
        errors.append(f"[HEADER] {rel} missing SPDX-License-Identifier: Apache-2.0 in top 25 lines")
    if header_ratchet is not None:
        missing_meta = missing_rich_header_fields(head)
        if rel in header_ratchet:
            if not missing_meta:
                errors.append(
                    f"[HEADER-RATCHET] {rel} now has full professional header; delete it from tools/header_debt_ratchet.json"
                )
        elif missing_meta:
            errors.append(
                f"[HEADER-META] {rel} missing professional header fields ({', '.join(missing_meta)}) in top 25 lines"
            )
    if header_ratchet is not None:
        missing_meta = missing_rich_header_fields(head)
        if rel in header_ratchet:
            if not missing_meta:
                errors.append(
                    f"[HEADER-RATCHET] {rel} now has full professional header; delete it from tools/header_debt_ratchet.json"
                )
        elif missing_meta:
            errors.append(
                f"[HEADER-META] {rel} missing professional header fields ({', '.join(missing_meta)}) in top 25 lines"
            )

    if FORBIDDEN_BRAND_PATTERN.search(text):
        errors.append(f"[BRAND] {rel} contains forbidden versioned CapStudio brand tag (v2/v3/v4/...)")

    if STUB_PATTERN.search(text):
        errors.append(f"[STUB] {rel} contains stub macro/error (todo!/unimplemented!/UnimplementedError)")

    if HOLLOW_TEST_PATTERN.search(text):
        errors.append(f"[HOLLOW_TEST] {rel} contains a meaningless green-pass assertion")

    is_test_file = "/test/" in f"/{rel}" or path.name.endswith("_test.dart") or path.name.endswith("_test.rs")
    if not is_test_file:
        prod_text = strip_rust_test_module(text) if path.suffix == ".rs" else text
        if HARDCODED_PATH_PATTERN.search(prod_text):
            errors.append(f"[PORTABILITY] {rel} contains hardcoded OS user path; use dynamic OS/env path resolution")

    parts = path.relative_to(ROOT).parts
    if len(parts) >= 2 and parts[0] == "crates":
        crate_name = parts[1]
        for forbidden in FORBIDDEN_IMPORTS.get(crate_name, []):
            if re.search(rf"\buse\s+{re.escape(forbidden)}\b", text):
                errors.append(f"[LAYER] {rel} ({crate_name}) imports forbidden crate {forbidden}")


def check_tool_script(
    path: pathlib.Path,
    errors: list[str],
    header_ratchet: set[str] | None = None,
) -> None:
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
        errors.append(f"[BRAND] {rel} contains forbidden versioned CapStudio brand tag (v2/v3/v4/...)")

    is_self_or_test = rel == "tools/capstudio-arch-guard.py" or path.name.startswith("test_")
    if not is_self_or_test and HARDCODED_PATH_PATTERN.search(text):
        errors.append(f"[PORTABILITY] {rel} contains hardcoded OS user path; use dynamic OS/env path resolution")


def check_cargo_manifest(path: pathlib.Path, errors: list[str]) -> None:
    rel = path.relative_to(ROOT).as_posix()
    text = path.read_text(encoding="utf-8", errors="replace")
    if OPENH264_SOURCE_PATTERN.search(text):
        errors.append(f"[ZERO-GPL] {rel} activates forbidden openh264/source feature (libloading-only required)")
    for crate in BANNED_CARGO_CRATES:
        if re.search(rf"^\s*{re.escape(crate)}\s*=", text, re.MULTILINE):
            errors.append(f"[ZERO-GPL] {rel} declares banned GPL/LGPL crate {crate}")


def main() -> int:
    errors: list[str] = []

    for doc in REQUIRED_DOCS:
        if not (ROOT / doc).is_file():
            errors.append(f"[DOCS] Missing required living doc: {doc}")

    naming_ratchet = load_naming_ratchet()
    for stale in sorted(naming_ratchet):
        if not (ROOT / stale).is_file():
            errors.append(f"[NAMING-RATCHET] {stale} was removed/renamed; delete it from tools/naming_debt_ratchet.json to lock in progress")

    header_ratchet = load_header_ratchet()
    for stale in sorted(header_ratchet):
        if not (ROOT / stale).is_file():
            errors.append(f"[HEADER-RATCHET] {stale} was removed/renamed; delete it from tools/header_debt_ratchet.json to lock in progress")

    checked = 0
    for path in ROOT.rglob("*"):
        if not path.is_file():
            continue
        if any(part in IGNORE_DIRS for part in path.parts):
            continue
        if path.name == "Cargo.toml":
            check_cargo_manifest(path, errors)
            continue
        rel_parts = path.relative_to(ROOT).parts
        if len(rel_parts) >= 2 and rel_parts[0] == "tools" and path.suffix in TOOL_SCRIPT_EXTS:
            checked += 1
            check_tool_script(path, errors, header_ratchet)
            continue
        if path.suffix in SOURCE_EXTS:
            checked += 1
            check_file(path, errors, naming_ratchet, header_ratchet)

    if errors:
        print(f"CapStudio Arch Guard FAILED ({len(errors)} violations across {checked} source/tool files):")
        for err in errors:
            print(f"  - {err}")
        return 1

    print(
        f"CapStudio Arch Guard PASSED ({checked} source/tool files, {len(REQUIRED_DOCS)} required docs verified)."
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
