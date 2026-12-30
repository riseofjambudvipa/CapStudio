// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';

/// Corner anchor for the stage brand logo and watermark overlay.
enum BrandOverlayCorner {
  topLeft('Top Left'),
  topRight('Top Right'),
  bottomLeft('Bottom Left'),
  bottomRight('Bottom Right');

  const BrandOverlayCorner(this.label);

  final String label;
}

/// Immutable configuration for stage brand logo and watermark overlays.
class StageBrandOverlayConfig {
  const StageBrandOverlayConfig({
    this.showLogo = false,
    this.logoText = '',
    this.showWatermark = false,
    this.watermarkText = '',
    this.opacity = 0.85,
    this.corner = BrandOverlayCorner.topRight,
  });

  static const StageBrandOverlayConfig empty = StageBrandOverlayConfig();

  final bool showLogo, showWatermark;
  final String logoText, watermarkText;
  final double opacity;
  final BrandOverlayCorner corner;

  bool get isActive =>
      (showLogo && logoText.trim().isNotEmpty) ||
      (showWatermark && watermarkText.trim().isNotEmpty);

  StageBrandOverlayConfig copyWith({
    bool? showLogo,
    String? logoText,
    bool? showWatermark,
    String? watermarkText,
    double? opacity,
    BrandOverlayCorner? corner,
  }) => StageBrandOverlayConfig(
    showLogo: showLogo ?? this.showLogo,
    logoText: logoText ?? this.logoText,
    showWatermark: showWatermark ?? this.showWatermark,
    watermarkText: watermarkText ?? this.watermarkText,
    opacity: opacity ?? this.opacity,
    corner: corner ?? this.corner,
  );

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      (other is StageBrandOverlayConfig &&
          other.showLogo == showLogo && other.logoText == logoText &&
          other.showWatermark == showWatermark && other.watermarkText == watermarkText &&
          other.opacity == opacity && other.corner == corner);

  @override
  int get hashCode =>
      Object.hash(showLogo, logoText, showWatermark, watermarkText, opacity, corner);
}

/// Preview canvas overlay layer rendering the brand logo pill and watermark badge.
class StageBrandOverlayLayer extends StatelessWidget {
  const StageBrandOverlayLayer({super.key, required this.config});

  final StageBrandOverlayConfig config;

  @override
  Widget build(BuildContext context) {
    if (!config.isActive) return const SizedBox.shrink();
    final bool isTop = config.corner == BrandOverlayCorner.topLeft ||
        config.corner == BrandOverlayCorner.topRight;
    final bool isRight = config.corner == BrandOverlayCorner.topRight ||
        config.corner == BrandOverlayCorner.bottomRight;
    final String logo = config.logoText.trim();
    final String watermark = config.watermarkText.trim();
    return PositionedDirectional(
      top: isTop ? 12 : null,
      bottom: isTop ? null : 12,
      start: isRight ? null : 12,
      end: isRight ? 12 : null,
      child: IgnorePointer(
        child: Opacity(
          opacity: config.opacity.clamp(0.15, 1.0),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: isRight ? CrossAxisAlignment.end : CrossAxisAlignment.start,
            children: <Widget>[
              if (config.showLogo && logo.isNotEmpty) _LogoPill(text: logo),
              if (config.showLogo && logo.isNotEmpty && config.showWatermark && watermark.isNotEmpty)
                const SizedBox(height: 6),
              if (config.showWatermark && watermark.isNotEmpty) _WatermarkBadge(text: watermark),
            ],
          ),
        ),
      ),
    );
  }
}

class _LogoPill extends StatelessWidget {
  const _LogoPill({required this.text});
  final String text;

  @override
  Widget build(BuildContext context) => Container(
    key: const Key('stage_brand_logo_overlay'),
    padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
    decoration: BoxDecoration(color: StudioTokens.cardElevated, borderRadius: BorderRadius.circular(20), border: Border.all(color: StudioTokens.borderAccent, width: 0.9)),
    child: Row(
      mainAxisSize: MainAxisSize.min,
      children: <Widget>[
        const Icon(Icons.verified_rounded, size: 13, color: StudioTokens.accentAmber),
        const SizedBox(width: 5),
        Flexible(child: Text(text, maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(fontSize: 11, fontWeight: FontWeight.w700, color: StudioTokens.textPrimary))),
      ],
    ),
  );
}

class _WatermarkBadge extends StatelessWidget {
  const _WatermarkBadge({required this.text});
  final String text;

  @override
  Widget build(BuildContext context) => Container(
    key: const Key('stage_watermark_overlay'),
    padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
    decoration: BoxDecoration(color: StudioTokens.bgCanvas.withValues(alpha: 0.72), borderRadius: BorderRadius.circular(6), border: Border.all(color: StudioTokens.borderGlass, width: 0.8)),
    child: Text(text, style: const TextStyle(fontSize: 10, fontWeight: FontWeight.w600, color: StudioTokens.textSecondary)),
  );
}

/// Opens the Obsidian Amber dialog to configure stage brand logo and watermark.
Future<StageBrandOverlayConfig?> showStageBrandOverlayDialog(
  BuildContext context, {
  required StageBrandOverlayConfig current,
  bool focusWatermark = false,
}) => showDialog<StageBrandOverlayConfig>(
  context: context,
  builder: (_) => _StageBrandOverlayDialog(initial: current, focusWatermark: focusWatermark),
);

class _StageBrandOverlayDialog extends StatefulWidget {
  const _StageBrandOverlayDialog({required this.initial, required this.focusWatermark});
  final StageBrandOverlayConfig initial;
  final bool focusWatermark;

  @override
  State<_StageBrandOverlayDialog> createState() => _StageBrandOverlayDialogState();
}

class _StageBrandOverlayDialogState extends State<_StageBrandOverlayDialog> {
  late bool _showLogo = widget.initial.showLogo;
  late bool _showWatermark = widget.initial.showWatermark;
  late double _opacity = widget.initial.opacity.clamp(0.15, 1.0);
  late BrandOverlayCorner _corner = widget.initial.corner;
  late final TextEditingController _logoCtrl = TextEditingController(text: widget.initial.logoText);
  late final TextEditingController _watermarkCtrl = TextEditingController(text: widget.initial.watermarkText);

  @override
  void dispose() {
    _logoCtrl.dispose();
    _watermarkCtrl.dispose();
    super.dispose();
  }

  InputDecoration _fieldDeco(String hint) => InputDecoration(
    hintText: hint,
    hintStyle: const TextStyle(color: StudioTokens.textMuted, fontSize: 12),
    filled: true,
    fillColor: StudioTokens.bgCanvas,
    contentPadding: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
    border: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: const BorderSide(color: StudioTokens.borderGlass)),
    enabledBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: const BorderSide(color: StudioTokens.borderGlass)),
    focusedBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(8), borderSide: const BorderSide(color: StudioTokens.accentAmber)),
  );

  void _reset() => setState(() {
    _showLogo = false;
    _showWatermark = false;
    _opacity = StageBrandOverlayConfig.empty.opacity;
    _corner = StageBrandOverlayConfig.empty.corner;
    _logoCtrl.clear();
    _watermarkCtrl.clear();
  });

  @override
  Widget build(BuildContext context) {
    return AlertDialog(
      key: const Key('stage_brand_overlay_dialog'),
      backgroundColor: StudioTokens.cardElevated,
      insetPadding: const EdgeInsets.symmetric(horizontal: 12, vertical: 12),
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(14), side: const BorderSide(color: StudioTokens.borderAccent)),
      title: const Text('Brand Logo & Watermark', style: TextStyle(fontSize: 15, fontWeight: FontWeight.w700, color: StudioTokens.textPrimary)),
      content: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: 360),
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: <Widget>[
              SwitchListTile(contentPadding: EdgeInsets.zero, dense: true, activeThumbColor: StudioTokens.accentAmber, title: const Text('Show Logo', style: TextStyle(fontSize: 12, color: StudioTokens.textPrimary)), value: _showLogo, onChanged: (bool v) => setState(() => _showLogo = v)),
              TextField(key: const Key('brand_logo_input'), controller: _logoCtrl, autofocus: !widget.focusWatermark, style: const TextStyle(fontSize: 12, color: StudioTokens.textPrimary), decoration: _fieldDeco('e.g. CapStudio')),
              const SizedBox(height: 10),
              SwitchListTile(contentPadding: EdgeInsets.zero, dense: true, activeThumbColor: StudioTokens.accentAmber, title: const Text('Show Watermark', style: TextStyle(fontSize: 12, color: StudioTokens.textPrimary)), value: _showWatermark, onChanged: (bool v) => setState(() => _showWatermark = v)),
              TextField(key: const Key('brand_watermark_input'), controller: _watermarkCtrl, autofocus: widget.focusWatermark, style: const TextStyle(fontSize: 12, color: StudioTokens.textPrimary), decoration: _fieldDeco('e.g. @capstudio')),
              const SizedBox(height: 12),
              Text('Opacity: ${(_opacity * 100).round()}%', style: const TextStyle(fontSize: 12, color: StudioTokens.textSecondary)),
              Semantics(
                slider: true,
                label: 'Brand overlay opacity',
                value: '${(_opacity * 100).round()}%',
                child: Slider(key: const Key('brand_opacity_slider'), value: _opacity, min: 0.15, max: 1.0, activeColor: StudioTokens.accentAmber, semanticFormatterCallback: (double v) => '${(v * 100).round()}%', onChanged: (double v) => setState(() => _opacity = v)),
              ),
              const Text('Corner', style: TextStyle(fontSize: 12, color: StudioTokens.textSecondary)),
              const SizedBox(height: 6),
              Wrap(spacing: 6, runSpacing: 6, children: BrandOverlayCorner.values.map((BrandOverlayCorner c) => ChoiceChip(key: Key('brand_corner_${c.name}'), label: Text(c.label, style: const TextStyle(fontSize: 11)), selected: _corner == c, selectedColor: StudioTokens.accentAmber.withValues(alpha: 0.28), backgroundColor: StudioTokens.bgCanvas, side: BorderSide(color: _corner == c ? StudioTokens.accentAmber : StudioTokens.borderGlass), onSelected: (_) => setState(() => _corner = c))).toList()),
            ],
          ),
        ),
      ),
      actions: <Widget>[
        TextButton(onPressed: _reset, child: const Text('Reset', style: TextStyle(color: StudioTokens.textMuted))),
        TextButton(onPressed: () => Navigator.of(context).pop(), child: const Text('Cancel', style: TextStyle(color: StudioTokens.textSecondary))),
        FilledButton(key: const Key('brand_overlay_apply_btn'), style: FilledButton.styleFrom(backgroundColor: StudioTokens.accentAmber, foregroundColor: Colors.black), onPressed: () => Navigator.of(context).pop(StageBrandOverlayConfig(showLogo: _showLogo, logoText: _logoCtrl.text.trim(), showWatermark: _showWatermark, watermarkText: _watermarkCtrl.text.trim(), opacity: _opacity.clamp(0.15, 1.0), corner: _corner)), child: const Text('Apply')),
      ],
    );
  }
}
