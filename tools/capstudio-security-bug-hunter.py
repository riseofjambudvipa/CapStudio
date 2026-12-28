#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""CapStudio Continuous Bug, Error & Security Vulnerability Hunter.

Scans the entire monorepo (Rust crates, Flutter/Dart app, Python tools) for
high-severity bug classes and security/zero-day anti-patterns:
  - Production Rust panics (.unwrap(), .expect(), panic!, todo!, unimplemented!)
  - Unaudited unsafe blocks / transmute without an adjacent `// SAFETY:` proof
  - Command injection (shell invocation) and unsafe deserialization (eval/pickle)
  - TLS verification bypasses and hardcoded secrets/private keys
  - Hardcoded user-specific OS paths in production source
"""

from __future__ import annotations

import argparse
import re
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Iterable, List, Sequence

REPO_ROOT = Path(__file__).resolve().parent.parent

SECRET_PATTERNS: Sequence[tuple[str, re.Pattern[str]]] = (
    ("HARDCODED_OPENROUTER_KEY", re.compile(r"sk-or-v1-[A-Za-z0-9]{20,}")),
    ("HARDCODED_GITHUB_TOKEN", re.compile(r"\b(?:ghp_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{30,})")),
    (
        "HARDCODED_PRIVATE_KEY",
        re.compile(r"-----BEGIN (?:RSA |EC |OPENSSH )?PRIVATE KEY-----[\r\n]+[A-Za-z0-9+/=]{16,}"),
    ),
)

TLS_BYPASS_PATTERNS: Sequence[tuple[str, re.Pattern[str]]] = (
    ("RUST_TLS_BYPASS", re.compile(r"danger_accept_invalid_certs\s*\(\s*true\s*\)")),
    ("DART_TLS_BYPASS", re.compile(r"badCertificateCallback\s*=\s*\([^)]*\)\s*=>\s*true")),
    ("PYTHON_TLS_BYPASS", re.compile(r"verify\s*=\s*False")),
)

RUST_PROD_PANIC_PATTERNS: Sequence[tuple[str, re.Pattern[str]]] = (
    ("RUST_PROD_UNWRAP", re.compile(r"\.unwrap\s*\(")),
    ("RUST_PROD_EXPECT", re.compile(r"\.expect\s*\(")),
    ("RUST_PROD_PANIC", re.compile(r"\b(?:panic|todo|unimplemented)\s*!\s*\(")),
    ("RUST_SHELL_INJECTION", re.compile(r'Command::new\s*\(\s*"(?:sh|bash|cmd|powershell)"\s*\)')),
)

PYTHON_UNSAFE_PATTERNS: Sequence[tuple[str, re.Pattern[str]]] = (
    ("PY_UNSAFE_EVAL_EXEC", re.compile(r"\b(?:eval|exec)\s*\(")),
    ("PY_UNSAFE_PICKLE", re.compile(r"\bpickle\.loads?\s*\(")),
    ("PY_UNSAFE_YAML_LOAD", re.compile(r"\byaml\.load\s*\((?![^)]*SafeLoader)")),
)

DART_UNSAFE_PATTERNS: Sequence[tuple[str, re.Pattern[str]]] = (
    ("DART_UNSAFE_INNER_HTML", re.compile(r"\binnerHTML\s*=")),
)

UNSAFE_BLOCK_RE = re.compile(r"\bunsafe\s*(?:\{|fn\b)")
HARDCODED_USER_PATH_RE = re.compile(r"(?:/home/[a-zA-Z0-9_.-]+/|/Users/[a-zA-Z0-9_.-]+/|C:\\\\Users\\\\)")
CFG_TEST_RE = re.compile(r"#\s*\[\s*cfg\s*\(\s*test\s*\)\s*\]")


@dataclass(frozen=True)
class Finding:
    severity: str
    rule: str
    path: str
    line: int
    snippet: str


def _is_rust_test_file(rel: str) -> bool:
    name = Path(rel).name
    return (
        "/tests/" in f"/{rel}"
        or name == "tests.rs"
        or name.endswith("_test.rs")
        or name.endswith("_tests.rs")
    )


def _strip_rust_test_tail(lines: Sequence[str]) -> List[tuple[int, str]]:
    """Return production (1-based line_no, text) excluding #[cfg(test)] sections."""
    prod: List[tuple[int, str]] = []
    skip_depth = 0
    in_cfg_test = False
    for idx, raw in enumerate(lines, start=1):
        stripped = raw.strip()
        if stripped.startswith("//"):
            continue
        if CFG_TEST_RE.search(raw):
            in_cfg_test = True
            continue
        if in_cfg_test:
            opens = raw.count("{")
            closes = raw.count("}")
            if skip_depth == 0 and opens == 0:
                if stripped.endswith(";"):
                    in_cfg_test = False
                continue
            skip_depth += opens - closes
            if skip_depth <= 0:
                in_cfg_test = False
                skip_depth = 0
            continue
        prod.append((idx, raw))
    return prod


def _has_safety_comment(lines: Sequence[str], line_no: int) -> bool:
    start = max(0, line_no - 6)
    window = "\n".join(lines[start:line_no])
    return "safety:" in window.lower()


def _scan_multiline_secrets(rel: str, text: str) -> List[Finding]:
    findings: List[Finding] = []
    for rule, pat in SECRET_PATTERNS:
        for match in pat.finditer(text):
            line_no = text.count("\n", 0, match.start()) + 1
            snippet = match.group(0).splitlines()[0][:120]
            findings.append(Finding("CRITICAL", rule, rel, line_no, snippet))
    return findings


def scan_rust_file(path: Path, rel: str, text: str) -> List[Finding]:
    findings = _scan_multiline_secrets(rel, text)
    lines = text.splitlines()
    for idx, raw in enumerate(lines, start=1):
        for rule, pat in TLS_BYPASS_PATTERNS:
            if pat.search(raw):
                findings.append(Finding("HIGH", rule, rel, idx, raw.strip()[:120]))

    if _is_rust_test_file(rel):
        return findings

    for idx, raw in _strip_rust_test_tail(lines):
        if HARDCODED_USER_PATH_RE.search(raw):
            findings.append(Finding("HIGH", "HARDCODED_OS_PATH", rel, idx, raw.strip()[:120]))
        for rule, pat in RUST_PROD_PANIC_PATTERNS:
            if pat.search(raw):
                findings.append(Finding("HIGH", rule, rel, idx, raw.strip()[:120]))
        if UNSAFE_BLOCK_RE.search(raw) and not _has_safety_comment(lines, idx):
            findings.append(Finding("MEDIUM", "RUST_UNSAFE_NO_SAFETY_COMMENT", rel, idx, raw.strip()[:120]))
    return findings


def scan_dart_file(path: Path, rel: str, text: str) -> List[Finding]:
    findings = _scan_multiline_secrets(rel, text)
    is_test_file = "/test/" in f"/{rel}" or rel.endswith("_test.dart")
    for idx, raw in enumerate(text.splitlines(), start=1):
        stripped = raw.strip()
        if stripped.startswith("//"):
            continue
        for rule, pat in TLS_BYPASS_PATTERNS:
            if pat.search(raw):
                findings.append(Finding("HIGH", rule, rel, idx, stripped[:120]))
        if not is_test_file:
            if HARDCODED_USER_PATH_RE.search(raw):
                findings.append(Finding("HIGH", "HARDCODED_OS_PATH", rel, idx, stripped[:120]))
            for rule, pat in DART_UNSAFE_PATTERNS:
                if pat.search(raw):
                    findings.append(Finding("HIGH", rule, rel, idx, stripped[:120]))
    return findings


def scan_python_file(path: Path, rel: str, text: str) -> List[Finding]:
    if path.name.startswith("test_") or path.name == "capstudio-security-bug-hunter.py":
        return []
    findings = _scan_multiline_secrets(rel, text)
    for idx, raw in enumerate(text.splitlines(), start=1):
        stripped = raw.strip()
        if stripped.startswith("#"):
            continue
        for rule, pat in TLS_BYPASS_PATTERNS:
            if pat.search(raw):
                findings.append(Finding("HIGH", rule, rel, idx, stripped[:120]))
        for rule, pat in PYTHON_UNSAFE_PATTERNS:
            if pat.search(raw):
                findings.append(Finding("HIGH", rule, rel, idx, stripped[:120]))
    return findings


def iter_source_files(root: Path) -> Iterable[Path]:
    targets = [root / "crates", root / "apps" / "capstudio_app" / "lib", root / "tools"]
    for base in targets:
        if not base.exists():
            continue
        for p in sorted(base.rglob("*")):
            if not p.is_file():
                continue
            if any(part in {"target", "build", ".dart_tool", "__pycache__", ".git"} for part in p.parts):
                continue
            if p.suffix in {".rs", ".dart", ".py"}:
                yield p


def scan_repository(root: Path) -> tuple[int, List[Finding]]:
    scanned = 0
    findings: List[Finding] = []
    for path in iter_source_files(root):
        scanned += 1
        rel = path.relative_to(root).as_posix()
        text = path.read_text(encoding="utf-8", errors="replace")
        if path.suffix == ".rs":
            findings.extend(scan_rust_file(path, rel, text))
        elif path.suffix == ".dart":
            findings.extend(scan_dart_file(path, rel, text))
        elif path.suffix == ".py":
            findings.extend(scan_python_file(path, rel, text))
    return scanned, findings


def main(argv: Sequence[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="CapStudio static bug & security hunter")
    parser.add_argument("--root", type=Path, default=REPO_ROOT, help="Repository root to scan")
    parser.add_argument("--strict-medium", action="store_true", help="Fail on MEDIUM findings as well")
    args = parser.parse_args(argv)

    scanned, findings = scan_repository(args.root)
    crit_high = [f for f in findings if f.severity in {"CRITICAL", "HIGH"}]
    medium = [f for f in findings if f.severity == "MEDIUM"]

    print(
        f"CapStudio Security & Bug Hunter: scanned {scanned} files | "
        f"CRITICAL/HIGH={len(crit_high)} | MEDIUM={len(medium)}"
    )
    for f in crit_high + medium[:15]:
        print(f"  [{f.severity}] {f.rule} {f.path}:{f.line} -> {f.snippet}")
    if len(medium) > 15:
        print(f"  ... and {len(medium) - 15} more MEDIUM findings")

    if crit_high or (args.strict_medium and medium):
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
