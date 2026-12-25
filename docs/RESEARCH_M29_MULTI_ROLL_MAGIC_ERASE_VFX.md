# CapStudio M29–M31 Deep Research: Multi-Roll Director (A/B/C/V/S-Roll), Temporal Magic Erase, Viral Effects & Pro Creator Parity

> **License Firewall:** 100% Clean-Room `Apache-2.0` / `MIT` / `BSD` / `CC0`. Zero GPL/AGPL/LGPL and zero Non-Commercial (`CC-BY-NC`, `NTU S-Lab 1.0 NC`, Places2-NC) weights or crates.  
> **Scope:** Synthesizes 10 parallel research & codebase-audit tracks covering Multi-Roll editorial grammar, Temporal Magic Erase, WGSL Viral FX, Pro Transitions & Speed Ramps, Background/Sky/Depth FX, Face Retouch & Auto-Reframe, V-Roll Motion Graphics, S-Roll Auto-Foley & Voice FX, Flutter Creator UX, and M29–M31 Architecture.

---

## 1. Multi-Roll Editorial Grammar (`A/B/C/V/S-Roll` + `J/L-Cuts`)

- **Empirical B-Roll Sweet Spot:** Controlled A/B testing (`> 5,000` views per arm, [VidRush](https://vidrush.ai/blog/what-is-b-roll)) shows `0%` B-roll yields `66.25%` retention, **`40%` B-roll yields `83.75%` (`+17.5 pp` peak)**, and `70%` B-roll drops back to `73.75%` (`-10 pp`). Classic documentary grammar similarly balances `60%` A-roll / `40%` B-roll ([Descript](https://www.descript.com/blog/article/using-b-roll-a-beginners-guide)).
- **Short-Form Pattern Interrupts:** Vertical Reels/Shorts/TikTok require a visual pattern interrupt every `3–5 s`, with `~85%` of mobile viewers starting muted ([JoySpace](https://joyspace.ai/pattern-interrupt-reset-attention-span)).
- **J-Cut & L-Cut Audio Overlaps:** Standard narrative overlap is `0.5–3.0 s` (`150–350 ms` for rapid vertical shorts), paired with `2–4` frame equal-power micro-fades to eliminate clicks ([Domer](https://domer.io/blog/free-video-editors-transition-effects-guide)).
- **5-Lane CapStudio Model (Shipped in `M29.1`):**
  - **A-Roll:** Primary speaker/narrative spine.
  - **B-Roll:** Contextual cutaway visual coverage targeting `20–55%` (optimal `40%`) ratio.
  - **C-Roll:** Reaction close-ups, punch-in zooms, or alternate camera angles.
  - **V-Roll:** Kinetic motion graphics, stat cards, callouts, PiP, and safe-zone HUD overlays.
  - **S-Roll:** 3-layer sound design (`-26 dB` ambient bed, `-18 dB` foley, `-12..-14 dB` risers/whooshes/impacts, `12 kHz` mobile-speaker LPF; [Soundex 2026](https://soundex.top/blog/best-free-sound-effects-for-video-editing)).

---

## 2. Temporal Magic Erase & Commercial-Safe Inpainting (`M29.2`)

- **Banned Non-Commercial Models:** `ProPainter` (NTU S-Lab 1.0 NC), `E2FGVI` (CC BY-NC 4.0), and `LaMa big-lama` weights (unresolved Places2/NC issue [advimman/lama#366](https://github.com/advimman/lama/issues/366)) are permanently blocked by CapStudio's SPDX firewall.
- **Clean-Room Apache-2.0 Architecture (Shipped in `crates/capstudio-vfx/src/magic_erase.rs`):**
  1. Rasterize user brush strokes (capsule SDF) or bounding boxes into a binary mask.
  2. Reject temporal neighbor frames across hard scene cuts (`scene_cut_threshold`).
  3. Match lighting across frames via unmasked collar photometric gain/bias normalization (`[0.5, 2.0]` gain clamp).
  4. Propagate clean temporal pixels from unmasked neighbor frames; fall back to pure-Rust Telea (2004) Fast-Marching Method (`M26.2`) for residual occluded holes.
  5. Composite with core-preserving feathered seam (`alpha = 1.0` inside core mask -> zero occluder bleed-through; linear ramp only on outer feather ring).

---

## 3. Viral Effects WGSL Pack (`M29.3`) & Pro Transitions / Speed Ramps (`M30`)

- **Existing CapStudio Shaders:** Halation, Film Grain, Vignette, Radial CA (`film_emulation.wgsl`), Lens Distortion (`lens_distortion.wgsl`), 4 GPU transitions (`Crossfade`, `DirectionalWipe`, `ZoomBlur`, `WhipPan`), and Horn–Schunck `optical_flow.wgsl` (scheduled for sRGB->linear fix in `M30`).
- **Shipped in `M29.3` (`crates/capstudio-shaders/src/wgsl/viral_fx_pack.wgsl` + `viral_fx_pack.rs`):**
  - 10 missing viral creator FX in a single `naga 31`-validated WGSL compute pass + deterministic CPU oracle with exact `0-LSB` identity bypass:
    1. VHS / CRT Scanlines & Tracking Wobble
    2. Digital Cyber Glitch Block Offset
    3. Eiserloh Camera Shake (`trauma²` harmonic jitter)
    4. Ghost / Motion Echo Trail
    5. Neon Sobel Edge Glow
    6. Prism Kaleidoscope Fold
    7. Pixelate / Mosaic Privacy Censor
    8. Dreamy Orton Soft-Focus Bloom
    9. Directional RGB Chromatic Split
    10. Duotone / Posterize + CRT Aperture Grille
  - 9 curated presets (`VhsRetro`, `CyberGlitch`, `HandheldShake`, `NeonSynthwave`, `DreamyOrton`, `PrismTrip`, `CensorMosaic`, `DuotoneNoir`, `ViralHyperPop`).
- **Scheduled for `M30`:** 8 missing GPU transitions (`ZoomThrough`, `GlitchCut`, `LumaMatteWipe`, `LightLeakFlash`, `SpinSwirl`, `SplitSlide`, `InkBleed`, `MatchCut`) using 48-byte aligned `TransitionUniforms`, plus `speed_ramp.rs` (`Montage`, `HeroTime`, `Bullet`, `JumpCut`, `FlashIn`, `FlashOut`, `SCurve`, `Boomerang`).

---

## 4. V-Roll Safe Zones, S-Roll Audio & Commercial-Safe ML (`M30–M31`)

- **Strict 9:16 Cross-Platform Safe Zone (`1080×1920`):** `top 288 px, bottom 672 px, left 120 px, right 300 px` (`y = 0.150..0.650`). `M30` fixes legacy caption/overlay placement in `capstudio-templates/src/engine.rs` (`y = 0.72..0.88` overlap with Reels/Shorts HUD).
- **S-Roll Voice FX & Foley (`M30`):** Pure-Rust `voice_fx.rs` (Podcast Warm, Radio/Walkie-Talkie, Telephone, Robot Ring-Mod, Deep Pitch, Chipmunk) and `sroll_foley.rs` (procedural whoosh/riser/impact envelopes aligned to timeline cuts).
- **Background FX, Face Retouch & Auto-Reframe (`M31`):**
  - Commercial-safe ONNX registry additions: `MODNet` (`Apache-2.0`), `BiRefNet v1` (`MIT`), `BEN2` (`MIT`), `SkySeg` (`MIT`, [JianyuanWang/skyseg](https://huggingface.co/JianyuanWang/skyseg)), `Depth Anything V2 Small` & `Video Depth Anything Small` (`Apache-2.0`; Base/Large/Giant CC-BY-NC permanently banned), `OpenCV YuNet` + `MediaPipe Face Landmarker` (`Apache-2.0`).
  - Pure CPU/WGSL path: foreground color decontamination + light-wrap + depth bokeh + Guided-filter Frequency Separation (`α_tex >= 0.65` natural skin texture preservation) + `OneEuroFilter` Auto-Reframe.

---

## 5. Shipped M29 Deliverables & M30–M31 Scheduled Roadmap

| Milestone | Scope | C-ABI Symbols | Creator Tools | Status |
| :--- | :--- | :---: | :---: | :---: |
| **M29** | Multi-Roll Director (`A/B/C/V/S` + `J/L-Cuts`), Temporal Magic Erase, Viral FX 10-FX WGSL Pack, `114/114` FFI, `30` Tools, CLI, `dhat-heap` zero-leak | `111 -> 114` (`#112–#114`) | `24 -> 30` | **Complete (`6/6`)** |
| **M30** | 8 Pro GPU Transitions + `speed_ramp.rs` + `optical_flow` linear-light fix + V-Roll 9:16 Safe-Zone fix + `voice_fx.rs` & `sroll_foley.rs` + Flutter Transitions Gallery v2 | `114 -> 119` | `30 -> 34` | **Complete (`5/5`)** |
| **M31** | Background Color Decontamination + Light-Wrap + Depth Bokeh + Frequency-Separation Face Retouch + `OneEuroFilter` Auto-Reframe + Interactive Brush Canvas + `< 450 LOC` Watchlist Polish | `119 -> 124` | `34 -> 38` | **Complete (`5/5`)** |
