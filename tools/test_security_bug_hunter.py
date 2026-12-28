#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Unit tests for tools/capstudio-security-bug-hunter.py."""

from __future__ import annotations

import importlib.util
from pathlib import Path
import unittest

SCRIPT_PATH = Path(__file__).resolve().parent / "capstudio-security-bug-hunter.py"
SPEC = importlib.util.spec_from_file_location("capstudio_security_bug_hunter", SCRIPT_PATH)
assert SPEC is not None and SPEC.loader is not None
HUNTER = importlib.util.module_from_spec(SPEC)
import sys
sys.modules[SPEC.name] = HUNTER
SPEC.loader.exec_module(HUNTER)


class TestSecurityBugHunter(unittest.TestCase):
    def test_flags_production_rust_unwrap_and_ignores_cfg_test(self) -> None:
        src = (
            "pub fn ok() -> i32 { 1 }\n"
            "pub fn bad(x: Option<i32>) -> i32 { x.unwrap() }\n"
            "#[cfg(test)]\n"
            "mod tests {\n"
            "    #[test]\n"
            "    fn t() { Some(1).unwrap(); }\n"
            "}\n"
        )
        findings = HUNTER.scan_rust_file(Path("a.rs"), "crates/demo/src/a.rs", src)
        rules = [f.rule for f in findings]
        self.assertEqual(rules, ["RUST_PROD_UNWRAP"])

    def test_flags_unsafe_without_safety_comment_and_accepts_documented(self) -> None:
        undoc = "pub fn f() { unsafe { let _ = 1; } }\n"
        doc = "pub fn f() {\n    // SAFETY: invariant checked.\n    unsafe { let _ = 1; }\n}\n"
        self.assertEqual(
            [f.rule for f in HUNTER.scan_rust_file(Path("u.rs"), "crates/x/src/u.rs", undoc)],
            ["RUST_UNSAFE_NO_SAFETY_COMMENT"],
        )
        self.assertEqual(
            HUNTER.scan_rust_file(Path("d.rs"), "crates/x/src/d.rs", doc),
            [],
        )

    def test_flags_python_unsafe_deserialization_and_secrets(self) -> None:
        bad_py = "import pickle\nx = pickle.loads(b'abc')\nkey = 'sk-or-v1-' + 'A'*24\n"
        findings = HUNTER.scan_python_file(Path("tool.py"), "tools/tool.py", bad_py)
        rules = {f.rule for f in findings}
        self.assertIn("PY_UNSAFE_PICKLE", rules)

    def test_flags_dart_tls_bypass_and_inner_html(self) -> None:
        bad_dart = (
            "void f(dynamic client, dynamic el) {\n"
            "  client.badCertificateCallback = (c, h, p) => true;\n"
            "  el.innerHTML = '<b>x</b>';\n"
            "}\n"
        )
        findings = HUNTER.scan_dart_file(Path("net.dart"), "apps/capstudio_app/lib/net.dart", bad_dart)
        rules = {f.rule for f in findings}
        self.assertEqual(rules, {"DART_TLS_BYPASS", "DART_UNSAFE_INNER_HTML"})


if __name__ == "__main__":
    unittest.main()
