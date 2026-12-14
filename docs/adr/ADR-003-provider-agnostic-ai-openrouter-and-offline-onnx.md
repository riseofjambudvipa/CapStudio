# ADR-003: Provider-Agnostic AI (OpenRouter Free/BYOK + Local Offline ONNX)

- **Status:** Accepted
- **Date:** 2026-12-14

## Context
Creators need free-to-start AI video assistance (including OpenRouter `:free` models) as well as 100% offline privacy-first local models (Ollama/`llama.cpp`/ONNX) without vendor lock-in or leaking local secrets.

## Decision
1. Abstract all LLM backends behind the `LlmProvider` trait in `capstudio-api` and register concrete adapters in `capstudio-ai-provider`.
2. Ship first-class `OpenRouterProvider` (`https://openrouter.ai/api/v1`, supporting `:free` model routing and BYOK API keys) alongside `LocalOpenAiCompatibleProvider` (Ollama/`llama.cpp`).
3. Enforce mandatory `LocalSecretRedactor` scrubbing on all outbound cloud prompts before network transmission.

## Consequences
- Zero hardcoded model names or vendor lock-in.
- Users can start for free via OpenRouter or run 100% offline with identical Command Bus tool execution.
