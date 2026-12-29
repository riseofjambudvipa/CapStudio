// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Live Caption Style Customizer Panel
// Module:      apps/capstudio_app/lib/features/studio/caption_style_customizer.dart
// Purpose:     Interactive controls for font family, font weight, font scale,
//              position Y, stroke width, shadow mode, background pill, uppercase,
//              animation preset, highlight color swatches, and Auto-SFX.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; zero RenderFlex overflow.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import '../editor/caption_style_registry.dart';
import '../editor/editor_studio_controller.dart';
import 'caption_style_cards.dart';

/// Curated creator highlight swatch palette for live caption customization.
const List<Color> kCustomizerHighlightSwatches = <Color>[
  Color(0xFFFFE600), Color(0xFF22D3EE), Color(0xFF10B981), Color(0xFFFF2E4C),
  Color(0xFFA855F7), Color(0xFFFB923C), Color(0xFFA3E635), Color(0xFFFFFFFF),
];

/// Curated offline caption font families matching v1.0 studio options.
const List<String> kCustomizerFontFamilies = <String>[
  'System Default', 'Montserrat', 'Inter', 'Bebas Neue',
  'Poppins', 'Playfair Display', 'JetBrains Mono',
];

/// Shadow style choices for live caption customization.
enum CaptionShadowMode { none, soft, hard, extrude3d }

/// Interactive caption style customizer synced to [EditorStudioController] or local state.
class CaptionStyleCustomizerPanel extends StatefulWidget {
  const CaptionStyleCustomizerPanel({
    super.key,
    required this.selectedPreset,
    this.controller,
    this.onPresetCustomized,
    this.onSaveCurrent,
  });

  final ProCaptionStylePreset selectedPreset;
  final EditorStudioController? controller;
  final ValueChanged<ProCaptionStylePreset>? onPresetCustomized;
  final VoidCallback? onSaveCurrent;

  @override
  State<CaptionStyleCustomizerPanel> createState() => _CaptionStyleCustomizerPanelState();
}

class _CaptionStyleCustomizerPanelState extends State<CaptionStyleCustomizerPanel> {
  double _localFontScale = 1.0;
  late double _localStrokeWidth;
  late bool _localUppercase;
  late bool _localAutoSfx;
  late CaptionAnimationPreset _animationPreset;
  late Color _highlightColor;
  String _fontFamily = kCustomizerFontFamilies.first;
  int _fontWeightValue = 800;
  double _positionY = 0.78;
  CaptionShadowMode _shadowMode = CaptionShadowMode.soft;
  bool _bgPillEnabled = false;

  @override
  void initState() {
    super.initState();
    _syncFromPreset(widget.selectedPreset);
  }

  @override
  void didUpdateWidget(covariant CaptionStyleCustomizerPanel oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.selectedPreset.id != widget.selectedPreset.id) {
      _syncFromPreset(widget.selectedPreset);
    }
  }

  void _syncFromPreset(ProCaptionStylePreset preset) {
    _localStrokeWidth = preset.strokeWidth;
    _localUppercase = preset.uppercase;
    _localAutoSfx = preset.hasSfx;
    _animationPreset = preset.animationPreset;
    _highlightColor = preset.highlightColor;
    _fontWeightValue = preset.fontWeight.value;
    _bgPillEnabled = preset.highlightBg != null;
  }

  double get _fontScale => widget.controller?.fontScale ?? _localFontScale;
  double get _strokeWidth => widget.controller?.strokeWidth ?? _localStrokeWidth;
  bool get _uppercase => widget.controller?.uppercase ?? _localUppercase;
  bool get _autoSfx => widget.controller?.autoFillSfx ?? _localAutoSfx;

  ProCaptionStylePreset _effectivePreset() => widget.selectedPreset.copyWith(
        highlightColor: _highlightColor,
        strokeWidth: _strokeWidth,
        uppercase: _uppercase,
        animationPreset: _animationPreset,
        hasSfx: _autoSfx,
      );

  void _emit() => widget.onPresetCustomized?.call(_effectivePreset());

  void _setFontScale(double v) {
    final double c = v.clamp(0.6, 2.0);
    if (widget.controller != null) {
      widget.controller!.setFontScale(c);
    } else {
      setState(() => _localFontScale = c);
    }
    _emit();
  }

  void _setStrokeWidth(double v) {
    final double c = v.clamp(0.0, 8.0);
    if (widget.controller != null) {
      widget.controller!.setStrokeWidth(c);
    } else {
      setState(() => _localStrokeWidth = c);
    }
    _emit();
  }

  void _setUppercase(bool v) {
    if (widget.controller != null) {
      widget.controller!.setUppercase(v);
    } else {
      setState(() => _localUppercase = v);
    }
    _emit();
  }

  void _setAutoSfx(bool v) {
    if (widget.controller != null) {
      widget.controller!.toggleAutoFillSfx(v);
    } else {
      setState(() => _localAutoSfx = v);
    }
    _emit();
  }

  void _resetAll() {
    widget.controller?.resetCustomizer();
    setState(() {
      _localFontScale = 1.0;
      _fontFamily = kCustomizerFontFamilies.first;
      _positionY = 0.78;
      _shadowMode = CaptionShadowMode.soft;
      _syncFromPreset(widget.selectedPreset);
    });
    _emit();
  }

  @override
  Widget build(BuildContext context) {
    final EditorStudioController? ctrl = widget.controller;
    return ctrl == null
        ? _buildContent(context)
        : AnimatedBuilder(animation: ctrl, builder: (BuildContext ctx, Widget? _) => _buildContent(ctx));
  }

  Widget _buildContent(BuildContext context) {
    final ProCaptionStylePreset previewPreset = _effectivePreset();
    return SingleChildScrollView(
      padding: const EdgeInsets.only(bottom: 8),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          _buildPreview(previewPreset),
          const SizedBox(height: 10),
          LayoutBuilder(builder: (_, BoxConstraints bc) => _buildFontSelectors(isMicro: bc.maxWidth < 190)),
          const SizedBox(height: 8),
          _buildSlider('Font Scale', '${(_fontScale * 100).round()}%', const ValueKey<String>('customizer_font_scale_slider'), _fontScale, 0.6, 2.0, 28, _setFontScale),
          const SizedBox(height: 6),
          _buildSlider('Position Y', '${(_positionY * 100).round()}%', const ValueKey<String>('customizer_position_y_slider'), _positionY, 0.10, 0.95, 17, (double v) {
            setState(() => _positionY = v);
            _emit();
          }),
          const SizedBox(height: 6),
          _buildSlider('Stroke Width', '${_strokeWidth.toStringAsFixed(1)}px', const ValueKey<String>('customizer_stroke_width_slider'), _strokeWidth, 0.0, 8.0, 32, _setStrokeWidth),
          const SizedBox(height: 6),
          const Text('Shadow Style', maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: StudioTokens.textSecondary, fontSize: 11, fontWeight: FontWeight.w600)),
          const SizedBox(height: 5),
          _buildShadowChips(),
          const SizedBox(height: 8),
          _buildToggle('Background Pill', Icons.rounded_corner_rounded, const ValueKey<String>('customizer_bg_pill_switch'), _bgPillEnabled, (bool v) {
            setState(() => _bgPillEnabled = v);
            _emit();
          }),
          const SizedBox(height: 6),
          _buildToggle('Uppercase', Icons.text_fields_rounded, const ValueKey<String>('customizer_uppercase_switch'), _uppercase, _setUppercase),
          const SizedBox(height: 6),
          _buildToggle('Auto-SFX', Icons.graphic_eq_rounded, const ValueKey<String>('customizer_auto_sfx_switch'), _autoSfx, _setAutoSfx),
          const SizedBox(height: 10),
          const Text('Highlight Color', maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: StudioTokens.textSecondary, fontSize: 11, fontWeight: FontWeight.w600)),
          const SizedBox(height: 6),
          _buildSwatches(),
          const SizedBox(height: 10),
          const Text('Animation Preset', maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: StudioTokens.textSecondary, fontSize: 11, fontWeight: FontWeight.w600)),
          const SizedBox(height: 6),
          _buildAnimationChips(),
          const SizedBox(height: 12),
          Wrap(
            alignment: WrapAlignment.end,
            spacing: 6,
            runSpacing: 6,
            children: <Widget>[
              if (widget.onSaveCurrent != null)
                FittedBox(
                  fit: BoxFit.scaleDown,
                  child: StudioGlassActionChip(
                    key: const ValueKey<String>('customizer_save_as_new_btn'),
                    icon: Icons.bookmark_add_outlined,
                    label: 'Save',
                    onTap: widget.onSaveCurrent!,
                  ),
                ),
              StudioGlassActionChip(
                key: const ValueKey<String>('customizer_reset_btn'),
                icon: Icons.restart_alt_rounded,
                label: 'Reset',
                onTap: _resetAll,
              ),
            ],
          ),
        ],
      ),
    );
  }

  Widget _buildFontSelectors({bool isMicro = false}) {
    const List<int> weights = <int>[400, 500, 600, 700, 800, 900];
    final Widget fontDd = DropdownButtonFormField<String>(
      key: const ValueKey<String>('customizer_font_family_dropdown'),
      initialValue: _fontFamily,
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
        if (v == null) return;
        setState(() => _fontFamily = v);
        _emit();
      },
    );
    final Widget weightDd = DropdownButtonFormField<int>(
      key: const ValueKey<String>('customizer_font_weight_dropdown'),
      initialValue: weights.contains(_fontWeightValue) ? _fontWeightValue : 800,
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
        if (v == null) return;
        setState(() => _fontWeightValue = v);
        _emit();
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

  Widget _buildShadowChips() {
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
        final bool active = mode == _shadowMode;
        return InkWell(
          key: ValueKey<String>('customizer_shadow_mode_${mode.name}'),
          onTap: () {
            setState(() => _shadowMode = mode);
            _emit();
          },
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

  Widget _buildPreview(ProCaptionStylePreset preset) {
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
            child: LiveStyledCaptionText(preset: preset, words: const <String>['The', 'boy', 'slips'], activeIndex: 1, fontSize: 15 * _fontScale.clamp(0.7, 1.5)),
          ),
          const SizedBox(height: 6),
          FittedBox(
            fit: BoxFit.scaleDown,
            child: Row(
              mainAxisSize: MainAxisSize.min,
              children: <Widget>[
                StudioBadgePill(label: _animationPreset.label, accent: StudioTokens.accentCyan),
                if (_autoSfx) ...<Widget>[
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

  Widget _buildSwatches() {
    return Wrap(
      spacing: 8,
      runSpacing: 8,
      children: List<Widget>.generate(kCustomizerHighlightSwatches.length, (int idx) {
        final Color color = kCustomizerHighlightSwatches[idx];
        final bool active = color.toARGB32() == _highlightColor.toARGB32();
        return InkWell(
          key: ValueKey<String>('customizer_color_$idx'),
          onTap: () {
            setState(() => _highlightColor = color);
            _emit();
          },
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

  Widget _buildAnimationChips() {
    return Wrap(
      spacing: 6,
      runSpacing: 6,
      children: CaptionAnimationPreset.values.map((CaptionAnimationPreset p) {
        final bool active = p == _animationPreset;
        return InkWell(
          key: ValueKey<String>('customizer_anim_${p.name}'),
          onTap: () {
            setState(() => _animationPreset = p);
            _emit();
          },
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

  Widget _buildSlider(String label, String valueLabel, Key sliderKey, double value, double min, double max, int divisions, ValueChanged<double> onChanged) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Row(
          children: <Widget>[
            Expanded(child: Text(label, maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 11, fontWeight: FontWeight.w600))),
            Text(valueLabel, style: const TextStyle(color: StudioTokens.accentCyan, fontSize: 11, fontWeight: FontWeight.w600)),
          ],
        ),
        SliderTheme(
          data: SliderTheme.of(context).copyWith(
            trackHeight: 2.5,
            thumbShape: const RoundSliderThumbShape(enabledThumbRadius: 6),
            overlayShape: const RoundSliderOverlayShape(overlayRadius: 12),
          ),
          child: Slider(key: sliderKey, value: value.clamp(min, max), min: min, max: max, divisions: divisions, activeColor: StudioTokens.accentCyan, inactiveColor: Colors.white12, onChanged: onChanged),
        ),
      ],
    );
  }

  Widget _buildToggle(String label, IconData icon, Key switchKey, bool value, ValueChanged<bool> onChanged) {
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
}
