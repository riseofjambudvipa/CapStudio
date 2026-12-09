#!/usr/bin/env python3
# Copyright (c) 2026 CapStudio Contributors
# Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
# See LICENSE in the repository root for details.
"""
CapStudio Emoji Index Generator
===============================
Generates index.json, search_index.json, and per-unicode individual data files
from emoji_base.json master metadata.

Usage:
    python generate_emoji_index.py [--emojis-dir PATH] [--output-dir PATH]
"""

import argparse
import json
import os
import re
import sys

def parse_args():
    script_dir = os.path.dirname(os.path.abspath(__file__))
    project_root = os.path.abspath(os.path.join(script_dir, "..", "..", "..", ".."))
    default_emojis_dir = os.path.join(project_root, "assets", "emojis")

    parser = argparse.ArgumentParser(
        description="Generate index.json, search_index.json, and individual unicode JSONs.",
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    parser.add_argument(
        "--emojis-dir",
        type=str,
        default=default_emojis_dir,
        help=f"Path to assets/emojis directory (default: {default_emojis_dir})",
    )
    parser.add_argument(
        "--output-dir",
        type=str,
        default=None,
        help="Custom output directory (default: same as --emojis-dir)",
    )
    parser.add_argument(
        "--base-json",
        type=str,
        default=None,
        help="Custom path to emoji_base.json",
    )
    return parser.parse_args()

def main():
    if hasattr(sys.stdout, 'reconfigure'):
        sys.stdout.reconfigure(encoding='utf-8', errors='replace')
    if hasattr(sys.stderr, 'reconfigure'):
        sys.stderr.reconfigure(encoding='utf-8', errors='replace')

    args = parse_args()

    output_dir = args.output_dir or args.emojis_dir
    emoji_base_path = args.base_json or os.path.join(args.emojis_dir, "emoji_base.json")
    metadata_path = os.path.join(args.emojis_dir, "metadata.json")
    data_dir = os.path.join(output_dir, "data")

    os.makedirs(data_dir, exist_ok=True)

    master_file = emoji_base_path if os.path.exists(emoji_base_path) else metadata_path
    if not os.path.exists(master_file):
        print(f"Error: Neither {emoji_base_path} nor {metadata_path} was found.", file=sys.stderr)
        sys.exit(1)

    print(f"Loading {master_file}...")
    try:
        with open(master_file, 'r', encoding='utf-8') as f:
            data = json.load(f)
    except Exception as e:
        print(f"Error: Failed to read {master_file}: {e}", file=sys.stderr)
        sys.exit(1)

    if isinstance(data, list):
        emojis = data
    elif isinstance(data, dict):
        emojis = data.get('emojis', [])
    else:
        print(f"Error: Unexpected JSON structure in {master_file}", file=sys.stderr)
        sys.exit(1)

    print(f"Loaded {len(emojis)} emojis. Generating indices...")

    index_emojis = []
    search_index = {}

    for e in emojis:
        unicode_val = e.get('u') or e.get('unicode', '')
        glyph = e.get('g') or e.get('glyph', '')
        category = e.get('cat') or e.get('group', 'Other')
        shortcodes = e.get('sc') or e.get('keywords', [])
        name = e.get('name') or (shortcodes[0].strip(':').replace('_', ' ') if shortcodes else unicode_val)

        if not unicode_val:
            continue

        index_emojis.append({
            'unicode': unicode_val,
            'glyph': glyph,
            'name': name,
            'group': category
        })

        for sc in shortcodes:
            clean_sc = sc.strip(':').lower().replace('_', ' ')
            for part in clean_sc.split():
                if len(part) > 1:
                    search_index.setdefault(part, []).append(unicode_val)

        name_words = re.split(r'[\s\-,\(\)\:\/]+', name.lower())
        for word in name_words:
            word_clean = word.strip()
            if len(word_clean) > 1:
                search_index.setdefault(word_clean, []).append(unicode_val)

        detail_path = os.path.join(data_dir, f"{unicode_val}.json")
        try:
            with open(detail_path, "w", encoding="utf-8") as f:
                json.dump(e, f, separators=(',', ':'), ensure_ascii=False)
        except Exception as err:
            print(f"Error writing {detail_path}: {err}", file=sys.stderr)

    index_data = {
        'version': '2.0',
        'emojis': index_emojis
    }

    index_path = os.path.join(output_dir, "index.json")
    try:
        with open(index_path, "w", encoding="utf-8") as f:
            json.dump(index_data, f, separators=(',', ':'), ensure_ascii=False)
        print(f"Generated {index_path} ({os.path.getsize(index_path) / 1024:.2f} KB)")
    except Exception as err:
        print(f"Error writing {index_path}: {err}", file=sys.stderr)
        sys.exit(1)

    for kw in search_index:
        search_index[kw] = sorted(list(set(search_index[kw])))

    search_index_path = os.path.join(output_dir, "search_index.json")
    try:
        with open(search_index_path, "w", encoding="utf-8") as f:
            json.dump(search_index, f, separators=(',', ':'), ensure_ascii=False)
        print(f"Generated {search_index_path} ({os.path.getsize(search_index_path) / 1024:.2f} KB)")
    except Exception as err:
        print(f"Error writing {search_index_path}: {err}", file=sys.stderr)
        sys.exit(1)

    print("Emoji index files generated successfully.")

if __name__ == "__main__":
    main()
