#!/usr/bin/env python3
# Copyright (c) 2026 CapStudio Contributors
# Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
# See LICENSE in the repository root for details.
"""
CapStudio Emoji Pack Physical Reorganizer
=========================================
Moves all emoji image files from flat pack directory structures into
9 Unicode-standard category subdirectories within each pack folder.

Safety Notice:
    By default, this script runs in DRY-RUN mode and will NOT move any files.
    Pass '--execute' to perform the actual physical file reorganizations.

Usage:
    python reorganize_emoji_packs.py [--pack PACK_NAME] [--execute]
"""

import argparse
import json
import os
import shutil
import sys

def parse_args():
    script_dir = os.path.dirname(os.path.abspath(__file__))
    project_root = os.path.abspath(os.path.join(script_dir, "..", "..", ".."))
    default_base_dir = os.path.join(project_root, "assets", "emojis")
    default_base_json = os.path.join(default_base_dir, "emoji_base.json")

    parser = argparse.ArgumentParser(
        description="Reorganize flat emoji pack directories into 9 Unicode category folders.",
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    parser.add_argument(
        "--pack",
        choices=["all", "googleAnimated", "googleNonAnimated", "microsoftAnimated", "microsoftNonAnimated", "openmoji"],
        default="all",
        help="Target emoji pack to reorganize (default: all)",
    )
    parser.add_argument(
        "--execute",
        action="store_true",
        default=False,
        help="Perform actual file moves on disk (default is dry-run mode)",
    )
    parser.add_argument(
        "--dry-run",
        action="store_true",
        default=True,
        help="Simulate file moves without altering disk files (default: enabled)",
    )
    parser.add_argument(
        "--base-json",
        type=str,
        default=default_base_json,
        help=f"Path to emoji_base.json (default: {default_base_json})",
    )
    parser.add_argument(
        "--emojis-dir",
        type=str,
        default=default_base_dir,
        help=f"Path to assets/emojis directory (default: {default_base_dir})",
    )
    return parser.parse_args()

CATEGORIES = [
    "Smileys & Emotion",
    "People & Body",
    "Animals & Nature",
    "Food & Drink",
    "Travel & Places",
    "Activities",
    "Objects",
    "Symbols",
    "Flags",
]

SKIP_FILES = {".md", ".txt", ".json", ".xml"}

def load_file_to_category_map(base_json_path):
    """Build a dict mapping lowercase filename -> category name."""
    if not os.path.isfile(base_json_path):
        print(f"Error: emoji_base.json not found at: {base_json_path}", file=sys.stderr)
        sys.exit(1)

    try:
        with open(base_json_path, "r", encoding="utf-8") as f:
            emojis = json.load(f)
    except Exception as e:
        print(f"Error: Failed to read {base_json_path}: {e}", file=sys.stderr)
        sys.exit(1)

    mapping = {}
    for e in emojis:
        cat = e.get("cat", "Objects")
        unicode_val = e.get("u", "")

        for ext in (".png", ".gif", ".webp"):
            mapping[f"{unicode_val}{ext}"] = cat
            cleaned = unicode_val.replace("-fe0f", "")
            if cleaned != unicode_val:
                mapping[f"{cleaned}{ext}"] = cat

        for _pack_id, filename in e.get("pk", {}).items():
            if filename:
                base = os.path.basename(filename).lower()
                mapping[base] = cat

    return mapping

def reorganize(packs, base_json_path, dry_run=True):
    file_to_cat = load_file_to_category_map(base_json_path)

    total_moved = 0
    total_skipped = 0
    total_unmapped = 0

    mode_str = "[DRY-RUN]" if dry_run else "[EXECUTE]"
    print(f"\n{mode_str} Starting pack reorganization...")

    for pack_id, pack_dir in packs.items():
        if not os.path.isdir(pack_dir):
            print(f"  [SKIP] {pack_id}: directory not found at {pack_dir}")
            continue

        flat_files = [
            f for f in os.listdir(pack_dir)
            if os.path.isfile(os.path.join(pack_dir, f))
        ]

        if not flat_files:
            print(f"  [OK] {pack_id}: no flat files to move (already organized in category folders)")
            continue

        print(f"\n  [{pack_id}]  {len(flat_files)} flat files found")

        moved = 0
        skipped = 0
        unmapped = 0

        for filename in flat_files:
            ext = os.path.splitext(filename)[1].lower()
            if ext in SKIP_FILES:
                skipped += 1
                continue

            key = filename.lower()
            cat = file_to_cat.get(key)

            if not cat:
                name_no_ext = os.path.splitext(key)[0]
                clean = name_no_ext.replace("-fe0f", "")
                for try_ext in (".png", ".gif", ".webp"):
                    cat = file_to_cat.get(f"{clean}{try_ext}")
                    if cat:
                        break

            if not cat:
                unmapped += 1
                cat = "Objects"

            dest_dir = os.path.join(pack_dir, cat)
            src = os.path.join(pack_dir, filename)
            dst = os.path.join(dest_dir, filename)

            if dry_run:
                pass
            else:
                os.makedirs(dest_dir, exist_ok=True)
                shutil.move(src, dst)

            moved += 1

        total_moved += moved
        total_skipped += skipped
        total_unmapped += unmapped
        print(f"    Moved: {moved}  |  Skipped: {skipped}  |  Unmapped->Objects: {unmapped}")

    print(f"\n{'[DRY-RUN COMPLETE] No files were moved.' if dry_run else '[COMPLETE] All files successfully moved.'}")
    print(f"Total files processed: {total_moved} (Skipped: {total_skipped}, Defaulted to Objects: {total_unmapped})")

def main():
    if hasattr(sys.stdout, 'reconfigure'):
        sys.stdout.reconfigure(encoding='utf-8', errors='replace')
    if hasattr(sys.stderr, 'reconfigure'):
        sys.stderr.reconfigure(encoding='utf-8', errors='replace')

    args = parse_args()
    dry_run = not args.execute

    base_dir = args.emojis_dir
    all_packs = {
        "googleAnimated":       os.path.join(base_dir, "google_noto_emojis_animated_pack",          "512x512"),
        "googleNonAnimated":    os.path.join(base_dir, "google_noto_emojis_non_animated_pack",       "512x512"),
        "microsoftAnimated":    os.path.join(base_dir, "microsoft_fluentui_emoji_animated_pack",     "256x256"),
        "microsoftNonAnimated": os.path.join(base_dir, "microsoft_fluentui_emoji_non_animated_pack", "256x256"),
        "openmoji":             os.path.join(base_dir, "openmoji_non_animated_pack",                 "618x618"),
    }

    selected_packs = (
        all_packs if args.pack == "all"
        else {args.pack: all_packs[args.pack]}
    )

    print("=== CapStudio Emoji Pack Reorganizer ===")
    if dry_run:
        print("Mode: DRY-RUN (safe simulation). Pass '--execute' to perform disk moves.\n")
    else:
        print("Mode: EXECUTE (writing changes to disk).\n")

    reorganize(selected_packs, args.base_json, dry_run=dry_run)

if __name__ == "__main__":
    main()
