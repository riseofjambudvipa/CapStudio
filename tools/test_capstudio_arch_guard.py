# SPDX-License-Identifier: Apache-2.0
"""
CapStudio — Mechanical Architecture Guard Unit Tests
Module:      tools/test_capstudio_arch_guard.py
Purpose:     Positive and negative unit tests for tools/capstudio-arch-guard.py.
Platforms:   Windows, macOS, Linux (CI & Local)
Invariants:  Validates naming ratchet, professional header ratchet, LOC, and Zero-GPL checks.
License:     SPDX-License-Identifier: Apache-2.0
Copyright:   2026 CapStudio Contributors
"""

from __future__ import annotations

import importlib.util
import pathlib
import tempfile
import unittest

GUARD_PATH = pathlib.Path(__file__).resolve().parent / "capstudio-arch-guard.py"


def load_guard_module():
    spec = importlib.util.spec_from_file_location("capstudio_arch_guard", GUARD_PATH)
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class CapStudioArchGuardTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.guard = load_guard_module()

    def _run_check_file(
        self,
        rel_path: str,
        content: str,
        naming_ratchet: set[str] | None = None,
        header_ratchet: set[str] | None = None,
    ) -> list[str]:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_root = pathlib.Path(tmp)
            target = tmp_root / rel_path
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(content, encoding="utf-8")
            orig_root = self.guard.ROOT
            try:
                self.guard.ROOT = tmp_root
                errors: list[str] = []
                self.guard.check_file(target, errors, naming_ratchet=naming_ratchet, header_ratchet=header_ratchet)
                return errors
            finally:
                self.guard.ROOT = orig_root

    def _run_check_tool(self, rel_path: str, content: str) -> list[str]:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_root = pathlib.Path(tmp)
            target = tmp_root / rel_path
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(content, encoding="utf-8")
            orig_root = self.guard.ROOT
            try:
                self.guard.ROOT = tmp_root
                errors: list[str] = []
                self.guard.check_tool_script(target, errors)
                return errors
            finally:
                self.guard.ROOT = orig_root

    def _run_check_cargo(self, rel_path: str, content: str) -> list[str]:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_root = pathlib.Path(tmp)
            target = tmp_root / rel_path
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(content, encoding="utf-8")
            orig_root = self.guard.ROOT
            try:
                self.guard.ROOT = tmp_root
                errors: list[str] = []
                self.guard.check_cargo_manifest(target, errors)
                return errors
            finally:
                self.guard.ROOT = orig_root

    def test_valid_rust_file_passes_including_cfg_test_fixture_path(self) -> None:
        src = (
            "// SPDX-License-Identifier: Apache-2.0\n"
            "pub fn add(a: i32, b: i32) -> i32 { a + b }\n"
            "#[cfg(test)]\n"
            "mod tests {\n"
            "    #[test]\n"
            "    fn fixture_path() {\n"
            '        let sample = "/Users/example/secret.txt";\n'
            "        assert_eq!(sample.len(), 25);\n"
            "    }\n"
            "}\n"
        )
        self.assertEqual(self._run_check_file("crates/capstudio-api/src/sample.rs", src), [])

    def test_missing_spdx_and_loc_overflow_fail_closed(self) -> None:
        src = "\n".join(f"pub const V_{i}: usize = {i};" for i in range(505))
        errors = self._run_check_file("crates/capstudio-api/src/big.rs", src)
        self.assertTrue(any("[HEADER]" in e for e in errors))
        self.assertTrue(any("[LOC>500]" in e for e in errors))

    def test_stubs_hollow_tests_brand_and_noob_naming_fail_closed(self) -> None:
        src = (
            "// SPDX-License-Identifier: Apache-2.0\n"
            "// CapStudio " + "v2 prototype\n"
            "pub fn broken() { todo!(); }\n"
            "fn fake_green() { assert!(true); }\n"
        )
        errors = self._run_check_file("crates/capstudio-api/src/wave_1.rs", src)
        self.assertTrue(any("[NAMING]" in e for e in errors))
        self.assertTrue(any("[BRAND]" in e for e in errors))
        self.assertTrue(any("[STUB]" in e for e in errors))
        self.assertTrue(any("[HOLLOW_TEST]" in e for e in errors))

    def test_naming_ratchet_blocks_new_roadmap_files_and_allows_legit_and_grandfathered(self) -> None:
        clean_src = "// SPDX-License-Identifier: Apache-2.0\npub fn ok() -> i32 { 1 }\n"
        for bad_rel in (
            "crates/capstudio-bridge/src/ffi_m41_foo.rs",
            "crates/capstudio-bridge/src/ffi_wave4.rs",
            "apps/capstudio_app/test/v1_parity_test.dart",
            "apps/capstudio_app/lib/sprint2_panel.dart",
        ):
            errors = self._run_check_file(bad_rel, clean_src, naming_ratchet=set())
            self.assertTrue(any("[NAMING]" in e for e in errors), f"expected [NAMING] for {bad_rel}")

        # Legitimate domain filename on NAMING_ALLOWLIST must pass.
        self.assertEqual(
            self._run_check_file("crates/capstudio-audio/src/phase_vocoder_stretch.rs", clean_src, naming_ratchet=set()),
            [],
        )

        # Frozen legacy debt entry is tolerated only while listed in the ratchet.
        legacy_rel = "crates/capstudio-bridge/src/ffi_m17_pro.rs"
        self.assertEqual(
            self._run_check_file(legacy_rel, clean_src, naming_ratchet={legacy_rel}),
            [],
        )

    def test_hardcoded_os_path_and_layer_violation_fail_closed(self) -> None:
        src = (
            "// SPDX-License-Identifier: Apache-2.0\n"
            "use wgpu::Device;\n"
            'pub const BAD: &str = "/home/alice/project";\n'
        )
        errors = self._run_check_file("crates/capstudio-api/src/leak.rs", src)
        self.assertTrue(any("[PORTABILITY]" in e for e in errors))
        self.assertTrue(any("[LAYER]" in e for e in errors))

    def test_tool_script_checks_spdx_and_hardcoded_paths(self) -> None:
        good_sh = "#!/usr/bin/env bash\n# SPDX-License-Identifier: Apache-2.0\necho ok\n"
        self.assertEqual(self._run_check_tool("tools/clean.sh", good_sh), [])

        bad_sh = '#!/usr/bin/env bash\ncd "/home/alice/repo"\n'
        errors = self._run_check_tool("tools/leaky.sh", bad_sh)
        self.assertTrue(any("[HEADER]" in e for e in errors))
        self.assertTrue(any("[PORTABILITY]" in e for e in errors))

    def test_cargo_manifest_blocks_gpl_crates_and_openh264_source(self) -> None:
        bad_toml = (
            "[dependencies]\n"
            'ffmpeg-next = "7.0"\n'
            'espeak-ng = "0.1"\n'
            'openh264 = { version = "0.9", features = ["source"] }\n'
        )
        errors = self._run_check_cargo("crates/capstudio-container/Cargo.toml", bad_toml)
        self.assertEqual(len(errors), 3)
        self.assertTrue(all("[ZERO-GPL]" in e for e in errors))

    def test_header_ratchet_enforces_rich_header_on_new_files_and_shrinks_monotonically(self) -> None:
        minimal_src = "// SPDX-License-Identifier: Apache-2.0\npub fn ok() -> i32 { 1 }\n"
        rich_src = (
            "// SPDX-License-Identifier: Apache-2.0\n"
            "// Copyright (c) 2026 CapStudio Contributors\n"
            "// Module:     crates/capstudio-api/src/clean.rs\n"
            "// Purpose:    Sample clean module.\n"
            "// Invariants: Zero panics.\n"
            "pub fn ok() -> i32 { 1 }\n"
        )
        # New file without rich header must fail when header_ratchet is active.
        errors = self._run_check_file("crates/capstudio-api/src/new_file.rs", minimal_src, header_ratchet=set())
        self.assertTrue(any("[HEADER-META]" in e for e in errors))

        # New file with full 9-line header must pass.
        self.assertEqual(
            self._run_check_file("crates/capstudio-api/src/clean.rs", rich_src, header_ratchet=set()),
            [],
        )

        # Legacy ratcheted file is tolerated while still minimal, and flagged once upgraded.
        legacy = "crates/capstudio-api/src/legacy.rs"
        self.assertEqual(self._run_check_file(legacy, minimal_src, header_ratchet={legacy}), [])
        shrink_errors = self._run_check_file(legacy, rich_src, header_ratchet={legacy})
        self.assertTrue(any("[HEADER-RATCHET]" in e for e in shrink_errors))

    def test_live_repository_passes_arch_guard(self) -> None:
        self.assertEqual(self.guard.main(), 0)


if __name__ == "__main__":
    unittest.main()
