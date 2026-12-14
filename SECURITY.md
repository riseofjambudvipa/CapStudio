# CapStudio Security Policy

- **Local-First & Zero Telemetry:** No hidden analytics or unauthorized network calls.
- **Outbound Cloud Redaction:** Every prompt routed to OpenRouter or any BYOK cloud provider MUST pass through `LocalSecretRedactor` to strip API keys (`sk-or-*`, `sk-*`, `ghp_*`, bearer tokens) and local user paths.
- **Localhost MCP Hardening (`2026-07-28` Spec):** Stateless `POST`-only, strict `Host` (`127.0.0.1`/`[::1]`/`localhost`), mandatory `Origin` check (`403`), RFC 8707 CSPRNG bearer token, POSIX UDS in `0700` dir with `0600` socket permissions, Windows named pipe with owner-only SDDL DACL.
- **Sandboxed Expressions & Plugins:** `rhai` enforces `set_max_operations` and `set_allow_looping(false)`; `.vskill` bundles require Ed25519 signature verification.
