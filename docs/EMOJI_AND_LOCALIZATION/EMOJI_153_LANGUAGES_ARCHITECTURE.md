# 153-Language Emoji Architecture (`emoji_base.json`, `locales_manifest.json` & `assets/emojis/langs/`)

## 1. Split-Database Architecture (`assets/emojis/`)

CapStudio ships a complete, offline 153-language Unicode CLDR emoji database under `assets/emojis/`:
1. **`assets/emojis/emoji_base.json` (`4,498` Emojis)**:
   - Stores structural, language-independent metadata for all 4,498 Unicode emojis (base emojis + skin-tone and gender variations):
     - `u`: Canonical lowercase hex codepoint sequence (e.g. `"1f525"`).
     - `g`: UTF-8 emoji glyph (e.g. `"🔥"`).
     - `cat`: Normalized category group (`Smileys & Emotion`, `People & Body`, `Animals & Nature`, `Food & Drink`, `Activities`, `Travel & Places`, `Objects`, `Symbols`, `Flags`).
     - `pk`: Map of pack IDs (`googleNonAnimated`, `googleAnimated`, `microsoftNonAnimated`, `microsoftAnimated`, `openmoji`) to asset filenames.
     - `sc`: Normalized `:shortcode:` array (e.g. `[":fire:"]`).
     - `p`: Optional parent base emoji unicode for skin-tone/gender variants.
2. **`assets/emojis/locales_manifest.json` (`153` Locales)**:
   - Authoritative registry of all 153 supported CLDR locale codes and their native display names (e.g. `{"code": "hi", "name": "हिन्दी"}`, `{"code": "hi-Latn", "name": "Hindi (Latin)"}`, `{"code": "zh-Hant-HK", "name": "中文 (繁體, 香港)"}`).
3. **`assets/emojis/langs/*.json` (`153` Language Files × `4,498` Emojis Each)**:
   - Every single one of the 153 `.json` files in `assets/emojis/langs/` contains **all 4,498 emojis** with both a non-empty localized name (`"nm"`) and a non-empty keyword list (`"kw"`), resolved through full CLDR parent locale inheritance (`es-MX -> es-419 -> es -> en`, `en-IN -> en-001 -> hi-Latn -> en`, `zh-Hant-HK -> zh-Hant -> zh -> en`, etc.) plus viral creator & Hinglish keywords.

## 2. Runtime Indexing & Search (`EmojiService` & `AssetManifest`)

- **Case-Sensitive Regional Locale Resolution**: `EmojiService.resolveCanonicalLocaleCode` maps any locale tag (`zh_Hant`, `pt-pt`, `hi_Latn`, `en_IN`, `sr_Cyrl_BA`) to its exact filename in `assets/emojis/langs/`.
- **Dual `rootBundle` + Sidecar Disk Loader (`_loadEmojiAssetString`)**: Reads `emoji_base.json`, `locales_manifest.json`, and `langs/<locale>.json` from Flutter's `rootBundle` with automatic fallback to the sidecar `assets/emojis/` disk folder.
- **In-Picker 153-Language Switcher (`EmojiPickerDialog`)**: Users can switch the active emoji search language across all 153 CLDR locales directly from the `🌐` language pill in the `EmojiPickerDialog` header.
