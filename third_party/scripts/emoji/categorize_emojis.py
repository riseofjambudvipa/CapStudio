#!/usr/bin/env python3
# Copyright (c) 2026 CapStudio Contributors
# Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
# See LICENSE in the repository root for details.
"""
CapStudio Emoji Categorization Utility
======================================
Analyzes emoji image assets across all packs and categorizes them into standard
Unicode categories using emoji_base.json ground truth.

Usage:
    python categorize_emojis.py [--pack PACK_NAME] [--execute] [--base-json PATH]
"""

import argparse
import json
import os
import shutil
import sys
from collections import defaultdict

def parse_args():
    parser = argparse.ArgumentParser(
        description="Analyze and optionally categorize CapStudio emoji pack assets into category folders.",
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    parser.add_argument(
        "--pack",
        choices=["all", "googleAnimated", "googleNonAnimated", "microsoftAnimated", "microsoftNonAnimated", "openmoji"],
        default="all",
        help="Specify which emoji pack to process (default: all)",
    )
    parser.add_argument(
        "--execute",
        action="store_true",
        default=False,
        help="Physically move flat files into category subdirectories (default: False / simulate only)",
    )
    parser.add_argument(
        "--base-json",
        type=str,
        default=None,
        help="Custom path to emoji_base.json (default: auto-resolved relative to repo root)",
    )
    parser.add_argument(
        "--emojis-dir",
        type=str,
        default=None,
        help="Custom path to assets/emojis directory (default: auto-resolved relative to repo root)",
    )
    return parser.parse_args()

def main():
    if hasattr(sys.stdout, 'reconfigure'):
        sys.stdout.reconfigure(encoding='utf-8', errors='replace')
    if hasattr(sys.stderr, 'reconfigure'):
        sys.stderr.reconfigure(encoding='utf-8', errors='replace')

    args = parse_args()

    script_dir = os.path.dirname(os.path.abspath(__file__))
    project_root = os.path.abspath(os.path.join(script_dir, "..", "..", ".."))
    base_dir = args.emojis_dir or os.path.join(project_root, "assets", "emojis")
    base_json_path = args.base_json or os.path.join(base_dir, "emoji_base.json")
    
    if not os.path.exists(base_json_path):
        print(f"Error: Could not find emoji_base.json at {base_json_path}", file=sys.stderr)
        sys.exit(1)
        
    try:
        with open(base_json_path, 'r', encoding='utf-8') as f:
            emojis = json.load(f)
    except Exception as e:
        print(f"Error: Failed to read {base_json_path}: {e}", file=sys.stderr)
        sys.exit(1)
        
    print(f"Loaded {len(emojis)} emojis from database.")
    
    file_to_cat = {}
    for e in emojis:
        cat = e.get("cat", "Other")
        unicode_val = e.get("u", "")
        file_to_cat[f"{unicode_val}.png"] = cat
        file_to_cat[f"{unicode_val}.gif"] = cat
        file_to_cat[f"{unicode_val}.webp"] = cat
        
        for pack_id, filename in e.get("pk", {}).items():
            if filename:
                clean_fn = os.path.basename(filename).lower()
                file_to_cat[clean_fn] = cat
            
    all_packs = {
        'googleAnimated': {
            'dir': os.path.join(base_dir, 'google_noto_emojis_animated_pack', '512x512'),
            'ext': '.gif'
        },
        'googleNonAnimated': {
            'dir': os.path.join(base_dir, 'google_noto_emojis_non_animated_pack', '512x512'),
            'ext': '.png'
        },
        'microsoftAnimated': {
            'dir': os.path.join(base_dir, 'microsoft_fluentui_emoji_animated_pack', '256x256'),
            'ext': '.png'
        },
        'microsoftNonAnimated': {
            'dir': os.path.join(base_dir, 'microsoft_fluentui_emoji_non_animated_pack', '256x256'),
            'ext': '.png'
        },
        'openmoji': {
            'dir': os.path.join(base_dir, 'openmoji_non_animated_pack', '618x618'),
            'ext': '.png'
        }
    }
    
    selected_packs = (
        all_packs if args.pack == "all"
        else {args.pack: all_packs[args.pack]}
    )
    
    mode_label = "PHYSICAL REORGANIZATION" if args.execute else "SIMULATION"
    print(f"\n--- Running Categorization ({mode_label}) ---")
    
    for pack_id, info in selected_packs.items():
        pack_dir = info['dir']
        if not os.path.exists(pack_dir):
            print(f"Directory not found for pack {pack_id}: {pack_dir}")
            continue
            
        print(f"\nProcessing Pack: {pack_id}")
        files = [f for f in os.listdir(pack_dir) if os.path.isfile(os.path.join(pack_dir, f))]
        print(f"  Found {len(files)} flat files.")
        
        cat_counts = defaultdict(int)
        unmapped = []
        
        for f in files:
            if f.lower() in ('license.md', 'readme.md'):
                continue
                
            clean_f = f.lower()
            cat = file_to_cat.get(clean_f)
            
            if not cat:
                name_without_ext = os.path.splitext(clean_f)[0]
                cat = file_to_cat.get(f"{name_without_ext}.png") or file_to_cat.get(f"{name_without_ext}.gif")
                if not cat and name_without_ext.endswith('-fe0f'):
                    clean_name = name_without_ext.replace('-fe0f', '')
                    cat = file_to_cat.get(f"{clean_name}.png") or file_to_cat.get(f"{clean_name}.gif")
                    
            if cat:
                cat_counts[cat] += 1
                if args.execute:
                    cat_dir = os.path.join(pack_dir, cat)
                    os.makedirs(cat_dir, exist_ok=True)
                    src = os.path.join(pack_dir, f)
                    dst = os.path.join(cat_dir, f)
                    try:
                        shutil.move(src, dst)
                    except Exception as err:
                        print(f"  Error moving {f} to {cat_dir}: {err}", file=sys.stderr)
            else:
                unmapped.append(f)
                
        print("  Categorization distribution:")
        for cat, count in sorted(cat_counts.items()):
            print(f"    - {cat}: {count} files")
        print(f"  Unmapped files: {len(unmapped)}")
        if unmapped[:5]:
            print(f"    Examples: {unmapped[:5]}")
            
    if args.execute:
        print("\nReorganization complete! Files successfully moved to category subdirectories.")
    else:
        print("\n[Simulation] Run with '--execute' to perform physical moves.")

if __name__ == "__main__":
    main()
