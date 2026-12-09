# Styles Panel, 120 Kinetic Presets, Brand Kits & Plugins

## 1. Transparent Searchable `StylePanel` (`lib/features/editor/presentation/widgets/panels/style_panel.dart`)

The Styles tab uses a transparent, low-clutter layout with a pinned header and live template previews (`StyleCardPreview`):
1. **Pinned Header Bar**:
   - **Action Strip**: Transparent ghost `Customize` button (opens `StyleCustomizerView` in one click) plus `Save Current`, `Brand Kits`, `Community`, `Plugins`, `Import`, and `Export` chips.
   - **Live Search Field**: Filters across all 120 built-in templates and saved custom presets by template name, font family, category, or animation mode, with a live matching count indicator.
   - **Category Tabs**: Transparent capsule filters (`All`, `Popular`, `Dynamic`, `Music`, `Progress`, `Standard`, `Fantasy`, `Cinema`, `Text Effect`, `Custom`).
2. **Transparent Style Grid & Modifiers**:
   - **Compact 2-Column / 3-Column Grid**: Displays `StyleCardPreview` tiles (`2` columns on standard desktop sidebars `< 520px`, `3` columns on wider drawers `>= 520px`) with clean sample text (`The boy slips`), soft theme-adaptive contrast washes when needed, and full template labels placed cleanly below each tile.
   - **`TEXT LABELS & GLASS BADGES`**: 39 `TextLabelType` overlays and editable custom badge copy.
   - **`VIDEO SHADOWS & GRADIENTS`**: 72 video vignette and gradient overlay presets (`kCapVideoShadows`).
   - **`MY SAVED PRESETS`**: Custom `.cappreset`/`.json` presets and `CustomThemeStudioView` builder.

## 2. `StyleCustomizerView` (`lib/features/editor/presentation/widgets/panels/style_panel/style_customizer_view.dart`)

Tapping **`Customize`** or tapping an already-active style card opens `StyleCustomizerView`:
- `FontSettingsSection`: Font family selector (`FontService`), font size, weight, text transform (`UPPERCASE`, `lowercase`, `Title Case`), letter spacing, line height, and words-per-line chunking.
- `PositionSettingsSection`: Vertical (`top %`) and horizontal (`left %`) canvas alignment with magnetic keyline snapping.
- `ColorSettingsSection`: Base text color and 3-role active word highlight colors (`mainColor`, `secondColor`, `thirdColor`) + highlight background pill toggle.
- `BorderSettingsSection`: Kinetic animation, stroke thickness (`none`, `thin`, `medium`, `thick`), drop shadow (`none`, `soft`, `hard`, `neon`, `extruded_3d`), and caption background box.
- `RetentionBarSection`: Animated top/bottom progress bar with gradient, glow, and height controls.
