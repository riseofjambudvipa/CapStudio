# CapStudio — Defect Prevention & Anti-Pattern Registry

Every rule here exists because of real defects observed in legacy video editors or verified in CapStudio R&D waves.

## 1. Timeline & Undo/Redo Anti-Patterns (Never Repeat)
- **Banned:** Floating-point (`f64`/`f32`) timestamps on timeline clips (causes cumulative 29.97/23.976 fps drift and frame-boundary tears). **Required:** Exact `RationalTime` (`i64` numerator / `i64` denominator).
- **Banned:** Ad-hoc mutable undo arrays in Flutter UI state. **Required:** Atomic grouped transactions in `capstudio-timeline` so multi-step AI turns undo/redo in 1 click without partial state corruption.

## 2. Flutter & Micro-Screen Anti-Patterns
- **Banned:** Unbounded `ImageCache` on 2–3 GB RAM Android phones. **Required:** Cap `PaintingBinding.instance.imageCache.maximumSizeBytes = 50 << 20` and `maximumSize = 200` before `runApp()`.
- **Banned:** Deprecated `WillPopScope`, hardcoded pixel widths without `LayoutBuilder`/`Flexible`/`Wrap`, or ignoring `flutter analyze` info/warnings. **Required:** `PopScope`, `MediaQuery.withClampedTextScaling`, and `flutter analyze --fatal-infos --fatal-warnings` returning 0 issues.

## 3. Zero-GPL & Dependency Traps
- **Banned:** GPL / LGPL / AGPL / CC-BY-NC / Stability Community License / PolyForm NC crates or models (e.g., `evalexpr`, `vst3-sys`, `nih-plug`, `zenquant`, `imagequant`, `mupdf`, `poppler`, `vid.stab`, `gyroflow`, `RicherMans/CED`).
- **Banned:** Unmaintained or vulnerable crates (`ttf-parser`, `smartstring`). Always check `deny.toml`.
