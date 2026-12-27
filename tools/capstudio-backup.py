#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""
CapStudio — Cross-Platform Professional Repository Backup Utility
Module:      tools/capstudio-backup.py
Purpose:     Create clean, professionally named Git backup bundles
             (capstudio-backup-YYYYMMDD-HHMMSS.bundle) using dynamic OS paths
             with zero hardcoded user directories.
Platforms:   Windows, macOS, Linux
License:     SPDX-License-Identifier: Apache-2.0
Copyright:   2026 CapStudio Contributors
"""

from __future__ import annotations

import argparse
import datetime as dt
import os
import pathlib
import subprocess
import sys
import tempfile


def repo_root() -> pathlib.Path:
    return pathlib.Path(__file__).resolve().parent.parent


def default_backup_dir() -> pathlib.Path:
    env_dir = os.environ.get("CAPSTUDIO_BACKUP_DIR")
    if env_dir:
        return pathlib.Path(env_dir).expanduser().resolve()
    return pathlib.Path(tempfile.gettempdir()) / "capstudio-backups"


def create_backup(out_dir: pathlib.Path) -> pathlib.Path:
    out_dir.mkdir(parents=True, exist_ok=True)
    stamp = dt.datetime.now(dt.timezone.utc).strftime("%Y%m%d-%H%M%S")
    bundle_path = out_dir / f"capstudio-backup-{stamp}.bundle"
    subprocess.run(
        ["git", "bundle", "create", str(bundle_path), "--all"],
        cwd=str(repo_root()),
        check=True,
    )
    return bundle_path


def main() -> int:
    parser = argparse.ArgumentParser(description="Create a portable CapStudio Git backup bundle.")
    parser.add_argument("--out-dir", type=pathlib.Path, default=default_backup_dir())
    args = parser.parse_args()

    bundle = create_backup(args.out_dir)
    size_kb = bundle.stat().st_size / 1024.0
    print(f"Backup created: {bundle} ({size_kb:.1f} KiB)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
