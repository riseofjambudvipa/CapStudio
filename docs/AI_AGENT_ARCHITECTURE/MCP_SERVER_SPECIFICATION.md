# Model Context Protocol (MCP) Server Specification for CapStudio

> [!NOTE]
> **STATUS: IMPLEMENTED IN `lib/features/integrations/data/local_mcp_server_service.dart` AND `lib/features/integrations/domain/mcp_server_config.dart`**

## 1. Overview & Security Architecture

`LocalMcpServerService` embeds a lightweight HTTP & JSON-RPC 2.0 MCP server bound strictly to `InternetAddress.loopbackIPv4` (`http://127.0.0.1:56214/mcp`).

### Security Hardening (`Batch 13`)
- **Loopback-Only Binding**: Binds exclusively to `127.0.0.1` (never `0.0.0.0`).
- **Localhost-Restricted CORS**: Only echoes `Access-Control-Allow-Origin` for `http://127.0.0.1` and `http://localhost` origins.
- **API Key / Bearer Token Authentication**: When `SettingsService.instance.mcpApiKey` is configured in `API & Integrations`, every request must supply `Authorization: Bearer <key>` or `X-MCP-API-Key: <key>` (returns `401 Unauthorized` otherwise).
- **2 MB Payload Ceiling & Path Traversal Guard**: Rejects payloads over `2 MB` (`413 Payload Too Large`) and validates all file paths via `_isSafeLocalPath` (blocking `..` traversal and null bytes).

## 2. Implemented JSON-RPC 2.0 Tools (`LocalMcpServerService` — 16 Tools)

| Tool Name | Parameters | Description |
| :--- | :--- | :--- |
| `create_project` | `video_path`, `name`, `template_id` | Probes video dimensions/duration via `VideoProbe` and creates a new styled `Project` in Isar DB. |
| `list_projects` | `limit` (clamped `1..500`) | Lists projects stored in Isar DB with resolution, duration, and word count. |
| `get_transcript` | `project_id` | Returns full SRT transcript and word-level timestamps/speakers for a project. |
| `detect_viral_hooks` | `project_id`, `target_duration_seconds` | Runs `ViralHookDetector` to rank high-retention viral short candidates (`0–100` score). |
| `translate_captions` | `project_id`, `target_language_code` | Translates project captions and auto-switches to a script-appropriate font via `FontService`. |
| `apply_style_template` | `project_id`, `template_id` | Applies any of the 120 built-in CapStudio kinetic caption templates (`cap_popular_1`, `cap_boldStatement`, etc.). |
| `export_video` | `project_id`, `output_path`, `resolution`, `burn_subtitles` | Builds chunks and exports `.srt` and `.ass` subtitle scripts to validated local paths. |
| `auto_apply_magic_emojis` | `project_id`, `overwrite` | Runs `AutoEnhancementService.autoApplyAiEmojis` across project words and saves to Isar DB. |
| `auto_apply_magic_sfx` | `project_id`, `overwrite` | Runs `AutoEnhancementService.autoApplySfx` across project words and saves to Isar DB. |
| `remove_filler_words` | `project_id` | Detects and hides speech hesitations (`um`, `uh`, etc.) across 12+ languages. |
| `detect_speakers` | `project_id`, `speaker_count` | Runs `SpeakerDiarizationService` to attribute words to distinct speakers. |
| `generate_chapters` | `project_id` | Runs `ChapterMarkerService` and returns formatted YouTube timestamp chapters. |
| `get_b_roll_cues` | `project_id` | Suggests B-roll visual scene cues from spoken transcript keywords (`BRollSuggestionService`). |
| `attach_b_roll` | `project_id`, `keyword`, `start_sec`, `end_sec`, `asset_path` | Attaches a timeline `BRollClip` (with optional zoom/transition) to a project. |
| `list_b_rolls` | `project_id` | Lists attached `BRollClip` intervals and `CameraZoomCue` entries for a project. |
| `apply_color_grade` | `project_id`, `brightness`, `contrast`, `saturation`, `temperature` | Updates persistent `EditorExtendedPrefs` color grading values for a project. |
