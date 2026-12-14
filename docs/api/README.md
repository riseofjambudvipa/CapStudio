# CapStudio Software API Specification

Every subsystem in CapStudio communicates through `capstudio-api`.

## Core Contracts
- **`RationalTime`**: Canonical reduced rational (`num: i64, den: i64`, `den > 0`). Exact NTSC (`30000/1001`, `24000/1001`) and PAL/integer frame math with zero floating-point drift.
- **`TimelineCommand`**: Serializable enum (`AddTrack`, `AddClip`, `MoveClip`, `TrimClip`, `SplitClip`, `RemoveClip`, `BeginGroup`, `CommitGroup`, `Undo`, `Redo`).
- **`CommandBus` Trait**: Single entry point for UI, CLI, MCP, and AI agents.
- **`LlmProvider` Trait**: Uniform chat/tool-calling contract implemented by `OpenRouterProvider` (`:free` + BYOK) and `LocalOpenAiCompatibleProvider`.
- **`SecretRedactor` Trait**: Mandatory pre-flight scrubber for outbound cloud prompts.
