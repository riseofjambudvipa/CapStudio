# CapStudio Security & Privacy Policy

- **Zero Silent Telemetry:** CapStudio never sends background analytics, usage metrics, or automatic crash uploads.
- **Opt-In Anonymous GitHub Bug Reports:** If a user explicitly chooses to report an error or crash, CapStudio builds a redacted diagnostic bundle via `LocalSecretRedactor` (stripping API keys, tokens, OS usernames, home paths, and project filenames), displays the full text for user inspection, and opens a pre-filled GitHub Issue URL or saves a local log file.
- **Outbound Cloud Redaction:** Every prompt routed to OpenRouter or any BYOK cloud provider MUST pass through `LocalSecretRedactor` before leaving the device.
- **Localhost MCP Hardening (`2026-07-28` Spec):** Stateless `POST`-only, strict `Host` (`127.0.0.1`/`[::1]`/`localhost`), mandatory `Origin` check (`403`), RFC 8707 CSPRNG bearer token, POSIX UDS in `0700` dir with `0600` socket permissions, Windows named pipe with owner-only SDDL DACL.
- **Sandboxed Expressions & Plugins:** `rhai` enforces `set_max_operations` and `set_allow_looping(false)`; `.vskill` bundles require Ed25519 signature verification.
