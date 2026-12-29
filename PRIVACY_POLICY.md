# Privacy Policy

CapStudio is built on a **Local-First, Zero-Silent-Telemetry** architecture (`ADR-004`). Your projects, timelines, media files, captions, and voice recordings stay on your device by default.

## Core Privacy Commitments

1. **Zero Silent Telemetry**: CapStudio does not embed analytics SDKs, ad trackers, crash-upload daemons, or background usage beacons.
2. **Local Media & SQLite WAL Storage**: All video, audio, subtitle, and project database files (`projects.db`) are processed and stored locally on your device (or in browser memory/OPFS on Web).
3. **Opt-In Cloud AI (BYOK) with Secret Redaction**: AI features work offline first. If you explicitly configure an external provider (such as OpenRouter BYOK), outbound prompts pass through `SecretRedactor` to strip API keys, Bearer tokens, emails, and local user paths before transmission.
4. **Opt-In Diagnostics Only**: Bug reports (`capstudio-diagnostics`) are never transmitted automatically. You explicitly review the redacted Markdown report before choosing to export it locally or open a pre-filled GitHub issue.
5. **Localhost-Only MCP Server**: The optional MCP server binds strictly to `127.0.0.1` (loopback) and requires explicit user approval on RFC 6902 diff previews before mutating any project.

## Platform Permissions Matrix

CapStudio requests only the permissions required for user-initiated media workflows:

| Platform | Permission | Purpose |
|---|---|---|
| **Android** | `READ_MEDIA_VIDEO`, `READ_MEDIA_IMAGES`, `READ_MEDIA_AUDIO`, `READ_MEDIA_VISUAL_USER_SELECTED`, `READ_EXTERNAL_STORAGE` (API <= 32) | Importing user-selected media clips and saving exported videos/subtitles |
| **Android** | `RECORD_AUDIO` | Recording voiceovers and live voice teleprompter input |
| **Android** | `INTERNET` | Optional user-initiated BYOK AI requests, RSS trend fetch, or publishing |
| **iOS / macOS** | `NSPhotoLibraryUsageDescription` / `NSPhotoLibraryAddUsageDescription` | Importing photos/videos and saving rendered exports |
| **iOS / macOS** | `NSMicrophoneUsageDescription` | Recording voiceovers and audio narration |
| **iOS / macOS** | `NSCameraUsageDescription` | Capturing video clips directly into the studio |

## Data Retention & Deletion

Because CapStudio does not operate user accounts or central cloud storage for your projects, deleting your local project files or uninstalling the application permanently removes all local data.
