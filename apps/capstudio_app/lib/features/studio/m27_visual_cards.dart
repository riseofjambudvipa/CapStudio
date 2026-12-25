// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_glass.dart';

/// Shared helper to build responsive, overflow-free M27 Liquid Glass cards.
Widget buildM27GlassShell({
  required Key cardKey,
  required Key actionKey,
  required String semanticsLabel,
  required String title,
  required String subtitle,
  required String actionLabel,
  required String statusLine,
  required bool usedNativeFfi,
  required VoidCallback onRun,
  required List<Widget> controls,
}) {
  return Semantics(
    container: true,
    label: semanticsLabel,
    child: StudioGlassPanel(
      key: cardKey,
      padding: const EdgeInsets.all(10),
      child: LayoutBuilder(
        builder: (BuildContext context, BoxConstraints constraints) {
          final bool micro = constraints.maxWidth < 180;
          return Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            mainAxisSize: MainAxisSize.min,
            children: <Widget>[
              Text(
                title,
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  color: StudioTokens.textPrimary,
                  fontSize: micro ? 11 : 13,
                  fontWeight: FontWeight.w700,
                ),
              ),
              if (!micro) ...<Widget>[
                const SizedBox(height: 2),
                Text(
                  subtitle,
                  maxLines: 2,
                  overflow: TextOverflow.ellipsis,
                  style: const TextStyle(
                    color: StudioTokens.textSecondary,
                    fontSize: 10.5,
                  ),
                ),
              ],
              const SizedBox(height: 6),
              ...controls,
              const SizedBox(height: 6),
              SizedBox(
                width: double.infinity,
                child: FilledButton(
                  key: actionKey,
                  onPressed: onRun,
                  style: FilledButton.styleFrom(
                    backgroundColor: StudioTokens.accentCyan,
                    foregroundColor: Colors.black,
                    padding: EdgeInsets.symmetric(
                      horizontal: micro ? 6 : 12,
                      vertical: micro ? 6 : 8,
                    ),
                  ),
                  child: Text(
                    actionLabel,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      fontSize: micro ? 10 : 12,
                      fontWeight: FontWeight.w700,
                    ),
                  ),
                ),
              ),
              const SizedBox(height: 6),
              Text(
                statusLine,
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  color: usedNativeFfi
                      ? StudioTokens.accentMint
                      : StudioTokens.textSecondary,
                  fontSize: micro ? 9.5 : 10.5,
                  fontWeight: FontWeight.w600,
                ),
              ),
            ],
          );
        },
      ),
    ),
  );
}

/// Liquid Glass M27.1 Anamorphic Glow & Directional Motion Blur card (`#102`).
class AnamorphicGlowBlurCard extends StatefulWidget {
  const AnamorphicGlowBlurCard({
    super.key,
    this.engineService,
    this.localeCode = 'en',
  });

  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<AnamorphicGlowBlurCard> createState() => _AnamorphicGlowBlurCardState();
}

class _AnamorphicGlowBlurCardState extends State<AnamorphicGlowBlurCard> {
  double _bloom = 0.65;
  double _motionBlur = 0.35;
  bool _anamorphicStreak = true;
  String _status = 'Offline Fallback · bloom=0.65 · blur=0.35';
  bool _native = false;

  void _run() {
    final Map<String, Object?> req = <String, Object?>{
      'width': 64,
      'height': 64,
      'bloom_intensity': _bloom,
      'motion_blur_strength': _motionBlur,
      'anamorphic_streak': _anamorphicStreak,
      'threshold': 0.72,
    };
    final CapStudioEngineService? svc = widget.engineService;
    final AnamorphicGlowBlurResult r = svc == null
        ? AnamorphicGlowBlurResult.fallback(req)
        : svc.applyAnamorphicGlowBlur(req);
    setState(() {
      _native = !r.isFallback && r.ok;
      _status = r.ok
          ? '${_native ? '● Rust FFI' : 'Offline Fallback'} · ${r.brightPixelCount} px · peak ${r.peakBloomLuma.toStringAsFixed(2)}'
          : 'Error: ${r.error ?? 'Anamorphic Glow FFI failed'}';
    });
  }

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n t = CapStudioL10n(widget.localeCode);
    return buildM27GlassShell(
      cardKey: const ValueKey<String>('m27_anamorphic_glow_card'),
      actionKey: const ValueKey<String>('m27_anamorphic_glow_action'),
      semanticsLabel: t.t('m27_glow_title'),
      title: t.t('m27_glow_title'),
      subtitle: t.t('m27_glow_subtitle'),
      actionLabel: t.t('m27_glow_action'),
      statusLine: _status,
      usedNativeFfi: _native,
      onRun: _run,
      controls: <Widget>[
        Slider(
          value: _bloom,
          min: 0.0,
          max: 1.0,
          onChanged: (double v) => setState(() => _bloom = v),
        ),
        Slider(
          value: _motionBlur,
          min: 0.0,
          max: 1.0,
          onChanged: (double v) => setState(() => _motionBlur = v),
        ),
        Material(
          type: MaterialType.transparency,
          child: SwitchListTile.adaptive(
            dense: true,
            contentPadding: EdgeInsets.zero,
            title: const Text(
              'Streak',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(fontSize: 11),
            ),
            value: _anamorphicStreak,
            onChanged: (bool v) => setState(() => _anamorphicStreak = v),
          ),
        ),
      ],
    );
  }
}

/// Liquid Glass M27.2 Kalman Box Tracker & Privacy Mask card (`#103`).
class KalmanBoxTrackCard extends StatefulWidget {
  const KalmanBoxTrackCard({
    super.key,
    this.engineService,
    this.localeCode = 'en',
  });

  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<KalmanBoxTrackCard> createState() => _KalmanBoxTrackCardState();
}

class _KalmanBoxTrackCardState extends State<KalmanBoxTrackCard> {
  String _privacyMode = 'blur';
  bool _occlusionCoast = true;
  String _status = 'Offline Fallback · blur · coast ON';
  bool _native = false;

  void _run() {
    final Map<String, Object?> req = <String, Object?>{
      'frames': 24,
      'privacy_mode': _privacyMode,
      'simulate_occlusion': _occlusionCoast,
    };
    final CapStudioEngineService? svc = widget.engineService;
    final KalmanBoxTrackResult r = svc == null
        ? KalmanBoxTrackResult.fallback(req)
        : svc.runKalmanBoxTrack(req);
    setState(() {
      _native = !r.isFallback && r.ok;
      _status = r.ok
          ? '${_native ? '● Rust FFI' : 'Offline Fallback'} · ${r.confirmedTracks} trk · ${r.privacyPixelsModified} px'
          : 'Error: ${r.error ?? 'Kalman Track FFI failed'}';
    });
  }

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n t = CapStudioL10n(widget.localeCode);
    return buildM27GlassShell(
      cardKey: const ValueKey<String>('m27_kalman_track_card'),
      actionKey: const ValueKey<String>('m27_kalman_track_action'),
      semanticsLabel: t.t('m27_kalman_title'),
      title: t.t('m27_kalman_title'),
      subtitle: t.t('m27_kalman_subtitle'),
      actionLabel: t.t('m27_kalman_action'),
      statusLine: _status,
      usedNativeFfi: _native,
      onRun: _run,
      controls: <Widget>[
        Wrap(
          spacing: 4,
          runSpacing: 2,
          children: <String>['blur', 'pixelate', 'none'].map((String mode) {
            return ChoiceChip(
              label: Text(
                mode,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: const TextStyle(fontSize: 10),
              ),
              selected: _privacyMode == mode,
              onSelected: (_) => setState(() => _privacyMode = mode),
              visualDensity: VisualDensity.compact,
            );
          }).toList(growable: false),
        ),
        Material(
          type: MaterialType.transparency,
          child: SwitchListTile.adaptive(
            dense: true,
            contentPadding: EdgeInsets.zero,
            title: const Text(
              'Coast',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(fontSize: 11),
            ),
            value: _occlusionCoast,
            onChanged: (bool v) => setState(() => _occlusionCoast = v),
          ),
        ),
      ],
    );
  }
}
