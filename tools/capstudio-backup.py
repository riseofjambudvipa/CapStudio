#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""
CapStudio — Cross-Platform Professional Repository Backup Utility
Module:      tools/capstudio-backup.py
Purpose:     Create and verify clean, professionally named Git backup bundles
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
    root = str(repo_root())
    subprocess.run(
        ["git", "bundle", "create", str(bundle_path), "--all"],
        cwd=root,
        check=True,
    )
    subprocess.run(
        ["git", "bundle", "verify", str(bundle_path)],
        cwd=root,
        check=True,
    )
    return bundle_path


def main() -> int:
    parser = argparse.ArgumentParser(description="Create and verify a portable CapStudio Git backup bundle.")
    parser.add_argument("--out-dir", type=pathlib.Path, default=default_backup_dir())
    args = parser.parse_args()

    bundle = create_backup(args.out_dir)
    size_mb = bundle.stat().st_size / (1024.0 * 1024.0)
    head = subprocess.check_output(
        ["git", "rev-parse", "--short", "HEAD"],
        cwd=str(repo_root()),
        text=True,
    ).strip()
    print(f"Verified backup created: {bundle} ({size_mb:.2f} MiB, HEAD {head})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
