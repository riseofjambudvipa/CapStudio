#!/usr/bin/env python3
# Copyright (c) 2026 CapStudio Contributors
# Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
# See LICENSE in the repository root for details.
"""
CapStudio Digit Emoji Inspector
===============================
Inspects ASCII and numeric keycap emoji files (0030-0039) to determine
Unicode variation selector mapping and canonical category placement.

Usage:
    python inspect_digit_files.py [--base-json PATH] [--objects-dir PATH]
"""

import argparse
import json
import os
import sys

def parse_args():
    script_dir = os.path.dirname(os.path.abspath(__file__))
    project_root = os.path.abspath(os.path.join(script_dir, "..", "..", ".."))
    default_base_dir = os.path.join(project_root, "assets", "emojis")
    default_base_json = os.path.join(default_base_dir, "emoji_base.json")
    default_objects_dir = os.path.join(default_base_dir, "google_noto_emojis_non_animated_pack", "512x512", "Objects")

    parser = argparse.ArgumentParser(
        description="Inspect ASCII digit and keycap emoji mappings.",
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    parser.add_argument(
        "--base-json",
        type=str,
        default=default_base_json,
        help=f"Path to emoji_base.json (default: {default_base_json})",
    )
    parser.add_argument(
        "--objects-dir",
        type=str,
        default=default_objects_dir,
        help=f"Path to Objects directory (default: {default_objects_dir})",
    )
    return parser.parse_args()

def main():
    if hasattr(sys.stdout, 'reconfigure'):
        sys.stdout.reconfigure(encoding='utf-8', errors='replace')
    if hasattr(sys.stderr, 'reconfigure'):
        sys.stderr.reconfigure(encoding='utf-8', errors='replace')

    args = parse_args()

    if not os.path.isfile(args.base_json):
        print(f"Error: emoji_base.json not found at: {args.base_json}", file=sys.stderr)
        sys.exit(1)

    try:
        with open(args.base_json, "r", encoding="utf-8") as f:
            emojis = json.load(f)
    except Exception as e:
        print(f"Error: Failed to read {args.base_json}: {e}", file=sys.stderr)
        sys.exit(1)

    print("=== DB entries whose unicode starts with 003x (digits 0-9) ===")
    count = 0
    for e in emojis:
        u = e.get("u", "")
        if u.startswith("003"):
            print(f"  unicode={u:<18} cat={e.get('cat', 'Other'):<20} name={e.get('n', '')}")
            count += 1
    print(f"Total entries found: {count}\n")

    print("=== Unicode explanation of 0030-0039 ===")
    for code in range(0x0030, 0x003A):
        char = chr(code)
        print(f"  U+{code:04X}  ->  '{char}'  (plain ASCII digit {char})")
    print()

    print("=== Keycap emoji in DB that use these digits ===")
    keycaps = 0
    for e in emojis:
        u = e.get("u", "")
        if "-fe0f-20e3" in u or "-20e3" in u:
            print(f"  unicode={u:<18} cat={e.get('cat', 'Other'):<20} name={e.get('n', '')}")
            keycaps += 1
    print(f"Total keycaps found: {keycaps}\n")

    print(f"=== Files in Objects/ ({args.objects_dir}) ===")
    if os.path.isdir(args.objects_dir):
        unknowns = [f for f in sorted(os.listdir(args.objects_dir)) if f.startswith("003")]
        if unknowns:
            for f in unknowns:
                print(f"  {f}")
        else:
            print("  No digit files starting with 003 found in directory.")
    else:
        print(f"  Directory does not exist: {args.objects_dir}")

if __name__ == "__main__":
    main()
