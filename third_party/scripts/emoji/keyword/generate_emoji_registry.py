#!/usr/bin/env python3
# Copyright (c) 2026 CapStudio Contributors
# Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
# See LICENSE in the repository root for details.
"""
CapStudio Professional Emoji Registry Generator
================================================
Compiles offline emoji registry and multilingual search index from
assets/emojis/emoji_base.json and assets/emojis/langs/*.json into Dart
source files (emoji_data_registry.dart and emoji_search_index.dart).

Usage:
    python generate_emoji_registry.py [--emojis-dir PATH] [--output-dir PATH]
"""

import argparse
import json
import os
import re
import sys
from collections import defaultdict

LANGUAGES = [
    'en', 'es', 'fr', 'de', 'it', 'pt', 'ru', 'zh', 'ja', 'ko',
    'hi', 'ar', 'tr', 'vi', 'id', 'pl', 'nl'
]

def clean_word(word: str) -> str:
    """Normalize a keyword: lowercase, remove punctuation, strip."""
    word = word.lower().strip()
    word = re.sub(r'[^\w\s\d]', '', word)
    return word.strip()

def escape_dart_string(val: str) -> str:
    """Safely escape single quotes and backslashes for single-quoted Dart string literals."""
    if val is None:
        return ""
    return str(val).replace('\\', '\\\\').replace("'", "\\'")

def load_local_lang_data(langs_dir: str, lang: str) -> dict:
    """Load local CLDR data from assets/emojis/langs/{lang}.json."""
    lang_file = os.path.join(langs_dir, f"{lang}.json")
    if os.path.exists(lang_file):
        try:
            with open(lang_file, "r", encoding="utf-8") as f:
                return json.load(f)
        except Exception as e:
            print(f"    Warning: Failed to parse local {lang_file}: {e}", file=sys.stderr)
    return {}

def parse_args():
    script_dir = os.path.dirname(os.path.abspath(__file__))
    project_root = os.path.abspath(os.path.join(script_dir, "..", "..", "..", ".."))
    default_base_dir = os.path.join(project_root, "assets", "emojis")
    default_out_dir = os.path.join(project_root, "lib", "core", "emoji", "data")

    parser = argparse.ArgumentParser(
        description="Compile Dart emoji registries and multilingual search indices.",
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    parser.add_argument(
        "--emojis-dir",
        type=str,
        default=default_base_dir,
        help=f"Directory containing emoji_base.json and langs/ (default: {default_base_dir})",
    )
    parser.add_argument(
        "--output-dir",
        type=str,
        default=default_out_dir,
        help=f"Output directory for generated Dart files (default: {default_out_dir})",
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

    print("=== Starting CapStudio Emoji Registry Generation ===")
    
    base_emojis_dir = args.emojis_dir
    emoji_base_path = args.base_json or os.path.join(base_emojis_dir, "emoji_base.json")
    metadata_path = os.path.join(base_emojis_dir, "metadata.json")
    langs_dir = os.path.join(base_emojis_dir, "langs")
    
    master_path = emoji_base_path if os.path.exists(emoji_base_path) else metadata_path
    if not os.path.exists(master_path):
        print(f"Error: Emoji master dataset not found at {emoji_base_path}", file=sys.stderr)
        sys.exit(1)
        
    try:
        with open(master_path, "r", encoding="utf-8") as f:
            master_data = json.load(f)
    except Exception as e:
        print(f"Error: Failed to read master dataset {master_path}: {e}", file=sys.stderr)
        sys.exit(1)
        
    if isinstance(master_data, list):
        emojis = master_data
    elif isinstance(master_data, dict):
        emojis = master_data.get("emojis", [])
    else:
        print(f"Error: Unexpected JSON schema in {master_path}", file=sys.stderr)
        sys.exit(1)
        
    print(f"Loaded {len(emojis)} emoji mappings from {master_path}")
    
    cldr_by_lang = {}
    print("\n--- Loading Local Multilingual CLDR Catalogs ---")
    for lang in LANGUAGES:
        data = load_local_lang_data(langs_dir, lang)
        if data:
            cldr_by_lang[lang] = data
            print(f"  [OK] Loaded {len(data)} entries for '{lang}'")
        else:
            print(f"  [!] Missing local lang file for '{lang}'")
            
    search_index = defaultdict(set)
    final_emojis = []
    
    print("\n--- Merging Data & Building Multilingual Inverted Index ---")
    for idx, e in enumerate(emojis):
        unicode_val = e.get("u") or e.get("unicode", "")
        glyph = e.get("g") or e.get("glyph", "")
        group = e.get("cat") or e.get("group", "Other")
        shortcodes = e.get("sc") or e.get("shortcodes", [])
        styles = e.get("pk") or e.get("styles", {})
        parent_unicode = e.get("p") or e.get("parentUnicode")
        
        en_entry = cldr_by_lang.get("en", {}).get(unicode_val, {})
        official_name = en_entry.get("nm", "")
        if not official_name:
            official_name = e.get("name", "")
        if not official_name and shortcodes:
            official_name = shortcodes[0].strip(":").replace("_", " ")
        if not official_name:
            official_name = unicode_val
            
        base_keywords = [clean_word(k) for k in en_entry.get("kw", [])]
        if not base_keywords:
            base_keywords = [clean_word(k) for k in (shortcodes or e.get("keywords", []))]
        base_keywords = list(filter(None, sorted(list(set(base_keywords)))))
        
        model = {
            "unicode": unicode_val,
            "glyph": glyph,
            "name": official_name.lower(),
            "group": group,
            "keywords": base_keywords,
            "shortcodes": shortcodes,
            "styles": styles,
            "parentUnicode": parent_unicode
        }
        final_emojis.append(model)
        
        for kw in base_keywords:
            search_index[kw].add(idx)
            
        name_words = re.split(r'[\s\-,\(\)\:\/]+', official_name.lower())
        for word in name_words:
            cleaned = clean_word(word)
            if len(cleaned) > 1:
                search_index[cleaned].add(idx)
                
        for lang, lang_data in cldr_by_lang.items():
            lang_entry = lang_data.get(unicode_val)
            if lang_entry:
                for kw in lang_entry.get("kw", []):
                    cleaned = clean_word(kw)
                    if cleaned:
                        search_index[cleaned].add(idx)
                        
                loc_name = lang_entry.get("nm", "").lower()
                for word in re.split(r'[\s\-,\(\)\:\/]+', loc_name):
                    cleaned = clean_word(word)
                    if len(cleaned) > 1:
                        search_index[cleaned].add(idx)
                        
    final_search_index = {}
    for kw, indices in sorted(search_index.items()):
        if len(kw) > 1 or kw.isdigit():
            final_search_index[kw] = sorted(list(indices))
            
    print(f"Generated {len(final_emojis)} refined emojis.")
    print(f"Built multilingual index with {len(final_search_index)} unique keywords.")
    
    os.makedirs(args.output_dir, exist_ok=True)
    
    registry_path = os.path.join(args.output_dir, "emoji_data_registry.dart")
    print(f"\nWriting {registry_path}...")
    
    try:
        with open(registry_path, "w", encoding="utf-8") as f_reg:
            f_reg.write("""// Copyright (c) 2026 CapStudio Contributors
// Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
// See LICENSE in the repository root for details.
//
// ignore_for_file: unnecessary_const
import '../emoji_model.dart';

/// Auto-generated compiled emoji data registry. DO NOT EDIT.
/// Total unique emojis: {count}
/// Generated directly from official Unicode CLDR data and disk files.
const List<EmojiModel> kEmojiRegistry = [
""".format(count=len(final_emojis)))
            
            for e in final_emojis:
                name_esc = escape_dart_string(e["name"])
                group_esc = escape_dart_string(e["group"])
                styles_cleaned = [
                    f"'{escape_dart_string(k)}': '{escape_dart_string(v)}'"
                    for k, v in e["styles"].items()
                ]
                styles_str = ", ".join(styles_cleaned)
                keywords_cleaned = [f"'{escape_dart_string(k)}'" for k in e["keywords"]]
                keywords_str = ", ".join(keywords_cleaned)
                shortcodes_cleaned = [f"'{escape_dart_string(s)}'" for s in e["shortcodes"]]
                shortcodes_str = ", ".join(shortcodes_cleaned)
                parent_arg = (
                    f"\n    parentUnicode: '{escape_dart_string(e['parentUnicode'])}',"
                    if e.get("parentUnicode")
                    else ""
                )
                
                f_reg.write("  EmojiModel(\n")
                f_reg.write(f"    unicode: '{escape_dart_string(e['unicode'])}',\n")
                f_reg.write(f"    glyph: '{escape_dart_string(e['glyph'])}',\n")
                f_reg.write(f"    name: '{name_esc}',\n")
                f_reg.write(f"    group: '{group_esc}',\n")
                f_reg.write(f"    keywords: const [{keywords_str}],\n")
                f_reg.write(f"    shortcodes: const [{shortcodes_str}],\n")
                f_reg.write(f"    styles: const {{{styles_str}}},{parent_arg}\n")
                f_reg.write("  ),\n")
                
            f_reg.write("];\n")
    except Exception as err:
        print(f"Error writing {registry_path}: {err}", file=sys.stderr)
        sys.exit(1)
        
    search_index_path = os.path.join(args.output_dir, "emoji_search_index.dart")
    print(f"Writing {search_index_path}...")
    
    try:
        with open(search_index_path, "w", encoding="utf-8") as f_idx:
            f_idx.write("""// Copyright (c) 2026 CapStudio Contributors
// Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
// See LICENSE in the repository root for details.
//
// ignore_for_file: unnecessary_const
/// Auto-generated inverted multilingual emoji search index. DO NOT EDIT.
/// Maps lowercased keyword in 17 languages -> List of indices into kEmojiRegistry.
/// Total unique search keywords: {count}
const Map<String, List<int>> kEmojiSearchIndex = {{
""".format(count=len(final_search_index)))
            
            for kw, indices in sorted(final_search_index.items()):
                kw_esc = escape_dart_string(kw)
                f_idx.write(f"  '{kw_esc}': const {indices},\n")
                
            f_idx.write("};\n")
    except Exception as err:
        print(f"Error writing {search_index_path}: {err}", file=sys.stderr)
        sys.exit(1)
        
    print("\n=== Success! Emoji registry and search index successfully generated. ===")

if __name__ == '__main__':
    main()
