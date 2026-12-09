#!/usr/bin/env python3
# Copyright (c) 2026 CapStudio Contributors
# Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
# See LICENSE in the repository root for details.
"""
CapStudio Emoji Category Accuracy Verifier
==========================================
Reads emoji_base.json (ground truth), then scans every file that was
physically moved into category subdirectories. Reports:
  - Files in the WRONG category folder
  - Files that exist on disk but are MISSING from the database
  - Category statistics and file counts

Usage:
    python verify_emoji_categories.py [--pack PACK_NAME] [--quiet] [--json]
"""

import argparse
import json
import os
import sys

CATEGORIES = {
    "Smileys & Emotion",
    "People & Body",
    "Animals & Nature",
    "Food & Drink",
    "Travel & Places",
    "Activities",
    "Objects",
    "Symbols",
    "Flags",
}

def parse_args():
    script_dir = os.path.dirname(os.path.abspath(__file__))
    project_root = os.path.abspath(os.path.join(script_dir, "..", "..", ".."))
    default_base_dir = os.path.join(project_root, "assets", "emojis")
    default_base_json = os.path.join(default_base_dir, "emoji_base.json")

    parser = argparse.ArgumentParser(
        description="Verify accuracy of emoji categorization against emoji_base.json.",
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    parser.add_argument(
        "--pack",
        choices=["all", "googleAnimated", "googleNonAnimated", "microsoftAnimated", "microsoftNonAnimated", "openmoji"],
        default="all",
        help="Specify which pack to verify (default: all)",
    )
    parser.add_argument(
        "--quiet",
        action="store_true",
        default=False,
        help="Quiet mode: suppress per-category output and only show pack/grand summaries",
    )
    parser.add_argument(
        "--json",
        action="store_true",
        default=False,
        help="Output verification metrics as formatted JSON (for CI/CD tooling)",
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

def build_ground_truth(base_json_path):
    if not os.path.isfile(base_json_path):
        print(f"Error: emoji_base.json ground truth file not found: {base_json_path}", file=sys.stderr)
        sys.exit(1)

    try:
        with open(base_json_path, "r", encoding="utf-8") as f:
            emojis = json.load(f)
    except Exception as e:
        print(f"Error: Failed to parse ground truth {base_json_path}: {e}", file=sys.stderr)
        sys.exit(1)

    truth = {}
    for e in emojis:
        cat = e.get("cat", "Objects")
        unicode_val = e.get("u", "")

        for ext in (".png", ".gif", ".webp"):
            truth[f"{unicode_val}{ext}"] = cat
            stripped = unicode_val
            for suffix in ("-fe0f-20e3", "-fe0f", "-20e3"):
                stripped = stripped.replace(suffix, "")
            if stripped != unicode_val:
                truth[f"{stripped}{ext}"] = cat

        for _pk, fname in e.get("pk", {}).items():
            if fname:
                truth[os.path.basename(fname).lower()] = cat

    return truth

def scan_pack(pack_dir):
    result = {}
    if not os.path.isdir(pack_dir):
        return result

    for entry in os.scandir(pack_dir):
        if entry.is_dir() and entry.name in CATEGORIES:
            files = [
                f.name for f in os.scandir(entry.path)
                if f.is_file()
            ]
            result[entry.name] = files
    return result

def verify(args):
    truth = build_ground_truth(args.base_json)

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

    report = {
        "groundTruthCount": len(truth),
        "packs": {},
        "grandTotal": 0,
        "grandMismatches": 0,
        "grandUnknown": 0,
        "accuracy": 100.0,
    }

    if not args.json and not args.quiet:
        print(f"Ground-truth loaded: {len(truth)} filename->category mappings\n")

    for pack_id, pack_dir in selected_packs.items():
        if not args.json and not args.quiet:
            print("=" * 60)
            print(f"  PACK: {pack_id}")
            print(f"  DIR : {pack_dir}")
            print("=" * 60)

        if not os.path.isdir(pack_dir):
            if not args.json and not args.quiet:
                print("  [SKIP] Directory not found.\n")
            report["packs"][pack_id] = {"status": "NOT_FOUND"}
            continue

        pack_data = scan_pack(pack_dir)
        if not pack_data:
            if not args.json and not args.quiet:
                print("  [EMPTY] No category subdirectories found.\n")
            report["packs"][pack_id] = {"status": "EMPTY"}
            continue

        pack_total = 0
        pack_mismatches = 0
        pack_unknown = 0
        mismatch_list = []
        unknown_list = []
        cat_stats = {}

        for actual_cat, files in sorted(pack_data.items()):
            cat_wrong = 0
            cat_unknown = 0

            for fname in files:
                key = fname.lower()
                pack_total += 1

                expected_cat = truth.get(key)
                if expected_cat is None:
                    stem, ext = os.path.splitext(key)
                    for suffix in ("-fe0f-20e3", "-fe0f", "-20e3"):
                        alt = stem.replace(suffix, "") + ext
                        expected_cat = truth.get(alt)
                        if expected_cat:
                            break

                if expected_cat is None:
                    cat_unknown += 1
                    pack_unknown += 1
                    unknown_list.append(f"{actual_cat}/{fname}")
                elif expected_cat.lower() != actual_cat.lower():
                    cat_wrong += 1
                    pack_mismatches += 1
                    mismatch_list.append({
                        "file": fname,
                        "actual": actual_cat,
                        "expected": expected_cat,
                    })

            cat_stats[actual_cat] = {
                "total": len(files),
                "wrong": cat_wrong,
                "unknown": cat_unknown,
            }

            if not args.json and not args.quiet:
                status = "OK" if cat_wrong == 0 and cat_unknown == 0 else "ISSUES"
                print(f"  [{status}] {actual_cat:<25}  {len(files):>4} files"
                      f"  |  wrong: {cat_wrong}  unknown: {cat_unknown}")

        report["packs"][pack_id] = {
            "total": pack_total,
            "mismatches": pack_mismatches,
            "unknown": pack_unknown,
            "categories": cat_stats,
            "mismatchesDetails": mismatch_list,
            "unknownDetails": unknown_list,
        }

        report["grandTotal"] += pack_total
        report["grandMismatches"] += pack_mismatches
        report["grandUnknown"] += pack_unknown

        if not args.json and not args.quiet:
            print(f"\n  PACK SUMMARY  total={pack_total}  "
                  f"mismatches={pack_mismatches}  unknown={pack_unknown}\n")

    grand_total = report["grandTotal"]
    issues = report["grandMismatches"] + report["grandUnknown"]
    accuracy = ((grand_total - issues) / grand_total * 100) if grand_total else 0.0
    report["accuracy"] = round(accuracy, 2)

    if args.json:
        print(json.dumps(report, indent=2))
    else:
        print("=" * 60)
        print("GRAND TOTAL")
        print(f"  Files checked : {grand_total}")
        print(f"  Mismatches    : {report['grandMismatches']}")
        print(f"  Unknown (not in DB) : {report['grandUnknown']}")
        print(f"  Accuracy      : {report['accuracy']:.2f}%")
        print("=" * 60)

    return report["grandMismatches"], report["grandUnknown"]

def main():
    if hasattr(sys.stdout, 'reconfigure'):
        sys.stdout.reconfigure(encoding='utf-8', errors='replace')
    if hasattr(sys.stderr, 'reconfigure'):
        sys.stderr.reconfigure(encoding='utf-8', errors='replace')

    args = parse_args()
    mismatches, unknown = verify(args)
    sys.exit(0 if (mismatches + unknown) == 0 else 1)

if __name__ == "__main__":
    main()
