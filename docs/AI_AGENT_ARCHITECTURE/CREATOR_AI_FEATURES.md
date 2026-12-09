# Creator-Facing Video AI Features Specification

> [!NOTE]
> **STATUS: IMPLEMENTED IN `lib/core/video/transcript_ai_enrichment_service.dart`, `lib/features/editor/domain/auto_enhancement_service.dart`, AND `lib/features/tools/`**

## 1. Multi-Provider Cloud AI + 100% Offline Fallback

CapStudio is **100% functional offline by default** and supports optional Bring-Your-Own-Key (BYOK) cloud acceleration in `Settings -> AI & Secrets` (`ai_secrets_settings_section.dart`):
- **Supported Providers**: OpenAI (`gpt-4o-mini`), Groq (`llama-3.3-70b-versatile`), Anthropic Claude (`claude-3-5-sonnet-latest` via `x-api-key` & `anthropic-version: 2023-06-01`), and OpenRouter.
- **Deterministic Offline Fallback**: When no API key is configured or the device is offline, `TranscriptAiEnrichmentService` and `AutoEnhancementService` execute deterministic local NLP heuristics across all 153 CLDR emoji locales and 114+ translation languages.

## 2. Magic Emojis & Magic SFX Pipeline (`AutoEnhancementService`)

1. **Stage 0 — Viral Bigram Phrase Matching (`kViralBigramEmojis`)**:
   - Scans adjacent visible word pairs (`"mind blown" -> 🤯`, `"make money" -> 💰`, `"game changer" -> 🔥`, `"red flag" -> 🚩`, `"level up" -> 🚀`, `"pro tip" -> 💡`, `"no way" -> 😱`).
2. **Stage 1 — Curated Creator Priority Dictionary (`kViralCreatorKeywordEmojis`)**:
   - Maps high-retention creator keywords across English and Hindi/Hinglish (`fire`, `money`, `paisa`, `rocket`, `brain`, `dimaag`, `focus`, `trophy`, `jeet`, `dhamaka`) directly to primary visual emojis.
3. **Stage 2 — 153-Language CLDR Semantic Ranking (`EmojiService.search`)**:
   - Queries the inverted index built from `assets/emojis/emoji_base.json` and `assets/emojis/langs/<locale>.json` (4,498 emojis per locale with full CLDR parent inheritance), scoring exact name/shortcode matches above secondary tags and filtering out weak conversational verbs.
4. **Stage 3 — Polyphonic Studio SFX Sync (`SfxMappingUtils` & `AudioService`)**:
   - Pairs matched emojis and transition keywords with CapStudio's studio sound effects library (`44` procedural `.wav` + `9` studio `.mp3` clips, including `whoosh_fast`, `boom`, `coin`, `ding`, `level_up`, `sparkle_magical`, `swish_futuristic`, `heavy_impact`, etc.) while enforcing a minimum time gap (`minTimeGapSec`) to prevent audio fatigue.
