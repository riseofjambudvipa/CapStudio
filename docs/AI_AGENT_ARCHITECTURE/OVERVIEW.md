# CapStudio AI Agent & Creator Intelligence Architecture

> [!NOTE]
> **STATUS: IMPLEMENTED & VERIFIED IN PRODUCTION (`v1.3.1`)**
>
> Core Creator AI & MCP components (`LocalMcpServerService`, `McpServerConfig`, `TranscriptAiEnrichmentService`, `AutoEnhancementService`, `ViralHookDetector`, `SpeakerDiarizationService`, `ChapterMarkerService`, `ContentToolsScreen`, and `ApiIntegrationsScreen`) are fully implemented in `lib/`.

## 1. Executive Summary

CapStudio is an offline-first, high-performance desktop, mobile, and web AI caption studio and video editor built with Flutter. This document defines the architecture connecting **On-Device AI (`whisper.cpp` & heuristic NLP)**, **Optional Cloud LLM Acceleration (BYOK)**, and the **Model Context Protocol (MCP)** inside CapStudio.

The AI architecture is organized around two pillars:
1. **Creator-Facing Video AI (`lib/core/video/`, `lib/features/editor/domain/`, `lib/features/tools/`)**:
   - **Magic Emojis & Magic SFX (`AutoEnhancementService`)**: 2-word viral bigram phrase detection (`kViralBigramEmojis`), curated viral creator keywords (`kViralCreatorKeywordEmojis`), semantic CLDR candidate scoring across **153 languages** (`4,498` emojis per language in `assets/emojis/langs/*.json`), and 53 studio SFX (`44` procedural `.wav` + `9` studio `.mp3` clips in `assets/sfx/`).
   - **AI Transcript Enrichment (`TranscriptAiEnrichmentService`)**: Supports OpenAI, Anthropic Claude, Groq, and OpenRouter (BYOK) with automatic offline multilingual fallback.
   - **16 Creator Content Tools (`ContentToolsScreen` & `ToolRunnerDialog`)**: Downloaders, MP3 extraction, title/description/hashtag/username generators, and local transcription across YouTube, Instagram, and TikTok.
2. **Embedded Model Context Protocol Server (`LocalMcpServerService`)**:
   - Runs an authenticated JSON-RPC 2.0 HTTP server on `http://127.0.0.1:56214/mcp` exposing **16 tools** enabling AI coding agents and automation clients to inspect projects, run viral hook analysis, translate captions, apply style templates, attach B-rolls, apply color grading, trigger Magic Emojis/SFX, and export sidecar subtitles.

## 2. Documentation Suite Index

See [`docs/README.md`](../README.md) for the complete 19-document engineering reference index.
