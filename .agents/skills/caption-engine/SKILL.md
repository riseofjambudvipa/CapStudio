---
name: caption-engine
description: >-
  Comprehensive guide for CapStudio's caption and subtitle rendering engine:
  ASS script generation, karaoke animations, word-level highlights, style templates,
  typography, and animated emoji integration.
---

# CapStudio Caption & Subtitle Rendering Engine

CapStudio delivers frame-accurate, beautifully animated captions using the **Advanced SubStation Alpha (`.ass` v4.00+)** subtitle standard and dynamic Flutter canvas overlays. CapStudio is licensed under **GNU GPL v3.0 (`GPL-3.0-only`)**.

---

## 1. Subtitle Data Model

CapStudio's caption state is rooted in Isar schema models rather than ad-hoc UI entities:

### `WordSchema` ([`word.dart`](../../../lib/core/database/schemas/word.dart))
Embedded schema representing word-level transcription tokens:
- `wordId` (`String`): Unique identifier for the token.
- `text` (`String`): Raw lexical text (e.g., `"Unstoppable"`).
- `start` (`double`): Start timestamp in seconds.
- `end` (`double`): End timestamp in seconds.
- `type` (`String?`): Classification (`word`, `punctuation`, `filler`).
- `speaker` (`String?`): Speaker identifier for diarization.
- `emoji` (`String?`): Emoji character string or identifier anchored to this word.
- `emojiConfig` (`EmojiConfigSchema?`): Embedded positioning, scale, and animation metadata.
- `className` (`String?`): Active highlight color slot key (`mainColor`, `secondColor`, `thirdColor`).
- `confidence` (`double`): Whisper decoder acoustic probability score (0.0 to 1.0).
- `splitBefore` (`bool`): User manual line-break override force-splitting before this word.
- `hidden` (`bool`): Soft-deletion flag hiding word without removing transcription history.
- `soundEffect` (`String?`): Path or identifier of triggered SFX audio clip.
- `soundVolume` (`int?`): SFX playback volume level (0 to 100, default 100).

### `ProjectConfigSchema` ([`project.dart`](../../../lib/core/database/schemas/project.dart))
> [!IMPORTANT]
> CapStudio stores styling inside `ProjectConfigSchema` within `Project` (`lib/core/database/schemas/project.dart`). There is **no** legacy `CaptionStyle` class or file.

`ProjectConfigSchema` encompasses:
- **`StyleConfigSchema`**:
  - `fontFamily` (`String`): Primary typography face (e.g., `'Montserrat'`, `'Anton'`).
  - `fontWeight` (`String`): Font weight string (e.g., `'900'`, `'bold'`).
  - `textTransform` (`String`): Casing transform (`uppercase`, `lowercase`, `none`).
  - `color` (`String`): Hex face color (`#FFFFFFFF`).
  - `fontSize` (`double`): Scaled base font size.
  - `top` / `left` (`double`): Relative canvas layout coordinates.
  - `highlightBackground` (`bool`): Whether active words render bounding pill backgrounds.
  - `letterSpacing` (`double`): ASS/Canvas tracking (`0.0`–`5.0`).
  - `lineHeight` (`double`): Paragraph leading factor.
- **`HighlightStyleSchema`**:
  - `mainColor` (`String`): Primary active karaoke/emphasis highlight hex color.
  - `secondColor` (`String`): Secondary alternating highlight hex color.
  - `thirdColor` (`String`): Tertiary alternating highlight hex color.
- **`SubtitleConfigSchema`**:
  - `chunkSize` (`int`): Target word grouping limit per subtitle block (e.g., 2–4 words).
  - `chunkLineMaxLength` (`int`): Maximum character limit before soft wrap.
- **Config Properties**:
  - `name`: Preset identifier.
  - `animation`: Transition animation mode (`pop`, `bounce`, `kineticTilt`, etc.).
  - `shadow`: Shadow styling model (offset, blur radius, color hex).
  - `stroke`: Border stroke outline (width, color hex).
  - `background`: Background pill container styling (defaults to empty `''` for clean transparent rendering; values `'none'`, `'transparent'`, and `'#00000000'` bypass container box rendering).
  - `emojiPack`: Active emoji resource collection.

---

## 2. Caption Engine & Chunking Algorithm

The engine logic lives in [`CaptionEngine`](../../../lib/features/editor/domain/caption_engine.dart).

### `Chunk` Domain Class
- `index` (`int`): Zero-based sequential chunk index.
- `startTime` (`double`): Earliest active word start timestamp in seconds.
- `endTime` (`double`): Latest active word end timestamp in seconds.
- `words` (`List<WordSchema>`): Ordered sequence of words bound to this subtitle display interval.
- `speaker` (`String?`): Dominant speaker tag for the chunk.

### Constants
- `CaptionEngine.minChunkDuration = 0.1`: Minimum permissible screen display window in seconds.
- `CaptionEngine.defaultPauseGapThreshold = 0.4`: Pause silence in seconds that automatically triggers a chunk cut.

### `buildChunks()` Algorithm
1. **Filter Bounds**: Excludes words falling outside timeline trim in/out ranges or residing in deleted segments.
2. **Punctuation Merging**: Glues trailing punctuation tokens into the preceding lexical word to avoid orphan punctuation chunks.
3. **Chunk Splitting Triggers**:
   - `word.splitBefore == true`: Explicit user split boundary.
   - `speaker != currentSpeaker`: Turn change in multi-speaker diarization.
   - `word.start - previousWord.end > defaultPauseGapThreshold`: Natural speech cadence pause.
   - Sentence-terminating punctuation (`.`, `?`, `!`).
   - Limits: Exceeding `chunkSize` or `chunkLineMaxLength`.
4. **Time Clamping**: Clamps non-overlapping boundaries, ensuring monotonic time progression: `chunk[i].endTime <= chunk[i+1].startTime`.

### `getActiveChunk()`
Performs an $O(\log n)$ binary search over sorted chunk intervals for frame-synchronized timeline scrubbing, with automatic linear search fallback for edge boundaries.

### Polyphonic Sound Effect Synchronization (`EditorSfxPlaybackHelper`)
Word-level sound effects are triggered during playback and timeline scrubbing by [`EditorSfxPlaybackHelper`](../../../lib/features/editor/presentation/controllers/editor_sfx_helper.dart). It monitors playhead progression, automatically invalidates state on user seek jumps (> 0.5s or backward seeks), utilizes an $O(\log n)$ binary search to find starting word boundaries, and dispatches sound effects polyphonically through `AudioService`.

---

### B-Roll Scene Segmentation & Concept Engine (`BRollSuggestionService`)
Spoken transcript is analyzed for cinematic B-roll placement by [`BRollSuggestionService`](../../../lib/features/editor/domain/b_roll_service.dart):
- **Grammatical Scene Grouping (`chunkTranscriptScenes`)**: Groups conversational speech by sentence terminators (`.`, `!`, `?`, `。`, `۔`) with a default target of 10.0s, keeping full sentences unified as director scene cards without chopping on internal commas.
- **Visual Keyword Dictionary (`_visualKeywords`)**: Curated semantic concept mapping across multiple languages for script triggers (`puzzle`, `building`, `craft`, `ideas`, `learning`, `curiosity`, `passion`, `creating`, `sharing`, etc.).
- **Zero-Lag Stock Media Service (`StockMediaService`)**: High-performance stock video and image search providing verified high-resolution Pexels/mixkit CDN thumbnails, local caching for offline editing and FFmpeg timeline burning, and zero-lag instant results.

---

## 3. ASS Script Generation & Animation Modes

Top-level functions in [`ass_script_builder.dart`](../../../lib/features/exporter/data/ass_script_builder.dart) transform chunk models into ASS v4.00+ dialogue streams:
- `escapeAssPath()`: Escapes Windows and POSIX path separators for FFmpeg filter compatibility.
- `generateAssScript()`: Assembles `[Script Info]`, `[V4+ Styles]`, and `[Events]` sections with dynamic `PlayResX=${project.width}`, `PlayResY=${project.height}`, and `ScaledBorderAndShadow: yes`.
- Coordinate positioning: Formats positioning tags `\an5\pos(x,y)` via `AssPositionUtils.calculatePosition`.
- Chunk entry/exit transitions: Emits `\fad(25,50)` for smooth micro-fades.
- Word synchronization: Calculates centisecond intervals: `{\k$durationCentiseconds}`.

### Dynamic Animation Tag Generator (`_getAnimationTags`)
1. **`pop`**: Scale pulse up and settle:
   `{\t(start,start,\fscx112\fscy112)\t(end,end,\fscx100\fscy100)}`
2. **`bounce`**: Squish and elastic rebound:
   `{\t(start,start,\fscy125\fscx85)\t(end,end,\fscx100\fscy100)}`
3. **`kineticTilt`**: Dynamic rotational snap:
   `{\t(start,start,\frz±5)\t(end,end,\frz0)}`
4. **`wordReveal`**: Vertical rise masking:
   `{\fscy0\t(start,mid,\fscy100)}`
5. **`glowPulse`**: Border luminescence flare:
   `{\t(start,start,\bord$expanded)\t(end,end,\bord$normal)}`
6. **Word-by-Word Karaoke**: Sweeps active fill highlight across each word using `{\k<duration>}`.
7. **Color Box Highlight**: Renders colored background pills using ASS `BorderStyle 3` (Opaque Box).

---

## 4. Style Template Presets

Defined in [`StyleTemplates`](../../../lib/features/editor/domain/style_templates.dart) categorized under `StyleCategory` (`all`, `trending`, `bold`, `elegant`, `playful`, `effects`, `classic`, `modern`, `premium`, `custom`):

| Category | Template ID | Display Name | Font & Weight | Highlight Colors | Animation |
|:---|:---|:---|:---|:---|:---|
| **Trending** | `cap_popular_1` | Popular 1 | Montserrat 900, Uppercase | Green / Yellow / Orange | `pop` |
| | `cap_boldStatement` | Bold Statement | Anton 400, Uppercase | Yellow / Cyan / Red | `bounce` |
| | `cap_tiktok` | TikTok Vibrant | Poppins 800 | Hot Pink / Cyan / Yellow | `pop` |
| **Bold** | `bebas_power` | Bebas High Impact | Bebas Neue 400, Uppercase | Red / Orange / Yellow | `pop` |
| | `comic_slam` | Comic Slam | Bangers 400, Uppercase | Cyan / Violet / Pink | `bounce` |
| | `heavy_boxer` | Heavy Boxer | Oswald 700, Uppercase | Orange / Red / Yellow | `pop` |
| **Elegant** | `editorial_dm_serif` | Editorial Serif | DM Serif Display 400 | Gold / Sky / Emerald | `wordReveal` |
| | `luxury_vogue` | Luxury Vogue | Playfair Display 600, Uppercase | Magenta / Sky / Emerald | `wordReveal` |
| | `warm_fraunces` | Warm Editorial | Fraunces 600 | Amber / Sky / Emerald | `wordReveal` |
| **Playful** | `bouncy_bubble` | Bouncy Bubble | Comic Neue 700 | Pink / Cyan / Yellow | `bounce` |
| | `handwritten_note` | Handwritten Vibe | Caveat 700 | White / Pink / Sky | `bounce` |
| | `retro_arcade` | Retro 8-Bit Arcade | Press Start 2P 400 | Neon Green | `pop` |
| **Effects** | `cyberpunk_glitch` | Cyberpunk Glitch | Rubik Glitch 400 | Neon Cyan, 3D Shadow | Box BG |
| | `glow` | Glowing Aura | Orbitron 700 | Sky Blue | `glowPulse` |
| | `synthwave_80s` | Synthwave 80s | Righteous 400 | Rose | `bounce` |
| **Classic** | `standard_yellow_bottom` | Standard Yellow Subtitle | Montserrat 700 | Yellow | Static |
| | `clean_white_pill` | Clean White Pill | Outfit 600 | White, Pill BG | Static |
| **Modern** | `glass_capsule` | Glass Capsule | Space Grotesk 700 | Frosted Pill BG | `wordReveal` |
| | `urbanist_clean` | Urbanist Clean | Urbanist 700 | Emerald / Sky / Amber | `wordReveal` |
| **Premium** | `obsidian_gold` | Obsidian Gold | DM Serif Display 400 | Amber / Gold, Spacing 2.0 | `wordReveal` |
| | `diamond_cyan` | Diamond Cyan | Exo 2 700 | Cyan Luminescence | `glowPulse` |
| **Studio** | `cap_impactGlow` / `cap_cinema` / `cap_techHud` | CapStudio Studio Painters | Multi-font Kinetic Painters | Configurable | Kinetic |
| **Custom** | `starter_custom_1` / `_2` | User Templates | Configurable | Configurable | Custom |

- **Config Conversion**: `templateToConfig(template, ...)` constructs an Isar-ready `ProjectConfigSchema`.

### 4.1 Custom Theme Studio & Kinematic Animation Engine
The custom theme studio ([`custom_theme_studio_view.dart`](../../../lib/features/editor/presentation/widgets/panels/style_panel/custom_theme_studio_view.dart)) allows real-time interactive tuning with instant video player preview updates:
- **Typography & Font Weight**: Live font family selector, custom TTF/OTF upload, and granular weights (`Light`, `Medium`, `Bold`, `Heavy`).
- **Stroke Modes & Custom Stroke Color**: Multi-size outlines (`None`, `S` 2.5px, `M` 4.5px, `L` 6.5px) and full-spectrum custom hex stroke picker (`strokeColorHex`).
- **Shadow Profiles**: Multi-tier shadow presets (`None`, `S` 2px, `M` 4px, `L` 7px, `3D` extruded).
- **Caption Entry Animations**: 12 animation models (`Pop in`, `Pop out`, `Bounce in`, `Fade in`, `Fade out`, `Zoom in`, `Zoom out`, `Pop in & zoom`, `Scale bounce`, `Slow scale in`, `Auto`, `None`).
- **Emoji Positioning**: Flexible positioning (`Top`, `Bottom`, `Left`, `Right`, `Behind text`, `None`, `Auto`).
- **Kinematic Emoji Motions ([`EmojiMotionAnimator`](../../../lib/features/editor/presentation/widgets/caption_overlay/emoji_motion_animator.dart))**: 15 2D motion transformations:
  - `bounce_in`, `bounce_wiggle`, `pop_in`, `fade_in`, `scale_up`, `rotate`
  - `slide_up`, `slide_down`, `slide_left`, `slide_right`, `peek_up_down`
  - `diagonal_top_left`, `diagonal_top_right`, `diagonal_bottom_left`, `auto`
- **Punctuation Stripping**: Real-time toggle to clean trailing punctuation (`!`, `?`, `,`, `.`, `;`, `:`) from caption displays.
- **Dynamic Highlights**: 3 distinct highlight color swatches (`Main color`, `Second color`, `Third color`) applied to active karaoke words and tagged tokens.

---

## 5. Typography & Font Management

- **Bundled Fonts**: `assets/fonts/design/` holds 27 design fonts across 26 font families (Anton, Bebas Neue, Montserrat, Poppins, Oswald, etc.).
- **International Language Fonts**: `assets/fonts/languages/` contains 25 Noto fonts covering CJK, Arabic, Devanagari, Thai, and Hebrew.
- **[`FontService`](../../../lib/core/fonts/font_service.dart)**:
  - Registers custom `.ttf` / `.otf` files into Flutter's `FontLoader` engine.
  - Copies user-imported fonts into `AppDirs.fonts`.
  - Normalizes font names to internal PostScript/Full Name table entries for Windows and Linux fontconfig matching.
- **`suggestFontForLanguage(whisperLang)`** in [`editor_language_fonts.dart`](../../../lib/features/editor/presentation/controllers/editor_language_fonts.dart): Automatically maps Whisper ISO language codes to script-compatible Noto fonts.

---

## 6. Emoji Engine

- **Architecture**: Orchestrated by [`EmojiService`](../../../lib/core/emoji/emoji_service.dart) and [`EmojiModel`](../../../lib/core/emoji/emoji_model.dart).
- **Bundled Packs (`assets/emojis/`)**:
  1. `google_noto_emojis_animated_pack`: 512×512 animated APNGs.
  2. `google_noto_emojis_non_animated_pack`: 512×512 static PNGs.
  3. `microsoft_fluentui_emoji_animated_pack`: 256×256 animated APNGs.
  4. `microsoft_fluentui_emoji_non_animated_pack`: 256×256 static PNGs.
  5. `openmoji_non_animated_pack`: 618×618 vector-rasterized PNGs.
- **Multilingual Search & Stop Word Filtering**:
  - Dynamic keyword indexes across 153 localized Unicode CLDR JSON dictionaries in `assets/emojis/langs/` loaded on-demand via `EmojiService.instance.ensureLocaleLoaded(locale)` with universal English fallback. Zero hardcoded static dictionary maps.
  - Ineligible UI Glyph Filtering: `EmojiService.kIneligibleAutoGlyphs` automatically excludes non-content UI symbols, technical badges, blood types, and keycaps (`🆕`, `🆗`, `🆒`, `🆖`, `🆑`, `🅿️`, `🆙`, `🆚`, `🆔`, `🈁`, `🈂️`, `🅰️`, `🅱️`, `🆎`, `🅾️`, keycaps `#️⃣`–`9️⃣`, geometric colored squares/circles, symbols `〰️`, `➰`, `➿`, `〽️`, `🔘`, `🔳`, `🔲`) from automatic caption placement so captions never display awkward UI buttons.
  - Universal multilingual stop word & weak verb engine ([`StopWordsUtils`](../../../lib/core/utils/stop_words_utils.dart)) filtering functional, auxiliary, and generic motion/linking tokens across English, Spanish, French, German, Hindi, Portuguese, Italian, and Russian (`was`, `were`, `been`, `is`, `are`, `when`, `with`, `that`, `como`, `estaba`, `turn`, `turned`, `turning`, `start`, `keep`, `get`, `make`, `become`, `new`, `old`, `big`, etc.), preventing false-positive emoji bindings (e.g. car tire on "turned" or 🆕 button on "new") and preserving pacing for concrete content punch words (`puzzle` 🧩, `passion` 🔥, `idea` 💡).
  - Short-word protection: queries under 4 characters evaluate only exact matches to avoid prefix collisions.
- **Export Compositing**: Rendered strictly via FFmpeg overlay filtergraphs with timestamp synchronization (never burned as text glyphs in ASS files to prevent missing box glyphs).

---

## 7. Subtitle Import & Export Specifications

- **Import ([`SrtImporter`](../../../lib/core/subtitle/srt_importer.dart))**:
  - Parses `.srt` and `.vtt` caption formats.
  - Automatic character encoding fallback: Detects UTF-8 with BOM, UTF-16 LE/BE, and Windows Latin-1 (ISO-8859-1).
  - Preserves exact word-level cues and Whisper speech peak timestamps directly without artificial drift; reconstructs timing chunks with proportional duration heuristics when block-level subtitles are provided.
- **Export ([`SubtitleExporter`](../../../lib/features/exporter/data/subtitle_exporter.dart))**:
  - **SRT**: Standard SubRip format with microsecond precision.
  - **VTT**: WebVTT format with header metadata.
  - **TXT**: Plain transcribed script with timestamped cues (`[00:00:00,000] text`).
  - **ASS**: Full styled Advanced SubStation Alpha script with complete styling, karaoke overrides, and positioning.

---

## 8. AI Transcript Intelligence & Dynamic Enrichment

CapStudio incorporates an AI intelligence layer to eliminate static, hardcoded word dictionaries across hundreds of global spoken languages:

- **[`TranscriptAiEnrichmentService`](../../../lib/core/video/transcript_ai_enrichment_service.dart)**:
  - Connects to OpenAI, Groq (`llama-3.3-70b-versatile`), Anthropic (`claude-3-5-haiku`), OpenRouter, or local LLM inference engines using configured BYOK keys from `SettingsService`.
  - Analyzes spoken transcripts across any language with a structured JSON schema returning:
    1. `scenes`: Sentence-level visual chunks with `mainKeyword`, `liveContentQuery`, `liveContentQueryAlt`, `brollDescription`, and `suggestedZoomType` (`Smooth Hold`, `Steady In`, `Fast Hold`).
    2. `emojis`: Dynamic, language-agnostic contextual emoji placement (`🧩`, `🏗️`, `🔍`, `❤️`, `💡`, `🔥`, `🚀`, `📈`) with natural 4–8 word spacing.
    3. `highlights`: Emphasis keyword markings mapped to `secondColor` (`w.className = 'secondColor'`).
    4. `hookTitle`: Catchy viral headline hook title for the video's opening 3 seconds.
  - **100% Offline Semantic Fallback**: When no API keys are entered or during offline operation, gracefully transitions to a deterministic semantic NLP engine matching universal concept roots and emotion vectors.
- **Service Integration**:
  - [`AutoEnhancementService.autoApplyAiEmojis`](../../../lib/features/editor/domain/auto_enhancement_service.dart) & `autoApplyAiHighlights`.
  - [`BRollSuggestionService.autoGenerateAiMagicBRoll`](../../../lib/features/editor/domain/b_roll_service.dart).
  - [`EditorWordOpsMixin.autoApplyAiMagicEmojis`](../../../lib/features/editor/presentation/controllers/editor_word_ops_mixin.dart) & `autoApplyAiHighlights`.
  - [`BRollPanel`](../../../lib/features/editor/presentation/widgets/panels/b_roll_panel.dart) action bar: `Auto B-rolls`, `Auto Zooms`, and `Hook Title`.

---

## 9. Caption Line Settings, AI Custom Emoji & Video Translation Studio

- **Caption Line Settings ([`CaptionLineSettingsDialog`](../../../lib/features/editor/presentation/widgets/panels/word_panel/caption_line_settings_dialog.dart))**:
  - Popover accessed via line settings button (`Icons.tune_rounded`) on each subtitle chunk.
  - Controls line typography sizing (`Small`, `Medium`, `Large`, `Extra Large`), vertical Position Y (10% to 95%), styling template presets, and keyword emphasis.
  - Bulk actions: `Apply to All Lines`, `Reset All Lines`, `Reset`, and `Delete Line`.
- **AI Custom Emoji Studio ([`AiCustomEmojiDialog`](../../../lib/features/editor/presentation/widgets/panels/word_panel/ai_custom_emoji_dialog.dart))**:
  - Dual-mode picker (`Classic` vs `AI Custom Emoji`).
  - Text prompt synthesizer with suggestion chips (`Cute cat`, `Rocket ship`, `Cash money`, `Trending fire`, `Smiling robot`, `Golden crown`, `Party blast`) and instant word attachment.
- **Offline Video Translation ([`TranslateVideoDialog`](../../../lib/features/editor/presentation/widgets/panels/word_panel/translate_video_dialog.dart))**:
  - Accessed via `[ 🌐 Translate ]` button in the captions panel header.
  - Translates subtitles across 14 languages (`FR`, `ES`, `DE`, `IT`, `PT`, `RU`, `JA`, `KO`, `ZH`, `HI`, `AR`, `LT`, `NL`, `TR`) with frame-accurate timestamp preservation.
- **Video Preview Context Menu ([`VideoPreviewContextMenu`](../../../lib/features/editor/presentation/widgets/preview/video_preview_context_menu.dart))**:
  - Right-click context menu on video viewport offering `Crop Video`, `Replace Video`, `Video Fit` (`Cover`, `Fit`), and `Playback Speed` (`0.5x` to `2.0x`).

---

## 10. Studio Workflow Enhancements: Auto-Fill SFX, Scene Duration & Project Options

- **Auto-Fill Sounds from Caption Emojis ([`SfxMappingUtils`](../../../lib/core/audio/sfx_mapping_utils.dart), [`AutoFillSoundsBar`](../../../lib/features/editor/presentation/widgets/panels/word_panel/auto_fill_sounds_bar.dart))**:
  - Dynamically correlates caption emojis and Unicode CLDR semantic metadata across 153 languages to bundled SFX audio clips via direct Unicode emoji category sets (`kCoinEmojis`, `kBoomEmojis`, `kWhooshEmojis`, `kBellEmojis`, `kDingEmojis`, `kPunchEmojis`, `kLevelUpEmojis`, `kSparkleEmojis`, `kGlitchEmojis`, `kCameraEmojis`, `kPopEmojis`) with O(1) matching:
    - Money/cash/wealth (`💰`, `💵`, `💸`, `🪙`, `rich`, `dollar`, `dinero`, `argent`) -> `coin`
    - Alert/bell/timer (`🔔`, `🛎️`, `📢`, `alarm`, `alert`) -> `bell`
    - Fire/explosion/blast (`🔥`, `💥`, `💣`, `flame`, `fuego`, `feuer`) -> `boom`
    - Speed/rocket/rush (`🚀`, `⚡`, `✈️`, `fast`, `quick`, `vitesse`) -> `whoosh_fast`
    - Sparkles/magic/wonder (`✨`, `⭐`, `🌟`, `wand`, `shine`) -> `sparkle`
    - Idea/lightbulb/puzzle (`💡`, `🧩`, `🎯`, `clue`, `riddle`, `solve`, `puzzles`) -> `ding`
    - Boxing/punch/fight (`🥊`, `👊`, `fist`, `strike`) -> `punch`
    - Winner/trophy/celebration (`🏆`, `🎉`, `✅`, `medal`, `award`, `champion`) -> `level_up`
    - Camera/shutter (`📸`, `📷`, `🤳`) -> `camera_shutter`
    - Glitch/distortion (`👾`, `🕹️`, `🤖`) -> `glitch`
    - Universal fallback -> `pop`
  - Accessible via `[ 🔊 Auto-fill sounds from emojis ]` and `[ Clear all ]` header banner in `WordPanel`.
  - Zero hardcoded static dictionary tables: `AutoEnhancementService.autoApplyEmojis` and `autoApplySfx` resolve directly through `EmojiService` multilingual CLDR inverted indexing with natural word stemming (plurals, gerunds, past-tense) combined with universal `StopWordsUtils` filtering.
- **Find & Replace Studio Modal ([`FindReplaceDialog`](../../../lib/features/editor/presentation/widgets/panels/word_panel/find_replace_dialog.dart))**:
  - Live match counting button `Replace All (X)` dynamically disabled when match count is 0.
  - Case-sensitive search and replace support with full RegExp escaping via `EditorWordOpsMixin.findAndReplaceText(find, replace, {bool caseSensitive})`.
- **Scene Duration Timing Popover ([`TimeEditDialog`](../../../lib/features/editor/presentation/widgets/panels/word_panel/time_edit_dialog.dart))**:
  - Replaces generic timing dialog with studio `Scene Duration` popover.
  - Displays `Start (min X.XX)` and `End (max X.XX)` with highlighted borders, `s` unit badges, and `[-]`/`[+]` micro-steppers for frame-accurate 0.1s adjustments.
- **Top Header Bar Project Menu ([`EditorHeaderBar`](../../../lib/features/editor/presentation/widgets/editor_header_bar.dart))**:
  - Dropdown options (`Icons.more_horiz_rounded`): Brand Kit, Apply Preset, Color Space (Standard Rec. 709, Display P3, sRGB, HDR), Download srt file, Export only subtitles (green/blue background chroma keys), Copy subtitles, and Add keyword to dictionary.

---

## 11. Studio Effects & Dynamic Aspect Ratio Pipeline

- **Effects Panel ([`EffectsPanel`](../../../lib/features/editor/presentation/widgets/panels/effects_panel.dart))**:
  - Accessible via the vertical sidebar rail (`EditorTab.effects`, `Icons.auto_awesome_motion_rounded`).
  - **Color Grade**: Real-time sliders and numeric input readouts for `Brightness`, `Contrast`, `Saturation`, and `Warmth` (0–200, default 100). All four variables are stored in `EditorState` and piped through `VideoColorFilterUtils.calculateColorFilter()` for instant viewport preview.
  - **Camera Moves**: Action buttons for `[ + Punch in ]` (1.25x scale), `[ + Punch out ]` (1.0x reset), `[ + Shake ]` (camera vibration animation), and `[ + Blur pulse ]` (dynamic impact pulse) with audio SFX triggers and user feedback.
  - **Cover Frame**: Freezes current playhead time as the official export thumbnail (`Use current frame`) with chip indicator and timestamp clearance.
  - **Title Lines**: Backdrop style selector (`Solid` flat color, `Blur` frosted in-stream, `None` backdrop) with `Backdrop darkness` slider (0%–100%).
  - **CTA Widgets**: Animated overlay selector with options for `🔔 Subscribe & Bell`, `➕ Follow For More`, `👍 Like & Share`, `💬 Comment Below`, and `🔗 Link in Bio`.
- **Segmented Video Fit `[ Crop | Fit ]` & Blurred Pillarbox Backdrop**:
  - `EditorVideoControls`: Directly features `[ Crop | Fit ]` segmented control and `[ 🔄 Replace Video ]` button with independent responsive breakpoints.
  - In `Fit` mode (`BoxFit.contain`), `_buildVideoViewport` and `_buildFullscreenMode` render a frosted, blurred zoomed background video layer (`ImageFilter.blur(sigmaX: 28, sigmaY: 28)` + darkening) behind the centered foreground video, perfectly replicating top viral studio presentation for 9:16 vertical videos displayed on 16:9 landscape or 1:1 square canvases.

---

## 12. Custom Theme Studio & Dynamic Multilingual Subtitle Translation

- **Custom Theme Studio ([`CustomThemeStudioView`](../../../lib/features/editor/presentation/widgets/panels/style_panel/custom_theme_studio_view.dart), [`CustomThemeOptions`](../../../lib/features/editor/presentation/widgets/panels/style_panel/custom_theme_options.dart))**:
  - Accessible via `[ + New Theme ]` action trigger in `StylePanel` (`MY SAVED PRESETS`), while active style section editing (`Font`, `Position`, `Color`, `Border`, `RetentionBar`) opens in `StyleCustomizerView` via the pinned `Customize` button or tapping the active style card.
  - Header with editable `Custom Theme Name`, back navigation, and dual `[ Create theme ]` action triggers.
  - Curated font family dropdown (16 design fonts) plus native file picker button `[ + Upload your own font ]`.
  - Font weight selector (`Light`, `Medium`, `Bold`, `Heavy`).
  - Color swatch box, numeric size input with slider (16 to 72 px), segmented `Uppercase [ Yes | No ]`.
  - Segmented shadow selector `[ None | S | M | L ]`.
  - Segmented stroke selector `[ None | S | M | L ]` with custom stroke color swatch box.
  - Micro-stepper for Display word (words per line) and Position Y slider (10% to 95%).
  - Animation and Punctuation segmented toggles `[ Yes | No ]`.
  - Caption animation dropdown (`Auto`, `Pop in`, `Pop out`, `Bounce in`, `Fade in`, `Fade out`, `Zoom in`, `Zoom out`, `Pop in & zoom`, `Scale bounce`, `Slow scale in`, `None`).
  - Emoji position and motion selectors (`Auto`, `Bounce in`, `Bounce & wiggle`, `Pop in`, `Fade in`, `Scale up`, `Rotate`, `Slide up`, `Slide down`, `Slide left`, `Slide right`, `Peek up & down`, `Diagonal top left`, `Diagonal top right`, `Diagonal bottom left`).
  - Animated emojis toggle `[ Yes | No ]`.
  - Highlight colors selector with `Main color` (#22C55E), `Second color` (#EAB308), and `Third color` (#EF4444).
  - Saved themes persist to local storage presets.
- **AI Stock Media Explorer ([`StockMediaPickerView`](../../../lib/features/editor/presentation/widgets/panels/b_roll_panel/stock_media_picker_view.dart))**:
  - Added sub-pills for `[ AI B-rolls ]` and `[ AI Images ]` under the `AI Generated` tab.
  - Interactive generator card with `Generating your AI B-roll...`.
  - Dynamic AI generated media section with vertical 9:16 portrait cards.
- **Universal Dynamic Subtitle Translation ([`TranscriptAiEnrichmentService.translateWords`](../../../lib/core/video/transcript_ai_enrichment_service.dart), [`TranslateVideoDialog`](../../../lib/features/editor/presentation/widgets/panels/word_panel/translate_video_dialog.dart))**:
  - Purged hardcoded demo phrases and 20-word fixed dictionaries.
  - Translates subtitles across any language using configured LLMs (Groq, OpenAI, Anthropic, OpenRouter) or public translation API with frame-accurate timestamp preservation.
- **Tab Label Standardization**:
  - Unified tab labeling to `AI Tools` across desktop vertical rail and mobile bottom dock.

---

## 13. High-Contrast Dual Theming & Responsive Layout Standards

- **B-roll Studio & Caption Card Legibility**:
  - **Light Mode (`AppTheme.isLight`)**:
    - Inactive scene cards: Pure opaque white background (`#FFFFFF`), subtle slate border (`#E5E7EB`), soft elevation shadow.
    - Active / playing scene card: 100% opaque warm amber background (`#FFF7ED`), crisp orange border (`AppTheme.accentOrange`, 1.5px).
    - Transcript text: Deep near-black charcoal (`#111827`, luminance < 0.15, contrast ratio > 12:1) against both white and warm amber card backgrounds. Never render white text on light backgrounds.
    - Highlighted keyword badges: Warm peach pill (`#FFEDD5`) with high-contrast burnt orange typography (`#C2410C`).
    - Cutaway buttons (`Add Intro` / `Add Outro`) and scene connector badges: Neutral grey pills (`#F3F4F6`, border `#E5E7EB`, text `#374151`, icon `#6B7280`), eliminating harsh dark blocks on light canvases.
  - **Dark Mode**: High-contrast obsidian surface (`AppTheme.cardBgElevated`), crisp white typography (`#FAFAFA`), vibrant accent highlights (`AppTheme.accentOrange`).
  - **Dynamic Theme Reactivity**: Panels listen to `themeProvider` (`ref.watch(themeProvider)`) to immediately repaint without requiring route re-entry.
- **Narrow Viewport & Splitter Layout Resilience**:
  - `WordPanel`: Below `580px` width, switches to a compact 2-row header so `CAPTION LIST`, `Hook Title`, `Translate`, confidence jump, and `STT` stay unclipped without horizontal cutoff.
  - `EditorVideoControls`: Places Aspect Ratio, Crop/Fit, Replace Video, Display Options, and Playback Time inside an `Expanded` horizontal scroll strip (`SingleChildScrollView`) between Play/Pause and Mute/Rate/Fullscreen so no controls vanish when resizing the desktop divider (`minStudioWidth`: `(screenWidth * 0.34).clamp(320.0, 440.0)` on wide windows).


---

## 14. Universal Linguistic Generalization & World Languages Registry

- **Universal Linguistic Processing ([`AutoEnhancementService`](../../../lib/features/editor/domain/auto_enhancement_service.dart))**:
  - `cleanWord`: Uses `RegExp(r'[^\p{L}\p{N}]', unicode: true)` rather than legacy ASCII `\w`. Preserves Unicode Letters (`\p{L}`) and Unicode Numbers (`\p{N}`) across Devanagari, Arabic, Japanese, Korean, Chinese, Cyrillic, Greek, Hebrew, Thai, etc.
  - `fillerWords`: Comprehensive multilingual hesitation dictionary covering English (`um`, `uh`, `like`), Spanish (`este`, `o sea`, `bueno`, `pues`), French (`euh`, `en fait`, `genre`), German (`äh`, `ähm`, `also`), Hindi/Hinglish (`मतलब`, `यानी`, `जैसे`, `matlab`), Portuguese (`né`, `então`, `humm`), Italian (`ehm`, `cioè`, `allora`), Russian (`ээ`, `ну`, `типа`, `короче`), Japanese (`あの`, `えーと`, `その`), Arabic (`يعني`, `أمم`), Dutch (`nou`, `zeg maar`), and Turkish (`şey`, `ııı`, `mesela`).
- **Dynamic Heuristic AI & Title Extraction ([`TranscriptAiEnrichmentService`](../../../lib/core/video/transcript_ai_enrichment_service.dart))**:
  - Purged all hardcoded title traps (e.g. artificial `"WHY I BUILD FROM SCRATCH"` override) and 11-word topic lists.
  - Dynamically synthesizes hook titles from opening spoken statements and natural clause boundaries (punctuation, comma, question mark, full stop `。`, `！`, `？`).
  - Dynamically constructs stock media queries directly from spoken keywords in any native language.
- **World Languages Registry ([`FontService`](../../../lib/core/fonts/font_service.dart), [`TranslateVideoDialog`](../../../lib/features/editor/presentation/widgets/panels/word_panel/translate_video_dialog.dart), [`LocaliseVideoDialog`](../../../lib/features/dashboard/presentation/views/dashboard/localise_video_dialog.dart))**:
  - Expanded translation and dubbing registry to 45+ world languages with ISO codes, native script names, and flag emojis.
  - `FontService.instance.suggestFontForLanguage` automatically binds the appropriate bundled Google Noto font family (`Noto Sans Devanagari`, `Noto Sans Arabic`, `Noto Nastaliq Urdu`, `Noto Sans JP`, `Noto Sans KR`, `Noto Sans SC`, `Noto Sans TC`, `Noto Sans Thai`, `Noto Sans Hebrew`, `Noto Sans Tamil`, `Noto Sans Telugu`, `Noto Sans Bengali`, etc.) upon translation, preventing broken font glyphs or tofu rendering.
