#!/usr/bin/env python3
# Copyright (c) 2026 CapStudio Contributors
# Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
# See LICENSE in the repository root for details.
"""
CapStudio Emoji JSON Pretty Printer & Formatter
===============================================
Normalizes formatting, indents, and validates emoji metadata JSON files
including emoji_base.json and localized language files (assets/emojis/langs/*.json).

Usage:
    python pretty_print_emoji_files.py [--emojis-dir PATH] [--base-only] [--langs-only] [--file PATH]
"""

import argparse
import json
import os
import sys

def parse_args():
    script_dir = os.path.dirname(os.path.abspath(__file__))
    project_root = os.path.abspath(os.path.join(script_dir, "..", "..", "..", ".."))
    default_base_dir = os.path.join(project_root, "assets", "emojis")

    parser = argparse.ArgumentParser(
        description="Format and pretty-print emoji metadata JSON files.",
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    parser.add_argument(
        "--emojis-dir",
        type=str,
        default=default_base_dir,
        help=f"Directory containing emoji_base.json and langs/ (default: {default_base_dir})",
    )
    parser.add_argument(
        "--file",
        type=str,
        default=None,
        help="Format a specific JSON file instead of the whole suite",
    )
    parser.add_argument(
        "--base-only",
        action="store_true",
        default=False,
        help="Format only emoji_base.json",
    )
    parser.add_argument(
        "--langs-only",
        action="store_true",
        default=False,
        help="Format only language catalog files in langs/",
    )
    return parser.parse_args()

def pretty_print_file(file_path):
    if not os.path.isfile(file_path):
        print(f"Error: Target file not found: {file_path}", file=sys.stderr)
        return False
    try:
        with open(file_path, "r", encoding="utf-8") as f:
            data = json.load(f)
        with open(file_path, "w", encoding="utf-8") as f:
            json.dump(data, f, ensure_ascii=False, indent=2)
            f.write("\n")
        return True
    except Exception as e:
        print(f"Error formatting {file_path}: {e}", file=sys.stderr)
        return False

def main():
    if hasattr(sys.stdout, 'reconfigure'):
        sys.stdout.reconfigure(encoding='utf-8', errors='replace')
    if hasattr(sys.stderr, 'reconfigure'):
        sys.stderr.reconfigure(encoding='utf-8', errors='replace')

    args = parse_args()
    print("=== Starting Pretty Printing of Emoji JSON Files ===")

    success_count = 0
    fail_count = 0

    if args.file:
        print(f"Formatting single file: {args.file}")
        if pretty_print_file(args.file):
            print(f"Successfully formatted: {args.file}")
            sys.exit(0)
        else:
            sys.exit(1)

    base_dir = args.emojis_dir
    emoji_base_path = os.path.join(base_dir, "emoji_base.json")
    langs_dir = os.path.join(base_dir, "langs")

    # 1. emoji_base.json
    if not args.langs_only:
        if os.path.isfile(emoji_base_path):
            print(f"Pretty printing {emoji_base_path}...")
            if pretty_print_file(emoji_base_path):
                print("  [OK] emoji_base.json formatted successfully.")
                success_count += 1
            else:
                fail_count += 1
        else:
            print(f"Warning: File not found: {emoji_base_path}", file=sys.stderr)
            fail_count += 1

    # 2. langs/*.json
    if not args.base_only:
        if os.path.isdir(langs_dir):
            files = [f for f in sorted(os.listdir(langs_dir)) if f.endswith(".json")]
            print(f"Found {len(files)} JSON files in {langs_dir}...")
            for i, fname in enumerate(files):
                fpath = os.path.join(langs_dir, fname)
                if pretty_print_file(fpath):
                    success_count += 1
                else:
                    fail_count += 1
                if (i + 1) % 5 == 0 or (i + 1) == len(files):
                    print(f"  [{i+1}/{len(files)}] processed...")
            print("Successfully processed langs/ folder!")
        else:
            print(f"Warning: Directory not found: {langs_dir}", file=sys.stderr)
            fail_count += 1

    print(f"\n=== Summary: {success_count} formatted, {fail_count} failed ===")
    if fail_count > 0:
        sys.exit(1)

if __name__ == "__main__":
    main()
