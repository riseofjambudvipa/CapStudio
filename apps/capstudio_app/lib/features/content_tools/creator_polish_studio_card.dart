// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';
import '../../core/theme/studio_palettes.dart';

/// Interactive Creator Polish & Viral Rough-Cut Studio card wiring live offline
/// FFI engines for Eye-Contact Gaze MLS Warp, Dialogue Polish AGC/De-Click,
/// and Multi-Modal Viral Highlight Rough-Cut Assembly.
class CreatorPolishStudioCard extends StatefulWidget {
  const CreatorPolishStudioCard({
    super.key,
    required this.engine,
    required this.l10n,
    required this.palette,
  });

  final CapStudioEngineService engine;
  final CapStudioL10n l10n;
  final StudioPalette palette;

  @override
  State<CreatorPolishStudioCard> createState() =>
      _CreatorPolishStudioCardState();
}

class _CreatorPolishStudioCardState extends State<CreatorPolishStudioCard> {
  double _gazeStrength = 0.75;
  double _gazeShiftXPx = 3.0;
  double _targetLufs = -16.0;
  double _clickSuppress = 0.75;
  bool _fillRoomTone = true;

  Map<String, Object?>? _gazeResult;
  Map<String, Object?>? _dialogueResult;
  Map<String, Object?>? _viralResult;
  String? _statusMessage;

  void _runGazeWarp() {
    final Map<String, Object?> res = widget.engine.applyGazeMlsWarp(
      shiftXPx: _gazeShiftXPx,
      shiftYPx: -1.0,
      strength: _gazeStrength,
      headYawDeg: 0.0,
      openness: 0.85,
    );
    setState(() {
      _gazeResult = res;
      _statusMessage = 'Eye-Contact Gaze Warp evaluated';
    });
  }

  void _runDialoguePolish() {
    final Map<String, Object?> res = widget.engine.runDialoguePolish(
      targetLufs: _targetLufs,
      clickSuppress: _clickSuppress,
      breathAttenuationDb: 9.0,
      fillRoomTone: _fillRoomTone,
    );
    setState(() {
      _dialogueResult = res;
      _statusMessage = 'Dialogue Polish AGC evaluated';
    });
  }

  void _runViralHighlights() {
    final Map<String, Object?> res = widget.engine.selectViralHighlights();
    setState(() {
      _viralResult = res;
      _statusMessage = 'Viral Highlight Rough-Cut assembled';
    });
  }

  @override
  Widget build(BuildContext context) {
    final StudioGlassTheme glass = StudioGlassTheme.of(context);
    final Color cyanInk = adaptiveAccentInk(context, StudioTokens.accentCyan);
    final Color mintInk = adaptiveAccentInk(context, StudioTokens.accentMint);

    return StudioGlassPanel(
      key: const ValueKey<String>('creator_polish_studio_card'),
      radius: 14,
      padding: const EdgeInsets.all(12),
      blurSigma: 0,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        mainAxisSize: MainAxisSize.min,
        children: <Widget>[
          Semantics(
            header: true,
            child: Wrap(
              alignment: WrapAlignment.spaceBetween,
              crossAxisAlignment: WrapCrossAlignment.center,
              spacing: 8,
              runSpacing: 4,
              children: <Widget>[
                Text(
                  'Creator Auto-Polish & Viral Cut',
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    color: glass.textPrimary,
                    fontSize: 13,
                    fontWeight: FontWeight.w700,
                  ),
                ),
                StudioBadgePill(
                  label: 'Offline FFI',
                  accent: StudioTokens.accentCyan,
                ),
              ],
            ),
          ),
          const SizedBox(height: 10),
          _buildSliderRow(
            context: context,
            key: const ValueKey<String>('creator_polish_gaze_strength_slider'),
            label: 'Eye-Contact Strength',
            valueText: '${(_gazeStrength * 100).round()}%',
            value: _gazeStrength,
            min: 0.0,
            max: 1.0,
            semanticFormatter: (double v) => '${(v * 100).round()} percent',
            onChanged: (double v) => setState(() => _gazeStrength = v),
            accentInk: cyanInk,
            glass: glass,
          ),
          _buildSliderRow(
            context: context,
            key: const ValueKey<String>('creator_polish_gaze_shift_slider'),
            label: 'Horizontal Gaze Shift',
            valueText: '${_gazeShiftXPx.toStringAsFixed(1)} px',
            value: _gazeShiftXPx,
            min: -6.0,
            max: 6.0,
            semanticFormatter: (double v) => '${v.toStringAsFixed(1)} pixels',
            onChanged: (double v) => setState(() => _gazeShiftXPx = v),
            accentInk: cyanInk,
            glass: glass,
          ),
          _buildSliderRow(
            context: context,
            key: const ValueKey<String>('creator_polish_lufs_slider'),
            label: 'Dialogue Target LUFS',
            valueText: '${_targetLufs.toStringAsFixed(1)} LUFS',
            value: _targetLufs,
            min: -24.0,
            max: -12.0,
            semanticFormatter: (double v) => '${v.toStringAsFixed(1)} LUFS',
            onChanged: (double v) => setState(() => _targetLufs = v),
            accentInk: mintInk,
            glass: glass,
          ),
          _buildSliderRow(
            context: context,
            key: const ValueKey<String>('creator_polish_click_slider'),
            label: 'De-Click & Breath Suppress',
            valueText: '${(_clickSuppress * 100).round()}%',
            value: _clickSuppress,
            min: 0.0,
            max: 1.0,
            semanticFormatter: (double v) => '${(v * 100).round()} percent',
            onChanged: (double v) => setState(() => _clickSuppress = v),
            accentInk: mintInk,
            glass: glass,
          ),
          const SizedBox(height: 6),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: <Widget>[
              StudioGlassActionChip(
                key: const ValueKey<String>('creator_polish_room_tone_chip'),
                icon: Icons.graphic_eq_rounded,
                label: _fillRoomTone ? 'Room-Tone Fill: On' : 'Room-Tone Fill: Off',
                active: _fillRoomTone,
                accent: StudioTokens.accentMint,
                onTap: () => setState(() => _fillRoomTone = !_fillRoomTone),
              ),
              StudioGlassActionChip(
                key: const ValueKey<String>('creator_polish_run_gaze_btn'),
                icon: Icons.visibility_rounded,
                label: 'Run Eye-Contact',
                active: _gazeResult != null,
                accent: StudioTokens.accentCyan,
                onTap: _runGazeWarp,
              ),
              StudioGlassActionChip(
                key: const ValueKey<String>('creator_polish_run_dialogue_btn'),
                icon: Icons.record_voice_over_rounded,
                label: 'Run Dialogue Polish',
                active: _dialogueResult != null,
                accent: StudioTokens.accentMint,
                onTap: _runDialoguePolish,
              ),
              StudioGlassActionChip(
                key: const ValueKey<String>('creator_polish_run_viral_btn'),
                icon: Icons.auto_awesome_rounded,
                label: 'Assemble Viral Cut',
                active: _viralResult != null,
                accent: StudioTokens.accentAmber,
                onTap: _runViralHighlights,
              ),
            ],
          ),
          if (_statusMessage != null) ...<Widget>[
            const SizedBox(height: 10),
            Semantics(
              liveRegion: true,
              child: Container(
                key: const ValueKey<String>('creator_polish_telemetry_box'),
                padding: const EdgeInsets.all(8),
                decoration: BoxDecoration(
                  color: glass.elevatedSurface,
                  borderRadius: BorderRadius.circular(10),
                  border: Border.all(color: glass.borderGlass),
                ),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  mainAxisSize: MainAxisSize.min,
                  children: <Widget>[
                    Text(
                      _statusMessage!,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        color: cyanInk,
                        fontSize: 11,
                        fontWeight: FontWeight.w700,
                      ),
                    ),
                    if (_gazeResult != null)
                      Text(
                        'Gaze: ${_gazeResult!['ok'] == true ? 'OK' : (_gazeResult!['error'] ?? 'Fallback')} · shift=${_gazeShiftXPx.toStringAsFixed(1)}px',
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(color: glass.textSecondary, fontSize: 10.5),
                      ),
                    if (_dialogueResult != null)
                      Text(
                        'Dialogue: ${_dialogueResult!['ok'] == true ? 'OK' : (_dialogueResult!['error'] ?? 'Fallback')} · ${_targetLufs.toStringAsFixed(1)} LUFS',
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(color: glass.textSecondary, fontSize: 10.5),
                      ),
                    if (_viralResult != null)
                      Text(
                        'Viral Cut: ${_viralResult!['ok'] == true ? 'OK' : (_viralResult!['error'] ?? 'Fallback')}',
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(color: glass.textSecondary, fontSize: 10.5),
                      ),
                  ],
                ),
              ),
            ),
          ],
        ],
      ),
    );
  }

  Widget _buildSliderRow({
    required BuildContext context,
    required Key key,
    required String label,
    required String valueText,
    required double value,
    required double min,
    required double max,
    required SemanticFormatterCallback semanticFormatter,
    required ValueChanged<double> onChanged,
    required Color accentInk,
    required StudioGlassTheme glass,
  }) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      mainAxisSize: MainAxisSize.min,
      children: <Widget>[
        Wrap(
          alignment: WrapAlignment.spaceBetween,
          crossAxisAlignment: WrapCrossAlignment.center,
          spacing: 6,
          runSpacing: 2,
          children: <Widget>[
            Text(
              label,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                color: glass.textSecondary,
                fontSize: 10.5,
                fontWeight: FontWeight.w600,
              ),
            ),
            Text(
              valueText,
              style: TextStyle(
                color: accentInk,
                fontSize: 10.5,
                fontWeight: FontWeight.w700,
              ),
            ),
          ],
        ),
        Semantics(
          label: label,
          value: valueText,
          slider: true,
          child: SliderTheme(
            data: SliderTheme.of(context).copyWith(
              trackHeight: 3,
              thumbShape: const RoundSliderThumbShape(enabledThumbRadius: 6),
              overlayShape: const RoundSliderOverlayShape(overlayRadius: 12),
              activeTrackColor: accentInk,
              inactiveTrackColor: glass.borderGlass,
              thumbColor: glass.textPrimary,
            ),
            child: Slider(
              key: key,
              value: value.clamp(min, max),
              min: min,
              max: max,
              semanticFormatterCallback: semanticFormatter,
              onChanged: onChanged,
            ),
          ),
        ),
      ],
    );
  }
}
