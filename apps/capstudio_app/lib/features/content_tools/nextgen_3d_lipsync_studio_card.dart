// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_palettes.dart';
import 'nextgen_dubbing_localize_section.dart';
import 'nextgen_splat_sort_section.dart';
import 'nextgen_render_3d_relight_section.dart';
import 'nextgen_splat_flythrough_section.dart';

/// Interactive studio card exposing CapStudio's local Zero-GPL 3D/4D Gaussian
/// Splatting (`gsplat` Apache-2.0, `#164`) and Zero-Shot Local Lip-Sync
/// (`MuseTalk` Apache-2.0, `#165`).
class NextGen3dLipSyncStudioCard extends StatefulWidget {
  const NextGen3dLipSyncStudioCard({
    super.key,
    required this.engine,
    required this.l10n,
    this.palette,
  });

  final CapStudioEngineService engine;
  final CapStudioL10n l10n;
  final StudioPalette? palette;

  @override
  State<NextGen3dLipSyncStudioCard> createState() =>
      _NextGen3dLipSyncStudioCardState();
}

class _NextGen3dLipSyncStudioCardState
    extends State<NextGen3dLipSyncStudioCard> {
  static const List<int> _splatCounts = <int>[4, 16, 64];
  static const List<String> _lipSyncModels = <String>[
    'musetalk-1.5-int8',
    'musetalk-v1-int8',
  ];
  static const List<double> _fpsOptions = <double>[24.0, 25.0, 30.0];

  int _splatCount = 16;
  double _timeSec = 0.25;
  double _keyLightIntensity = 0.85;
  double _rimLightIntensity = 0.25;
  bool _splatBypass = false;

  String _lipSyncModel = 'musetalk-1.5-int8';
  double _blendStrength = 0.85;
  double _audioAmplitude = 0.45;
  double _fps = 25.0;

  String _statusLine = 'Ready — 100% local Apache-2.0 gsplat & MuseTalk engines';

  void _toggleSplatBypass() {
    setState(() {
      _splatBypass = !_splatBypass;
      _statusLine = _splatBypass
          ? '3DGS 0-LSB opacity bypass enabled (opacity=0.0)'
          : '3DGS 0-LSB bypass disabled (opacity=1.0)';
    });
  }

  void _setSilentLipSync() {
    setState(() {
      _audioAmplitude = 0.0;
      _statusLine = 'Lip-Sync audio amplitude set to 0.0 (0-LSB silence bypass)';
    });
  }

  void _runGaussianSplat() {
    try {
      final Map<String, Object?> res = widget.engine.evalGaussianSplat3d(
        splatCount: _splatCount,
        timeSec: _timeSec,
        opacityScale: _splatBypass ? 0.0 : 1.0,
        keyLightIntensity: _keyLightIntensity,
        rimLightIntensity: _rimLightIntensity,
      );
      final String tag = res['mode'] == 'dry_run'
          ? 'dry-run'
          : 'visible=${res['visible_splats'] ?? _splatCount}';
      setState(() {
        _statusLine = '3DGS [$_splatCount splats · t=${_timeSec.toStringAsFixed(2)}s'
            '${_splatBypass ? ' · 0-LSB bypass' : ''}]: $tag';
      });
    } catch (err) {
      setState(() => _statusLine = '3DGS error: $err');
    }
  }

  void _runMuseTalkLipSync() {
    try {
      final Map<String, Object?> res = widget.engine.evalMuseTalkLipSync(
        modelId: _lipSyncModel,
        blendStrength: _blendStrength,
        audioAmplitude: _audioAmplitude,
        fps: _fps,
      );
      final String tag = res['mode'] == 'dry_run'
          ? 'dry-run'
          : (res['bypassed_zero_lsb'] == true ? '0-LSB bypass' : 'synced');
      setState(() {
        _statusLine = 'Lip-Sync [$_lipSyncModel · ${_fps.toInt()}fps · '
            'amp=${_audioAmplitude.toStringAsFixed(2)}]: $tag';
      });
    } catch (err) {
      setState(() => _statusLine = 'Lip-Sync error: $err');
    }
  }

  @override
  Widget build(BuildContext context) {
    final StudioPalette p = widget.palette ?? StudioPalettes.obsidianPro;
    final bool isNative = widget.engine.isNativeLoaded;
    final Color accentInk = highContrastInkFor(p.accent);

    return ConstrainedBox(
      constraints: const BoxConstraints(maxWidth: 960),
      child: LayoutBuilder(
        builder: (BuildContext _, BoxConstraints box) {
          final bool compact = box.maxWidth < 320;
          return Container(
            key: const ValueKey<String>('nextgen_3d_lipsync_studio_card'),
            padding: EdgeInsets.all(compact ? 8 : 12),
            decoration: BoxDecoration(
              color: p.surface,
              border: Border.all(color: p.border),
              borderRadius: BorderRadius.circular(12),
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              mainAxisSize: MainAxisSize.min,
              children: <Widget>[
                Wrap(
                  spacing: 8,
                  runSpacing: 6,
                  crossAxisAlignment: WrapCrossAlignment.center,
                  children: <Widget>[
                    Semantics(
                      header: true,
                      child: Text(
                        '3DGS & Zero-Shot Lip-Sync',
                        style: TextStyle(
                          color: p.onSurface,
                          fontWeight: FontWeight.w700,
                          fontSize: compact ? 12 : 14,
                        ),
                      ),
                    ),
                    _badge(
                      isNative ? 'Rust FFI Live' : 'Offline Dry-Run',
                      p.accent,
                      accentInk,
                    ),
                    _badge('Apache-2.0 · <=128 MiB', p.background, p.onSurface,
                        borderColor: p.border),
                  ],
                ),
                const SizedBox(height: 10),
                _buildSplatSection(p, compact, accentInk),
                const SizedBox(height: 10),
                _buildLipSyncSection(p, compact, accentInk),
                const SizedBox(height: 10),
                NextGenDubbingLocalizeSection(
                  engine: widget.engine,
                  palette: p,
                  compact: compact,
                  accentInk: accentInk,
                  onStatus: (String s) => setState(() => _statusLine = s),
                ),
                const SizedBox(height: 10),
                NextGenSplatSortSection(
                  engine: widget.engine, palette: p, compact: compact,
                  accentInk: accentInk, onStatus: (String s) => setState(() => _statusLine = s),
                ),
                const SizedBox(height: 10),
                NextGenSplatFlythroughSection(
                  engine: widget.engine, palette: p, compact: compact,
                  accentInk: accentInk, onStatus: (String s) => setState(() => _statusLine = s),
                ),
                const SizedBox(height: 10),
                NextGenRender3dRelightSection(
                  engine: widget.engine, palette: p, compact: compact,
                  accentInk: accentInk, onStatus: (String s) => setState(() => _statusLine = s),
                ),
                const SizedBox(height: 10),
                Semantics(
                  liveRegion: true,
                  child: Container(
                    key: const ValueKey<String>('nextgen_3d_lipsync_status'),
                    padding: const EdgeInsetsDirectional.symmetric(
                      horizontal: 10,
                      vertical: 8,
                    ),
                    decoration: BoxDecoration(
                      color: p.background,
                      borderRadius: BorderRadius.circular(8),
                      border: Border.all(color: p.border),
                    ),
                    child: Text(
                      _statusLine,
                      style: TextStyle(
                        color: p.onSurface,
                        fontSize: 11.5,
                        fontWeight: FontWeight.w500,
                      ),
                    ),
                  ),
                ),
              ],
            ),
          );
        },
      ),
    );
  }

  Widget _buildSplatSection(StudioPalette p, bool compact, Color accentInk) {
    return Container(
      padding: EdgeInsets.all(compact ? 8 : 10),
      decoration: BoxDecoration(
        color: p.background,
        borderRadius: BorderRadius.circular(10),
        border: Border.all(color: p.border),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        mainAxisSize: MainAxisSize.min,
        children: <Widget>[
          Text(
            '3D/4D Gaussian Splatting (gsplat)',
            style: TextStyle(
              color: p.onSurface,
              fontWeight: FontWeight.w700,
              fontSize: 12.5,
            ),
          ),
          const SizedBox(height: 6),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: <Widget>[
              for (final int count in _splatCounts)
                ChoiceChip(
                  key: ValueKey<String>('splat_count_chip_$count'),
                  label: Text('$count splats', style: const TextStyle(fontSize: 11)),
                  selected: _splatCount == count,
                  onSelected: (_) => setState(() => _splatCount = count),
                ),
              Tooltip(
                message: 'Toggle exact 0-LSB opacity bypass',
                child: FilterChip(
                  key: const ValueKey<String>('splat_bypass_chip'),
                  label: const Text('0-LSB Bypass', style: TextStyle(fontSize: 11)),
                  selected: _splatBypass,
                  onSelected: (_) => _toggleSplatBypass(),
                ),
              ),
            ],
          ),
          const SizedBox(height: 6),
          _sliderRow(
            p: p,
            label: '4D Time (${_timeSec.toStringAsFixed(2)}s)',
            value: _timeSec,
            min: 0.0,
            max: 2.0,
            onChanged: (double v) => setState(() => _timeSec = v),
          ),
          _sliderRow(
            p: p,
            label: 'Key Light (${_keyLightIntensity.toStringAsFixed(2)})',
            value: _keyLightIntensity,
            min: 0.0,
            max: 2.0,
            onChanged: (double v) => setState(() => _keyLightIntensity = v),
          ),
          _sliderRow(
            p: p,
            label: 'Rim Light (${_rimLightIntensity.toStringAsFixed(2)})',
            value: _rimLightIntensity,
            min: 0.0,
            max: 2.0,
            onChanged: (double v) => setState(() => _rimLightIntensity = v),
          ),
          const SizedBox(height: 6),
          Align(
            alignment: AlignmentDirectional.centerStart,
            child: Tooltip(
              message: 'Evaluate 3D/4D Gaussian Splatting pass',
              child: FilledButton.icon(
                key: const ValueKey<String>('run_gaussian_splat_btn'),
                onPressed: _runGaussianSplat,
                style: FilledButton.styleFrom(
                  backgroundColor: p.accent,
                  foregroundColor: accentInk,
                ),
                icon: const Icon(Icons.view_in_ar_rounded, size: 16),
                label: const Text('Render 3DGS Pass'),
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildLipSyncSection(StudioPalette p, bool compact, Color accentInk) {
    return Container(
      padding: EdgeInsets.all(compact ? 8 : 10),
      decoration: BoxDecoration(
        color: p.background,
        borderRadius: BorderRadius.circular(10),
        border: Border.all(color: p.border),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        mainAxisSize: MainAxisSize.min,
        children: <Widget>[
          Text(
            'Zero-Shot Local Lip-Sync (MuseTalk)',
            style: TextStyle(
              color: p.onSurface,
              fontWeight: FontWeight.w700,
              fontSize: 12.5,
            ),
          ),
          const SizedBox(height: 6),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: <Widget>[
              for (final String model in _lipSyncModels)
                ChoiceChip(
                  key: ValueKey<String>('lipsync_model_$model'),
                  label: Text(model, style: const TextStyle(fontSize: 11)),
                  selected: _lipSyncModel == model,
                  onSelected: (_) => setState(() => _lipSyncModel = model),
                ),
              for (final double fps in _fpsOptions)
                ChoiceChip(
                  key: ValueKey<String>('lipsync_fps_${fps.toInt()}'),
                  label: Text('${fps.toInt()} fps', style: const TextStyle(fontSize: 11)),
                  selected: _fps == fps,
                  onSelected: (_) => setState(() => _fps = fps),
                ),
            ],
          ),
          const SizedBox(height: 6),
          _sliderRow(
            p: p,
            label: 'Blend (${(_blendStrength * 100).round()}%)',
            value: _blendStrength,
            min: 0.0,
            max: 1.0,
            onChanged: (double v) => setState(() => _blendStrength = v),
          ),
          _sliderRow(
            p: p,
            label: 'Audio Amp (${_audioAmplitude.toStringAsFixed(2)})',
            value: _audioAmplitude,
            min: 0.0,
            max: 1.0,
            onChanged: (double v) => setState(() => _audioAmplitude = v),
          ),
          const SizedBox(height: 6),
          Wrap(
            spacing: 8,
            runSpacing: 6,
            children: <Widget>[
              Tooltip(
                message: 'Evaluate MuseTalk zero-shot lip-sync pass',
                child: FilledButton.icon(
                  key: const ValueKey<String>('run_musetalk_lipsync_btn'),
                  onPressed: _runMuseTalkLipSync,
                  style: FilledButton.styleFrom(
                    backgroundColor: p.accent,
                    foregroundColor: accentInk,
                  ),
                  icon: const Icon(Icons.face_retouching_natural_rounded, size: 16),
                  label: const Text('Run Lip-Sync Pass'),
                ),
              ),
              Tooltip(
                message: 'Set audio amplitude to 0.0 to test 0-LSB silence bypass',
                child: OutlinedButton(
                  key: const ValueKey<String>('lipsync_silence_btn'),
                  onPressed: _setSilentLipSync,
                  child: const Text('Silence (0-LSB)'),
                ),
              ),
            ],
          ),
        ],
      ),
    );
  }

  Widget _sliderRow({
    required StudioPalette p,
    required String label,
    required double value,
    required double min,
    required double max,
    required ValueChanged<double> onChanged,
  }) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      mainAxisSize: MainAxisSize.min,
      children: <Widget>[
        Text(
          label,
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: TextStyle(color: p.secondaryText, fontSize: 11),
        ),
        Semantics(
          label: label,
          child: Slider(
            value: value.clamp(min, max),
            min: min,
            max: max,
            semanticFormatterCallback: (double v) => v.toStringAsFixed(2),
            onChanged: onChanged,
          ),
        ),
      ],
    );
  }

  Widget _badge(String text, Color bg, Color fg, {Color? borderColor}) {
    return Container(
      padding: const EdgeInsetsDirectional.symmetric(horizontal: 7, vertical: 3),
      decoration: BoxDecoration(
        color: bg,
        borderRadius: BorderRadius.circular(6),
        border: borderColor != null ? Border.all(color: borderColor) : null,
      ),
      child: Text(
        text,
        style: TextStyle(color: fg, fontSize: 10.5, fontWeight: FontWeight.w700),
      ),
    );
  }
}
