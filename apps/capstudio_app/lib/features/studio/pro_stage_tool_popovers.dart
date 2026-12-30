// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:math' as math;
import 'package:material_ui/material_ui.dart';
import '../../core/theme/studio_glass.dart';

/// Immutable color-grading values for the studio stage preview (0.0–2.0).
class StageColorAdjustments {
  const StageColorAdjustments({this.brightness = 1.0, this.contrast = 1.0, this.saturation = 1.0, this.warmth = 1.0});
  final double brightness, contrast, saturation, warmth;
  static const StageColorAdjustments neutral = StageColorAdjustments();
  bool get isNeutral => brightness == 1.0 && contrast == 1.0 && saturation == 1.0 && warmth == 1.0;
  StageColorAdjustments copyWith({double? brightness, double? contrast, double? saturation, double? warmth}) =>
      StageColorAdjustments(
        brightness: brightness ?? this.brightness,
        contrast: contrast ?? this.contrast,
        saturation: saturation ?? this.saturation,
        warmth: warmth ?? this.warmth,
      );
  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is StageColorAdjustments && other.brightness == brightness && other.contrast == contrast && other.saturation == saturation && other.warmth == warmth;
  /// Builds a 4x5 RGBA color matrix combining brightness, contrast, saturation, and warmth.
  /// Returns `null` when all adjustments are neutral for zero-overhead bypass.
  ColorFilter? toColorFilter() {
    if (isNeutral) return null;
    final double b = brightness.clamp(0.0, 2.0);
    final double c = contrast.clamp(0.0, 2.0);
    final double s = saturation.clamp(0.0, 2.0);
    final double w = warmth.clamp(0.0, 2.0) - 1.0;
    final double invS = 1.0 - s;
    const double lr = 0.2126;
    const double lg = 0.7152;
    const double lb = 0.0722;
    final double rGain = b * c * (1.0 + w * 0.14);
    final double gGain = b * c;
    final double bGain = b * c * (1.0 - w * 0.14);
    final double offset = 128.0 * (1.0 - c);
    return ColorFilter.matrix(<double>[
      (lr * invS + s) * rGain, lg * invS * rGain, lb * invS * rGain, 0, offset,
      lr * invS * gGain, (lg * invS + s) * gGain, lb * invS * gGain, 0, offset,
      lr * invS * bGain, lg * invS * bGain, (lb * invS + s) * bGain, 0, offset,
      0, 0, 0, 1, 0,
    ]);
  }

  @override
  int get hashCode => Object.hash(brightness, contrast, saturation, warmth);
}

/// Compact bottom-left HUD badges indicating active Clean Audio or Color Grading.
class StageAudioColorStatusBadges extends StatelessWidget {
  const StageAudioColorStatusBadges({
    super.key,
    required this.cleanAudioEnabled,
    required this.colorAdjustments,
    this.compareSplitEnabled = false,
    this.onToggleCompareSplit,
  });

  final bool cleanAudioEnabled;
  final StageColorAdjustments colorAdjustments;
  final bool compareSplitEnabled;
  final VoidCallback? onToggleCompareSplit;

  @override
  Widget build(BuildContext context) {
    if (!cleanAudioEnabled && colorAdjustments.isNeutral) {
      return const SizedBox.shrink();
    }
    return Wrap(
      spacing: 6,
      runSpacing: 4,
      children: <Widget>[
        if (cleanAudioEnabled)
          const _StatusHudChip(
            key: ValueKey<String>('stage_clean_audio_badge'),
            icon: Icons.graphic_eq_rounded,
            label: 'Clean Audio',
            color: StudioTokens.accentMint,
          ),
        if (!colorAdjustments.isNeutral)
          const _StatusHudChip(
            key: ValueKey<String>('stage_color_grade_badge'),
            icon: Icons.tune_rounded,
            label: 'Color Graded',
            color: StudioTokens.accentAmber,
          ),
        if (!colorAdjustments.isNeutral && onToggleCompareSplit != null)
          Semantics(
            button: true,
            toggled: compareSplitEnabled,
            label: compareSplitEnabled ? 'Disable before and after split wipe' : 'Compare before and after color grade',
            child: Tooltip(
              message: 'Toggle Before/After Split Wipe',
              child: InkWell(
                key: const ValueKey<String>('stage_compare_wipe_toggle'),
                onTap: onToggleCompareSplit,
                borderRadius: BorderRadius.circular(999),
                child: _StatusHudChip(
                  icon: Icons.compare_rounded,
                  label: compareSplitEnabled ? 'Split On' : 'Compare',
                  color: compareSplitEnabled ? StudioTokens.accentCyan : StudioTokens.textPrimary,
                ),
              ),
            ),
          ),
      ],
    );
  }
}

class _StatusHudChip extends StatelessWidget {
  const _StatusHudChip({super.key, required this.icon, required this.label, required this.color});
  final IconData icon;
  final String label;
  final Color color;

  @override
  Widget build(BuildContext context) => Container(
    padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 3),
    decoration: BoxDecoration(
      color: Colors.black.withValues(alpha: 0.56),
      borderRadius: BorderRadius.circular(999),
      border: Border.all(color: color.withValues(alpha: 0.6), width: 0.8),
    ),
    child: Row(mainAxisSize: MainAxisSize.min, children: <Widget>[
      Icon(icon, size: 11, color: color),
      const SizedBox(width: 4),
      Text(label, style: TextStyle(color: color, fontSize: 9.5, fontWeight: FontWeight.w700)),
    ]),
  );
}

/// Horizontal floating pill bar rendered over the studio preview stage.
class ProStageFloatingToolsRow extends StatelessWidget {
  const ProStageFloatingToolsRow({
    super.key,
    required this.isTimelineVisible,
    required this.onToggleTimeline,
    required this.cleanAudioEnabled,
    required this.onCleanAudioChanged,
    required this.videoVolume,
    required this.onVideoVolumeChanged,
    required this.onAddMusic,
    required this.onThumbnailAction,
    required this.colorAdjustments,
    required this.onColorAdjustmentsChanged,
    required this.onAddBrandLogo,
    required this.onAddBrandText,
  });

  final bool isTimelineVisible;
  final VoidCallback onToggleTimeline;
  final bool cleanAudioEnabled;
  final ValueChanged<bool> onCleanAudioChanged;
  final double videoVolume;
  final ValueChanged<double> onVideoVolumeChanged;
  final VoidCallback onAddMusic;
  final ValueChanged<String> onThumbnailAction;
  final StageColorAdjustments colorAdjustments;
  final ValueChanged<StageColorAdjustments> onColorAdjustmentsChanged;
  final VoidCallback onAddBrandLogo;
  final VoidCallback onAddBrandText;

  static final RoundedRectangleBorder _menuShape = RoundedRectangleBorder(
    borderRadius: BorderRadius.circular(12),
    side: const BorderSide(color: StudioTokens.borderGlass),
  );

  @override
  Widget build(BuildContext context) {
    return SingleChildScrollView(
      scrollDirection: Axis.horizontal,
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: <Widget>[
          _StagePill(key: const Key('stage_pill_timeline'), icon: Icons.view_timeline_outlined, label: 'Timeline', active: isTimelineVisible, onTap: onToggleTimeline),
          const SizedBox(width: 8),
          _StagePill(key: const Key('stage_pill_audio'), icon: Icons.music_note_rounded, label: 'Audio', active: cleanAudioEnabled || videoVolume < 0.999, onTap: () => _showAudioDialog(context)),
          const SizedBox(width: 8),
          PopupMenuButton<String>(
            key: const Key('stage_pill_thumbnail'),
            tooltip: 'Thumbnail options',
            color: StudioTokens.bgWindow,
            shape: _menuShape,
            onSelected: onThumbnailAction,
            itemBuilder: (_) => const <PopupMenuEntry<String>>[
              PopupMenuItem<String>(value: 'create', child: _MenuItemLabel(Icons.auto_awesome_outlined, 'Create AI Thumbnail')),
              PopupMenuItem<String>(value: 'upload', child: _MenuItemLabel(Icons.upload_outlined, 'Upload Cover Image')),
              PopupMenuItem<String>(value: 'select_frame', child: _MenuItemLabel(Icons.crop_original_outlined, 'Select Current Frame')),
            ],
            child: const _StagePillShell(icon: Icons.image_outlined, label: 'Thumbnail'),
          ),
          const SizedBox(width: 8),
          PopupMenuButton<String>(
            key: const Key('stage_pill_more'),
            tooltip: 'More stage tools',
            color: StudioTokens.bgWindow,
            shape: _menuShape,
            onSelected: (String a) => a == 'colors' ? _showColorDialog(context) : (a == 'brand_logo' ? onAddBrandLogo() : onAddBrandText()),
            itemBuilder: (_) => const <PopupMenuEntry<String>>[
              PopupMenuItem<String>(value: 'colors', child: _MenuItemLabel(Icons.tune_rounded, 'Color Adjustments')),
              PopupMenuItem<String>(value: 'brand_logo', child: _MenuItemLabel(Icons.add_photo_alternate_outlined, 'Add Brand Logo')),
              PopupMenuItem<String>(value: 'brand_text', child: _MenuItemLabel(Icons.text_fields_rounded, 'Add Watermark Text')),
            ],
            child: _StagePillShell(icon: Icons.more_horiz_rounded, active: !colorAdjustments.isNeutral),
          ),
        ],
      ),
    );
  }

  Future<void> _showAudioDialog(BuildContext context) {
    bool clean = cleanAudioEnabled;
    double volume = videoVolume.clamp(0.0, 1.0);
    return showDialog<void>(
      context: context,
      builder: (BuildContext ctx) => StatefulBuilder(
        builder: (BuildContext ctx, StateSetter setState) => AlertDialog(
          backgroundColor: StudioTokens.bgWindow,
          insetPadding: const EdgeInsets.symmetric(horizontal: 12, vertical: 12),
          shape: _menuShape,
          title: const Text('Stage Audio', style: TextStyle(color: StudioTokens.textPrimary, fontSize: 16)),
          content: ConstrainedBox(
            constraints: const BoxConstraints(maxWidth: 300),
            child: SingleChildScrollView(
              child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: <Widget>[
                Row(
                  children: <Widget>[
                    const Expanded(child: Text('Clean Audio', style: TextStyle(color: StudioTokens.textSecondary, fontSize: 13))),
                    Switch(
                      key: const Key('stage_audio_clean_switch'),
                      value: clean,
                      activeThumbColor: StudioTokens.accentAmber,
                      onChanged: (bool v) { setState(() => clean = v); onCleanAudioChanged(v); },
                    ),
                  ],
                ),
                const SizedBox(height: 10),
                Row(
                  children: <Widget>[
                    const Expanded(child: Text('Video Volume', style: TextStyle(color: StudioTokens.textSecondary, fontSize: 13))),
                    Text(_formatDb(volume), style: const TextStyle(color: StudioTokens.accentCyan, fontSize: 12, fontWeight: FontWeight.w600)),
                  ],
                ),
                Semantics(
                  slider: true,
                  label: 'Video Volume',
                  value: _formatDb(volume),
                  child: Slider(
                    value: volume,
                    activeColor: StudioTokens.accentAmber,
                    inactiveColor: StudioTokens.borderGlass,
                    semanticFormatterCallback: _formatDb,
                    onChanged: (double v) { setState(() => volume = v); onVideoVolumeChanged(v); },
                  ),
                ),
                const SizedBox(height: 8),
                OutlinedButton.icon(
                  onPressed: () { Navigator.of(ctx).pop(); onAddMusic(); },
                  icon: const Icon(Icons.library_music_outlined, size: 16, color: StudioTokens.accentAmber),
                  label: const Text('Add Music', style: TextStyle(color: StudioTokens.textPrimary)),
                  style: OutlinedButton.styleFrom(side: const BorderSide(color: StudioTokens.borderGlass)),
                ),
              ],
            ),
            ),
          ),
          actions: <Widget>[
            TextButton(onPressed: () => Navigator.of(ctx).pop(), child: const Text('Done', style: TextStyle(color: StudioTokens.accentAmber))),
          ],
        ),
      ),
    );
  }

  Future<void> _showColorDialog(BuildContext context) {
    StageColorAdjustments draft = colorAdjustments;
    return showDialog<void>(
      context: context,
      builder: (BuildContext ctx) => StatefulBuilder(
        builder: (BuildContext ctx, StateSetter setState) {
          void update(StageColorAdjustments next) {
            setState(() => draft = next);
            onColorAdjustmentsChanged(next);
          }

          return AlertDialog(
            backgroundColor: StudioTokens.bgWindow,
            insetPadding: const EdgeInsets.symmetric(horizontal: 12, vertical: 12),
            shape: _menuShape,
            title: const Text('Color Adjustments', style: TextStyle(color: StudioTokens.textPrimary, fontSize: 16)),
            content: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 300),
              child: SingleChildScrollView(
                child: Column(
                mainAxisSize: MainAxisSize.min,
                children: <Widget>[
                  _ColorSlider('Brightness', draft.brightness, (double v) => update(draft.copyWith(brightness: v))),
                  _ColorSlider('Contrast', draft.contrast, (double v) => update(draft.copyWith(contrast: v))),
                  _ColorSlider('Saturation', draft.saturation, (double v) => update(draft.copyWith(saturation: v))),
                  _ColorSlider('Warmth', draft.warmth, (double v) => update(draft.copyWith(warmth: v))),
                ],
              ),
              ),
            ),
            actions: <Widget>[
              TextButton(onPressed: () => update(StageColorAdjustments.neutral), child: const Text('Reset', style: TextStyle(color: StudioTokens.textMuted))),
              TextButton(onPressed: () => Navigator.of(ctx).pop(), child: const Text('Done', style: TextStyle(color: StudioTokens.accentAmber))),
            ],
          );
        },
      ),
    );
  }

  static String _formatDb(double volume) {
    if (volume <= 0.0001) return '-∞ dB';
    final double db = 20.0 * (math.log(volume.clamp(0.0001, 1.0)) / math.ln10);
    return db >= -0.05 ? '0.0 dB' : '${db.toStringAsFixed(1)} dB';
  }
}

class _StagePill extends StatelessWidget {
  const _StagePill({super.key, required this.icon, required this.label, required this.onTap, this.active = false});
  final IconData icon;
  final String label;
  final VoidCallback onTap;
  final bool active;

  @override
  Widget build(BuildContext context) => Tooltip(
        message: label,
        child: Semantics(
          button: true,
          toggled: active,
          label: label,
          child: InkWell(onTap: onTap, borderRadius: BorderRadius.circular(20), child: _StagePillShell(icon: icon, label: label, active: active)),
        ),
      );
}

class _StagePillShell extends StatelessWidget {
  const _StagePillShell({required this.icon, this.label, this.active = false});
  final IconData icon;
  final String? label;
  final bool active;

  @override
  Widget build(BuildContext context) {
    final Color fg = active ? StudioTokens.accentAmber : StudioTokens.textSecondary;
    return Container(
      padding: EdgeInsets.symmetric(horizontal: label == null ? 10 : 12, vertical: 7),
      decoration: BoxDecoration(
        color: active ? StudioTokens.accentAmber.withValues(alpha: 0.16) : StudioTokens.bgWindow,
        borderRadius: BorderRadius.circular(20),
        border: Border.all(color: active ? StudioTokens.accentAmber : StudioTokens.borderGlass),
      ),
      child: Row(mainAxisSize: MainAxisSize.min, children: <Widget>[
        Icon(icon, size: 15, color: fg),
        if (label != null) ...<Widget>[
          const SizedBox(width: 6),
          Text(label!, style: TextStyle(color: active ? StudioTokens.textPrimary : fg, fontSize: 12, fontWeight: FontWeight.w500)),
        ],
      ]),
    );
  }
}

class _MenuItemLabel extends StatelessWidget {
  const _MenuItemLabel(this.icon, this.text);
  final IconData icon;
  final String text;

  @override
  Widget build(BuildContext context) => Row(mainAxisSize: MainAxisSize.min, children: <Widget>[
        Icon(icon, size: 16, color: StudioTokens.textSecondary),
        const SizedBox(width: 10),
        Text(text, style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 13)),
      ]);
}

class _ColorSlider extends StatelessWidget {
  const _ColorSlider(this.label, this.value, this.onChanged);
  final String label;
  final double value;
  final ValueChanged<double> onChanged;

  @override
  Widget build(BuildContext context) => Column(mainAxisSize: MainAxisSize.min, children: <Widget>[
        Row(children: <Widget>[
          Expanded(child: Text(label, style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 12))),
          Text('${(value * 100).round()}%', style: const TextStyle(color: StudioTokens.textMuted, fontSize: 12)),
        ]),
        Semantics(
          slider: true,
          label: label,
          value: '${(value * 100).round()}%',
          child: Slider(value: value.clamp(0.0, 2.0), min: 0.0, max: 2.0, activeColor: StudioTokens.accentAmber, inactiveColor: StudioTokens.borderGlass, semanticFormatterCallback: (double v) => '${(v * 100).round()}%', onChanged: onChanged),
        ),
      ]);
}
