# Security Policy

## Supported Versions

| Version | Supported |
|---|---|
| `0.1.0` (active development) | Yes |

## Security Architecture & Built-In Defenses

CapStudio is designed around defense-in-depth for local media processing, untrusted project/subtitle/XML/LUT inputs, and optional network features:

- **SSRF & Cleartext Secret Protection**: Outbound URL validators (`capstudio-ingest`, `capstudio-trends`, `capstudio-ai-provider`) enforce strict authority parsing, reject `@` userinfo and trailing-dot bypasses, block loopback, RFC 1918 private ranges, link-local, CGNAT (`100.64.0.0/10`), and IPv6/IPv4-mapped private addresses, and never send Bearer tokens over cleartext HTTP to non-loopback hosts.
- **Secret Scrubbing (`SecretRedactor`)**: Mandatory pre-flight redaction strips API keys, Bearer tokens, emails, and local user paths before any opt-in outbound LLM or diagnostic payload leaves the device.
- **Bounded Parsers & DoS Guards**: Container readers enforce a `256 MiB` ceiling before loading into memory; 3D `.cube` LUT parsers bound table allocations; Rhai expression evaluators cap operation counts, call depth (`8`), and expression length (`4096` bytes) with NaN/inverted-bound panic guards.
- **Panic-Safe FFI Boundary**: Every `capstudio_*` C-ABI symbol wraps pointer validation and execution in `std::panic::catch_unwind` and frees Rust-allocated strings/buffers deterministically (`dhat` zero-leak verified).
- **WASM Plugin & Archive Isolation**: `.vskill` plugins run inside a zero-JIT `wasmi` sandbox with SHA-256 + Ed25519 signature verification, deterministic fuel traps, a `64 MiB` `ResourceLimiter`, and deny-by-default zero-network/zero-FS host capabilities. `.capstudio` and emoji pack archives enforce `typed-path` Zip-Slip rejection.
- **Zero-Advisory Supply Chain**: `cargo deny check` runs with `ignore = []` (zero suppressed `RUSTSEC` advisories) and strict Zero-GPL license enforcement.

## Reporting a Vulnerability

**Please do not report security vulnerabilities via public GitHub issues.**

1. Use GitHub's private **Security Advisories** workflow (`Security -> Advisories -> Report a vulnerability`) in this repository.
2. Include the affected crate or Flutter module, reproduction steps (or a minimal PoC input), and expected impact.
3. We aim to acknowledge reports within **72 hours** and provide a verified fix or mitigation plan promptly.
