#!/usr/bin/env python3
# Copyright (c) 2026 CapStudio Contributors
# Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
# See LICENSE in the repository root for details.
"""
CapStudio Emoji Packs Analyzer
Inspects assets/emojis/emoji_base.json and compares registered entries against disk assets.
"""

import json
import os
import sys
from pathlib import Path
from collections import defaultdict

def main():
    if "-h" in sys.argv or "--help" in sys.argv:
        print("Usage: python third_party/scripts/emoji/analyze_packs.py")
        print("Audits assets/emojis/emoji_base.json and compares registered entries against disk assets.")
        sys.exit(0)
    script_dir = Path(__file__).resolve().parent
    current = script_dir
    project_root = None
    while current != current.parent:
        if (current / "pubspec.yaml").is_file():
            project_root = current
            break
        current = current.parent
    if not project_root:
        project_root = script_dir.parents[2]
    base_dir = project_root / "assets" / "emojis"
    base_json = base_dir / "emoji_base.json"
    
    if not base_json.is_file():
        print(f"ERROR: emoji_base.json not found at {base_json}", file=sys.stderr)
        sys.exit(1)
        
    with open(base_json, 'r', encoding='utf-8') as f:
        emojis = json.load(f)
        
    if not isinstance(emojis, list):
        print("ERROR: Expected a JSON array of emoji definitions in emoji_base.json", file=sys.stderr)
        sys.exit(1)
        
    pack_ids = [
        'googleAnimated',
        'googleNonAnimated',
        'microsoftAnimated',
        'microsoftNonAnimated',
        'openmoji'
    ]
    
    # 1. Count files per pack
    pack_counts = defaultdict(int)
    total_files = 0
    for e in emojis:
        pk = e.get('pk', {})
        for pid in pk:
            pack_counts[pid] += 1
            total_files += 1
            
    print("========================================")
    print("       CapStudio Emoji Pack Coverage    ")
    print("========================================")
    for pid in pack_ids:
        print(f"  {pid:25}: {pack_counts[pid]} emojis")
    print(f"  Total pack mappings      : {total_files}")
    print(f"  Unique registered emojis : {len(emojis)}")
    
    # 2. Number of packs each emoji appears in
    print("\n=== EMOJIS BY NUMBER OF PACKS ===")
    by_count = defaultdict(int)
    for e in emojis:
        n = len(e.get('pk', {}))
        by_count[n] += 1
    for n in sorted(by_count):
        print(f"  In {n} packs: {by_count[n]} emojis")
        
    # 3. Categories
    print("\n=== CATEGORIES ===")
    cats = defaultdict(int)
    for e in emojis:
        cat = e.get('cat', 'Uncategorized')
        cats[cat] += 1
    for c, count in sorted(cats.items(), key=lambda x: -x[1]):
        print(f"  {c:20}: {count}")
        
    # 4. Scan actual directories on disk
    print("\n=== ACTUAL PACK DIRECTORY SCAN ===")
    pack_dirs = {
        'googleAnimated': base_dir / 'google_noto_emojis_animated_pack',
        'googleNonAnimated': base_dir / 'google_noto_emojis_non_animated_pack',
        'microsoftAnimated': base_dir / 'microsoft_fluentui_emoji_animated_pack',
        'microsoftNonAnimated': base_dir / 'microsoft_fluentui_emoji_non_animated_pack',
        'openmoji': base_dir / 'openmoji_non_animated_pack',
    }
    
    for pid, pdir in pack_dirs.items():
        if pdir.is_dir():
            disk_files = set()
            for root, _, files in os.walk(pdir):
                for f in files:
                    if f.lower().endswith(('.png', '.webp', '.gif', '.apng')):
                        rel = os.path.relpath(os.path.join(root, f), pdir).replace('\\', '/')
                        disk_files.add(rel)
                        disk_files.add(f)
                        
            meta_files = [e['pk'][pid] for e in emojis if pid in e.get('pk', {})]
            
            missing_on_disk = [m for m in meta_files if m not in disk_files and os.path.basename(m) not in disk_files]
            
            print(f"\n  {pid}:")
            print(f"    In emoji_base.json      : {len(meta_files)} entries")
            print(f"    Missing from disk       : {len(missing_on_disk)}")
            if missing_on_disk and len(missing_on_disk) <= 5:
                print(f"      Missing samples       : {missing_on_disk[:5]}")
        else:
            print(f"  {pid:25}: directory not found at {pdir}")

if __name__ == '__main__':
    main()
