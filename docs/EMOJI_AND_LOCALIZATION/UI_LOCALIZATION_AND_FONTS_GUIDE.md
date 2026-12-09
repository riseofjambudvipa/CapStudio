# UI Localization (12 Languages) & Offline Typography Guide (`232` Families)

## 1. 12-Language UI Localization (`lib/l10n/`)

CapStudio's user interface is localized into **12 languages** with 100% key parity across all `.arb` files (`501` keys):
- English (`en`), Arabic (`ar` with RTL support), German (`de`), Spanish (`es`), French (`fr`), Hindi (`hi`), Japanese (`ja`), Korean (`ko`), Portuguese (`pt`), Russian (`ru`), Turkish (`tr`), and Simplified Chinese (`zh`).

## 2. Offline Fonts & Script Auto-Detection (`FontService` & `pubspec.yaml`)

`pubspec.yaml` declares **`232` font families** backed by bundled offline font files:
- **Designer Caption Fonts** (`assets/fonts/design/`, `28` files): *Montserrat, Komika Axis, Anton, Bebas Neue, Bangers, Oswald, Poppins, Titan One, Righteous, Rubik, Kanit, Josefin Sans, Cinzel, Orbitron, Caveat, Permanent Marker*, and companion display families.
- **Studio Typography Families & Weights** (`assets/fonts/studio/`, `206` files): Extended weights and multilingual studio families backing the `120` native style templates.
- **Multi-Script Noto Fonts** (`assets/fonts/languages/`, `25` files): *Noto Sans Devanagari, Arabic, Bengali, Tamil, Telugu, Gujarati, Gurmukhi, Kannada, Malayalam, Sinhala, Thai, Hebrew, Georgian, Armenian, Ethiopic, Khmer, Lao, Myanmar, CJK JP/KR/SC/TC*.
- **1 Bundled Color Emoji Font** (`assets/fonts/emoji/NotoColorEmoji.ttf`).
- **Automatic Script Switching**: When translating captions via `TranslateVideoDialog` or `LocalizeVideoDialog`, `FontService.instance.suggestFontForLanguage(langCode)` automatically selects the matching script font so non-Latin scripts never render as tofu boxes (`□`).
