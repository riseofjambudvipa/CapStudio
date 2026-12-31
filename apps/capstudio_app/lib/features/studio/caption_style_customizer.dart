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
import '../../core/theme/studio_glass_theme.dart';
import '../editor/caption_style_registry.dart';
import '../editor/editor_studio_controller.dart';
import 'caption_style_cards.dart';

part 'caption_style_customizer_controls.dart';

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
          _buildCustomizerPreview(
            preset: previewPreset,
            fontScale: _fontScale,
            animationPreset: _animationPreset,
            autoSfx: _autoSfx,
          ),
          const SizedBox(height: 10),
          LayoutBuilder(
            builder: (_, BoxConstraints bc) => _buildCustomizerFontSelectors(
              isMicro: bc.maxWidth < 190,
              fontFamily: _fontFamily,
              fontWeightValue: _fontWeightValue,
              onFontFamilyChanged: (String v) {
                setState(() => _fontFamily = v);
                _emit();
              },
              onFontWeightChanged: (int v) {
                setState(() => _fontWeightValue = v);
                _emit();
              },
            ),
          ),
          const SizedBox(height: 8),
          _buildCustomizerSlider(context, 'Font Scale', '${(_fontScale * 100).round()}%', const ValueKey<String>('customizer_font_scale_slider'), _fontScale, 0.6, 2.0, 28, _setFontScale),
          const SizedBox(height: 6),
          _buildCustomizerSlider(context, 'Position Y', '${(_positionY * 100).round()}%', const ValueKey<String>('customizer_position_y_slider'), _positionY, 0.10, 0.95, 17, (double v) {
            setState(() => _positionY = v);
            _emit();
          }),
          const SizedBox(height: 6),
          _buildCustomizerSlider(context, 'Stroke Width', '${_strokeWidth.toStringAsFixed(1)}px', const ValueKey<String>('customizer_stroke_width_slider'), _strokeWidth, 0.0, 8.0, 32, _setStrokeWidth),
          const SizedBox(height: 6),
          const Text('Shadow Style', maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: StudioTokens.textSecondary, fontSize: 11, fontWeight: FontWeight.w600)),
          const SizedBox(height: 5),
          _buildCustomizerShadowChips(
            shadowMode: _shadowMode,
            onSelected: (CaptionShadowMode mode) {
              setState(() => _shadowMode = mode);
              _emit();
            },
          ),
          const SizedBox(height: 8),
          _buildCustomizerToggle('Background Pill', Icons.rounded_corner_rounded, const ValueKey<String>('customizer_bg_pill_switch'), _bgPillEnabled, (bool v) {
            setState(() => _bgPillEnabled = v);
            _emit();
          }),
          const SizedBox(height: 6),
          _buildCustomizerToggle('Uppercase', Icons.text_fields_rounded, const ValueKey<String>('customizer_uppercase_switch'), _uppercase, _setUppercase),
          const SizedBox(height: 6),
          _buildCustomizerToggle('Auto-SFX', Icons.graphic_eq_rounded, const ValueKey<String>('customizer_auto_sfx_switch'), _autoSfx, _setAutoSfx),
          const SizedBox(height: 10),
          const Text('Highlight Color', maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: StudioTokens.textSecondary, fontSize: 11, fontWeight: FontWeight.w600)),
          const SizedBox(height: 6),
          _buildCustomizerSwatches(
            highlightColor: _highlightColor,
            onSelected: (Color color) {
              setState(() => _highlightColor = color);
              _emit();
            },
          ),
          const SizedBox(height: 10),
          const Text('Animation Preset', maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: StudioTokens.textSecondary, fontSize: 11, fontWeight: FontWeight.w600)),
          const SizedBox(height: 6),
          _buildCustomizerAnimationChips(
            animationPreset: _animationPreset,
            onSelected: (CaptionAnimationPreset p) {
              setState(() => _animationPreset = p);
              _emit();
            },
          ),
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

}
