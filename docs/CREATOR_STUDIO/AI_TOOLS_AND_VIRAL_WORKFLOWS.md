# AI Tools, Magic Clips, Faceless Videos & Viral Workflows

## 1. Dashboard Quick AI Studios (`lib/features/dashboard/`)

1. **Generate Captions (`ImportVideoDialog`)**: Drag-and-drop video import with Whisper model quality selection, spoken language picker, VAD toggle, and instant SRT/VTT import.
2. **Magic Clips (`MagicClipsDialog`)**: Scans long-form podcasts/videos using `ViralHookDetector` (scoring Curiosity Gap, WPM velocity, acoustic RMS energy, and 3-act structure from `0–100`) to extract vertical 9:16 shorts.
3. **Faceless Video Creator (`FacelessVideoCreatorDialog`)**: Generates complete 9:16 faceless shorts with scripts (offline or optional BYOK LLM), TTS voiceover (`TtsService`), media rendering via FFmpeg, and automatic Magic Emojis & Magic SFX.
4. **Talking Avatar Studio (`TalkingAvatarDialog`)**: Builds 9:16 talking avatar projects from custom portrait images via FFmpeg `zoompan`, synthesized narration, and word-level karaoke timings.
5. **Localize Video (`LocalizeVideoDialog`)**: Translates project captions across multi-language targets with automatic script-aware typography switching via `FontService`.

## 2. In-Editor AI Tools (`AiToolsDashboardView`) & 16 Content Tools (`ContentToolsCatalog`)

- **In-Editor AI Tools Tab** (`9` workspace cards reflecting real project state): `AI Captions`, `AI Auto B-rolls`, `AI Auto Zooms` (`CameraZoomCue` live & FFmpeg `buildCameraZoomFilter`), `AI Hook Title`, `Clean Audio`, `Remove Silence` (automatic jump-cuts via `SilenceDetector`), `Studio Color Grade`, `Remove Bad Takes`, and `AI Magic Clips`.
- **16 Creator Content Tools (`ContentToolsCatalog`)**:
  - **YouTube (`6`)**: Video Downloader, Video to MP3 Converter, Channel Name Generator, Hashtags Generator, Title Generator, Description Generator.
  - **Instagram (`5`)**: Downloader, Hashtags Generator, Username Generator, Caption Generator, Funny Caption Generator.
  - **TikTok (`4`)**: Video Downloader, Hashtags Generator, Captions Generator, Username Generator.
  - **Audio / Video (`1`)**: Video & Audio Transcription.
