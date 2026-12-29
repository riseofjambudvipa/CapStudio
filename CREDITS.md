# Credits & Third-Party Attributions

CapStudio is powered by permissively licensed, **Zero-GPL** open-source software and datasets (enforced automatically by `deny.toml`).

## Core Frameworks & Runtime
- **Rust** (`Apache-2.0` / `MIT`) — 34-crate deterministic media, DSP, shader, interchange, and AI engine.
- **Flutter & Dart** (`BSD-3-Clause`) — 6-platform UI framework (Android, iOS, macOS, Windows, Linux, Web).

## Graphics, Media, Audio & Interchange
- **`wgpu` & `naga`** (`Apache-2.0` / `MIT`) — Portable GPU compute/render pipeline and WGSL shader validation.
- **`shiguredo_mp4`** (`Apache-2.0`) — Pure-Rust streaming MP4 muxing, demuxing, and probing.
- **`symphonia`** (`MPL-2.0`) — Pure-Rust audio decoding and container demuxing.
- **`ebur128`** (`MIT`) — EBU R128 / ITU-R BS.1770 loudness and true-peak metering.
- **`fontique` & `kurbo`** (`Apache-2.0` / `MIT`) — Typography, script shaping metadata, and Bézier geometry.
- **`quick-xml`** (`MIT`) — Pure-Rust XML parsing/writing for FCPXML 1.11, IMF, BWF/iXML, and ADM/AXML.
- **`ssimulacra2` & `image-compare`** (`BSD-2-Clause` / `MIT`) — Perceptual visual quality and regression gates.

## Collaboration, Scripting, Storage & Sandboxing
- **`loro`** (`MIT`) — Local-first CRDT (`LoroTree`) for collaborative timeline and review-branch sync.
- **`rusqlite`** (`MIT`) — Embedded SQLite WAL project and settings persistence.
- **`wasmi`** (`Apache-2.0` / `MIT`) — Zero-JIT deterministic WebAssembly sandbox for `.vskill` plugins.
- **`petgraph` & `rhai`** (`Apache-2.0` / `MIT`) — Incremental DAG evaluation and sandboxed keyframe expressions.
- **`ureq` & `rustls`** (`Apache-2.0` / `MIT`) — Memory-safe TLS HTTP transport.

## Assets & Localization
- **Unicode CLDR** (`Unicode-3.0`) — 153-language offline emoji annotations and keyword search index.
- **Permissive Emoji & Font Packs** — Apache-2.0 / MIT / CC-BY / OFL-1.1 verified via SHA-256 `assets/asset_manifest.json`.
