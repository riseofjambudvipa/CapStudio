// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Live Caption Style Customizer Controls
// Module:      apps/capstudio_app/lib/features/studio/caption_style_customizer_controls.dart
// Purpose:     Stateless control builders (preview, font/weight selectors,
//              shadow chips, color swatches, animation chips, sliders, toggles)
//              for CaptionStyleCustomizerPanel.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero RenderFlex overflow.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

part of 'caption_style_customizer.dart';

Widget _buildCustomizerFontSelectors({
  required bool isMicro,
  required String fontFamily,
  required int fontWeightValue,
  required ValueChanged<String> onFontFamilyChanged,
  required ValueChanged<int> onFontWeightChanged,
}) {
  const List<int> weights = <int>[400, 500, 600, 700, 800, 900];
  final Widget fontDd = DropdownButtonFormField<String>(
    key: const ValueKey<String>('customizer_font_family_dropdown'),
    initialValue: fontFamily,
    isExpanded: true,
    dropdownColor: StudioTokens.bgWindow,
    style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 11.5),
    decoration: const InputDecoration(
      isDense: true,
      labelText: 'Font',
      contentPadding: EdgeInsets.symmetric(horizontal: 8, vertical: 6),
    ),
    items: kCustomizerFontFamilies
        .map((String f) => DropdownMenuItem<String>(value: f, child: Text(f, maxLines: 1, overflow: TextOverflow.ellipsis)))
        .toList(growable: false),
    onChanged: (String? v) {
      if (v != null) onFontFamilyChanged(v);
    },
  );
  final Widget weightDd = DropdownButtonFormField<int>(
    key: const ValueKey<String>('customizer_font_weight_dropdown'),
    initialValue: weights.contains(fontWeightValue) ? fontWeightValue : 800,
    isExpanded: true,
    dropdownColor: StudioTokens.bgWindow,
    style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 11.5),
    decoration: const InputDecoration(
      isDense: true,
      labelText: 'Weight',
      contentPadding: EdgeInsets.symmetric(horizontal: 8, vertical: 6),
    ),
    items: weights
        .map((int w) => DropdownMenuItem<int>(value: w, child: Text('$w', maxLines: 1, overflow: TextOverflow.ellipsis)))
        .toList(growable: false),
    onChanged: (int? v) {
      if (v != null) onFontWeightChanged(v);
    },
  );
  if (isMicro) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[fontDd, const SizedBox(height: 6), weightDd],
    );
  }
  return Row(
    children: <Widget>[
      Expanded(flex: 3, child: fontDd),
      const SizedBox(width: 6),
      Expanded(flex: 2, child: weightDd),
    ],
  );
}

Widget _buildCustomizerShadowChips({
  required CaptionShadowMode shadowMode,
  required ValueChanged<CaptionShadowMode> onSelected,
}) {
  const Map<CaptionShadowMode, String> labels = <CaptionShadowMode, String>{
    CaptionShadowMode.none: 'None',
    CaptionShadowMode.soft: 'Soft',
    CaptionShadowMode.hard: 'Hard',
    CaptionShadowMode.extrude3d: '3D',
  };
  return Wrap(
    spacing: 6,
    runSpacing: 6,
    children: CaptionShadowMode.values.map((CaptionShadowMode mode) {
      final bool active = mode == shadowMode;
      return InkWell(
        key: ValueKey<String>('customizer_shadow_mode_${mode.name}'),
        onTap: () => onSelected(mode),
        borderRadius: BorderRadius.circular(999),
        child: Container(
          padding: const EdgeInsets.symmetric(horizontal: 9, vertical: 4),
          decoration: BoxDecoration(
            color: active ? StudioTokens.accentAmber.withValues(alpha: 0.22) : Colors.white.withValues(alpha: 0.045),
            borderRadius: BorderRadius.circular(999),
            border: Border.all(color: active ? StudioTokens.accentAmber : StudioTokens.borderGlass, width: 0.85),
          ),
          child: Text(
            labels[mode]!,
            style: TextStyle(color: active ? StudioTokens.textPrimary : StudioTokens.textMuted, fontSize: 10.5, fontWeight: active ? FontWeight.w700 : FontWeight.w500),
          ),
        ),
      );
    }).toList(growable: false),
  );
}

Widget _buildCustomizerPreview({
  required ProCaptionStylePreset preset,
  required double fontScale,
  required CaptionAnimationPreset animationPreset,
  required bool autoSfx,
}) {
  return Container(
    key: const ValueKey<String>('customizer_live_preview'),
    padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 12),
    decoration: BoxDecoration(
      gradient: StudioTokens.stageBackdrop,
      borderRadius: BorderRadius.circular(14),
      border: Border.all(color: StudioTokens.borderSpecular, width: 0.9),
    ),
    child: Column(
      mainAxisSize: MainAxisSize.min,
      children: <Widget>[
        FittedBox(
          fit: BoxFit.scaleDown,
          child: LiveStyledCaptionText(preset: preset, words: const <String>['The', 'boy', 'slips'], activeIndex: 1, fontSize: 15 * fontScale.clamp(0.7, 1.5)),
        ),
        const SizedBox(height: 6),
        FittedBox(
          fit: BoxFit.scaleDown,
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: <Widget>[
              StudioBadgePill(label: animationPreset.label, accent: StudioTokens.accentCyan),
              if (autoSfx) ...<Widget>[
                const SizedBox(width: 6),
                const StudioBadgePill(label: 'Auto-SFX', accent: StudioTokens.accentViolet),
              ],
            ],
          ),
        ),
      ],
    ),
  );
}

Widget _buildCustomizerSwatches({
  required Color highlightColor,
  required ValueChanged<Color> onSelected,
}) {
  return Wrap(
    spacing: 8,
    runSpacing: 8,
    children: List<Widget>.generate(kCustomizerHighlightSwatches.length, (int idx) {
      final Color color = kCustomizerHighlightSwatches[idx];
      final bool active = color.toARGB32() == highlightColor.toARGB32();
      return InkWell(
        key: ValueKey<String>('customizer_color_$idx'),
        onTap: () => onSelected(color),
        borderRadius: BorderRadius.circular(999),
        child: Container(
          width: 24,
          height: 24,
          decoration: BoxDecoration(
            color: color,
            shape: BoxShape.circle,
            border: Border.all(color: active ? StudioTokens.accentCyan : Colors.white24, width: active ? 2.2 : 1.0),
          ),
          child: active ? Icon(Icons.check_rounded, size: 13, color: color.computeLuminance() > 0.5 ? Colors.black : Colors.white) : null,
        ),
      );
    }),
  );
}

Widget _buildCustomizerAnimationChips({
  required CaptionAnimationPreset animationPreset,
  required ValueChanged<CaptionAnimationPreset> onSelected,
}) {
  return Wrap(
    spacing: 6,
    runSpacing: 6,
    children: CaptionAnimationPreset.values.map((CaptionAnimationPreset p) {
      final bool active = p == animationPreset;
      return InkWell(
        key: ValueKey<String>('customizer_anim_${p.name}'),
        onTap: () => onSelected(p),
        borderRadius: BorderRadius.circular(999),
        child: Container(
          padding: const EdgeInsets.symmetric(horizontal: 9, vertical: 4),
          decoration: BoxDecoration(
            color: active ? StudioTokens.accentIndigo.withValues(alpha: 0.28) : Colors.white.withValues(alpha: 0.045),
            borderRadius: BorderRadius.circular(999),
            border: Border.all(color: active ? StudioTokens.accentCyan : StudioTokens.borderGlass, width: 0.85),
          ),
          child: Text(
            p.label,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(color: active ? StudioTokens.textPrimary : StudioTokens.textMuted, fontSize: 10.5, fontWeight: active ? FontWeight.w600 : FontWeight.w500),
          ),
        ),
      );
    }).toList(growable: false),
  );
}

Widget _buildCustomizerSlider(
  BuildContext context,
  String label,
  String valueLabel,
  Key sliderKey,
  double value,
  double min,
  double max,
  int divisions,
  ValueChanged<double> onChanged,
) {
  final StudioGlassTheme g = StudioGlassTheme.of(context);
  final Color ink = adaptiveAccentInk(context);
  return Column(
    crossAxisAlignment: CrossAxisAlignment.stretch,
    children: <Widget>[
      Row(
        children: <Widget>[
          Expanded(child: Text(label, maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: g.textSecondary, fontSize: 11, fontWeight: FontWeight.w600))),
          Text(valueLabel, style: TextStyle(color: ink, fontSize: 11, fontWeight: FontWeight.w600)),
        ],
      ),
      SliderTheme(
        data: SliderTheme.of(context).copyWith(
          trackHeight: 2.5,
          thumbShape: const RoundSliderThumbShape(enabledThumbRadius: 6),
          overlayShape: const RoundSliderOverlayShape(overlayRadius: 12),
        ),
        child: Semantics(
          label: label,
          value: valueLabel,
          child: Slider(
            key: sliderKey,
            value: value.clamp(min, max),
            min: min,
            max: max,
            divisions: divisions,
            activeColor: ink,
            inactiveColor: g.borderGlass,
            semanticFormatterCallback: (double v) => v.toStringAsFixed(1),
            onChanged: onChanged,
          ),
        ),
      ),
    ],
  );
}

Widget _buildCustomizerToggle(
  String label,
  IconData icon,
  Key switchKey,
  bool value,
  ValueChanged<bool> onChanged,
) {
  return Container(
    padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
    decoration: BoxDecoration(
      color: Colors.white.withValues(alpha: 0.04),
      borderRadius: BorderRadius.circular(10),
      border: Border.all(color: StudioTokens.borderGlass, width: 0.8),
    ),
    child: Row(
      children: <Widget>[
        Icon(icon, size: 14, color: StudioTokens.accentCyan),
        const SizedBox(width: 6),
        Expanded(child: Text(label, maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 11.5, fontWeight: FontWeight.w600))),
        Transform.scale(scale: 0.78, child: Switch(key: switchKey, value: value, activeThumbColor: StudioTokens.accentCyan, onChanged: onChanged)),
      ],
    ),
  );
}
