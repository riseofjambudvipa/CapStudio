// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// CapStudio — Apple Liquid Glass Pro NLE & On-Device AI Inspector (M7–M18).

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/theme/studio_glass.dart';
import 'pro_m7_ffi_adapter.dart';
import 'beat_sync_montage_card.dart';
import 'multicam_director_card.dart';
import 'pro_m7_hdr_card.dart';
import 'chroma_key_card.dart';
import 'color_match_card.dart';
import 'video_scopes_card.dart';
import 'pro_m7_painters.dart';
import 'retention_voice_panel.dart';
import 'hsl_power_window_card.dart';
import 'motion_tracker_card.dart';
import 'parametric_eq_deesser_card.dart';
import 'time_remap_card.dart';
import 'vfx_stabilizer_card.dart';

/// Five Pro NLE & AI inspector sections including Voice & Coach.
enum ProM7Tab {
  curves('Curves', Icons.show_chart_rounded),
  lutFx('LUT & FX', Icons.palette_outlined),
  audio('Audio', Icons.graphic_eq_rounded),
  reframe('Reframe', Icons.crop_portrait_rounded),
  voiceCoach('Voice & Coach', Icons.record_voice_over_rounded);

  const ProM7Tab(this.label, this.icon);
  final String label;
  final IconData icon;
}

class _LutPreset {
  const _LutPreset(this.id, this.title, this.gridSize, this.swatch);
  final String id, title;
  final int gridSize;
  final List<Color> swatch;
  int get vramKiB => (gridSize * gridSize * gridSize * 8 + 1023) ~/ 1024;
}

class _TxItem {
  const _TxItem(this.id, this.name, this.detail, this.icon);
  final String id, name, detail;
  final IconData icon;
}

const List<ProM7CurvePreset> _kCurves = <ProM7CurvePreset>[
  ProM7CurvePreset('ease_out', 'Ease Out', false, y1: 1.0, y2: 1.0),
  ProM7CurvePreset('ease_io', 'Ease In-Out', false, y1: 0.0, y2: 1.0),
  ProM7CurvePreset('spring_snap', 'Snappy Spring', true, k: 260, c: 22),
  ProM7CurvePreset('spring_bounce', 'Bouncy Spring', true, k: 180, c: 10),
];

const List<_LutPreset> _kLuts = <_LutPreset>[
  _LutPreset('identity', 'Neutral Rec.709', 33, <Color>[Color(0xFF64748B), Color(0xFF94A3B8)]),
  _LutPreset('cinema_warm', 'Cinema Warm', 33, <Color>[Color(0xFFF59E0B), Color(0xFFEA580C)]),
  _LutPreset('teal_orange', 'Teal & Orange', 33, <Color>[Color(0xFF06B6D4), Color(0xFFF97316)]),
  _LutPreset('noir_matte', 'Noir Matte', 17, <Color>[Color(0xFF334155), Color(0xFF6366F1)]),
];

const List<_TxItem> _kTx = <_TxItem>[
  _TxItem('crossfade', 'Crossfade', 'Linear-light dissolve', Icons.blur_linear_rounded),
  _TxItem('directional_wipe', 'Directional Wipe', 'Feathered 2D sweep', Icons.view_carousel_outlined),
  _TxItem('zoom_blur', 'Zoom Blur', 'Radial motion pull', Icons.zoom_in_map_rounded),
  _TxItem('whip_pan', 'Whip Pan', 'High-speed smear', Icons.fast_forward_rounded),
];

/// Cohesive Apple Liquid Glass inspector for Pro NLE & On-Device AI controls.
class ProM7Inspector extends StatefulWidget {
  const ProM7Inspector({
    super.key,
    this.initialTab = ProM7Tab.curves,
    this.engineService,
  });

  final ProM7Tab initialTab;
  final CapStudioEngineService? engineService;

  @override
  State<ProM7Inspector> createState() => _ProM7InspectorState();
}

class _ProM7InspectorState extends State<ProM7Inspector> {
  late ProM7Tab _tab;
  int _curveIdx = 0;
  double _curveTension = 0.65;
  int _lutIdx = 1;
  double _lutIntensity = 0.85;
  String _txId = 'crossfade';
  int _lufsTarget = -14;
  double _duckingDb = -12.0;
  bool _reframeOn = true;
  double _smoothness = 0.72;
  bool _shotSnap = true;
  late final ProM7FfiAdapter _ffi;
  late ProM7CurveTelemetry _curveTelemetry;
  late ProM7LutFxTelemetry _lutFxTelemetry;
  late ProM7AudioTelemetry _audioTelemetry;
  late ProM7ReframeTelemetry _reframeTelemetry;

  @override
  void initState() {
    super.initState();
    _tab = widget.initialTab;
    _ffi = ProM7FfiAdapter(widget.engineService);
    _syncCurve();
    _syncLutFx();
    _syncAudio();
    _syncReframe();
  }

  void _syncCurve() => _curveTelemetry = _ffi.evalCurve(_kCurves[_curveIdx], _curveTension);
  void _syncLutFx() => _lutFxTelemetry = _ffi.evaluateLutAndTransitions(
        lutTitle: _kLuts[_lutIdx].title,
        intensity: _lutIntensity,
        transitionId: _txId,
      );
  void _syncAudio() => _audioTelemetry = _ffi.previewAudioMastering(
        lufsTarget: _lufsTarget,
        duckingDb: _duckingDb,
      );
  void _syncReframe() => _reframeTelemetry = _ffi.previewAutoReframe(
        enabled: _reframeOn,
        smoothness: _smoothness,
        shotSnap: _shotSnap,
      );

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(
      builder: (BuildContext _, BoxConstraints constraints) {
        final bool micro = constraints.maxWidth < 210;
        return Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            SingleChildScrollView(
              scrollDirection: Axis.horizontal,
              child: StudioSegmentedControl<ProM7Tab>(
                compact: true,
                selected: _tab,
                onChanged: (ProM7Tab next) => setState(() => _tab = next),
                items: ProM7Tab.values
                    .map((ProM7Tab t) => StudioSegmentItem<ProM7Tab>(
                          value: t,
                          label: t.label,
                          icon: micro ? null : t.icon,
                        ))
                    .toList(growable: false),
              ),
            ),
            SizedBox(height: micro ? 6 : 10),
            Expanded(
              child: _tab == ProM7Tab.voiceCoach
                  ? RetentionVoicePanel(
                      key: const ValueKey<String>('m7_retention_voice_panel'),
                      engineService: widget.engineService,
                    )
                  : SingleChildScrollView(
                      key: ValueKey<ProM7Tab>(_tab),
                      padding: EdgeInsets.only(bottom: micro ? 4 : 8),
                      child: switch (_tab) {
                        ProM7Tab.curves => _buildCurves(micro),
                        ProM7Tab.lutFx => _buildLutFx(micro),
                        ProM7Tab.audio => _buildAudio(micro),
                        ProM7Tab.reframe => _buildReframe(micro),
                        ProM7Tab.voiceCoach => const SizedBox.shrink(),
                      },
                    ),
            ),
          ],
        );
      },
    );
  }

  Widget _buildCurves(bool micro) {
    final ProM7CurvePreset p = _kCurves[_curveIdx];
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        _header('Keyframe Curve Editor', p.isSpring ? 'Analytical Spring' : 'Cubic Bézier'),
        const SizedBox(height: 8),
        StudioGlassPanel(
          radius: 14, padding: const EdgeInsets.all(10), blurSigma: 0,
          child: SizedBox(height: micro ? 76 : 124, child: CustomPaint(key: const ValueKey<String>('m7_curve_graph_paint'), painter: KeyframeCurvePainter(preset: p, tension: _curveTension), size: Size.infinite)),
        ),
        const SizedBox(height: 10),
        Wrap(
          spacing: 6,
          runSpacing: 6,
          children: List<Widget>.generate(_kCurves.length, (int idx) {
            final ProM7CurvePreset c = _kCurves[idx];
            return _fitChip(key: ValueKey<String>('m7_curve_preset_${c.id}'), icon: c.isSpring ? Icons.waves_rounded : Icons.timeline_rounded, label: c.label, active: _curveIdx == idx, onTap: () => setState(() { _curveIdx = idx; _syncCurve(); }));
          }),
        ),
        const SizedBox(height: 10),
        _slider(p.isSpring ? 'Spring Stiffness' : 'Curve Tension', '${(_curveTension * 100).round()}%', const ValueKey<String>('m7_curve_tension_slider'),
          _curveTension, 0.1, 1.0, (double v) => setState(() { _curveTension = v; _syncCurve(); })),
        _ffiLine(const ValueKey<String>('m7_curves_ffi_status'), _curveTelemetry.statusLabel, _curveTelemetry.usedNativeFfi),
        const SizedBox(height: 10),
        TimeRemapCard(engineService: widget.engineService),
      ],
    );
  }

  Widget _buildLutFx(bool micro) {
    final _LutPreset lut = _kLuts[_lutIdx];
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        _header('3D .cube LUT', '${lut.gridSize}³ · ${lut.vramKiB} KiB'),
        const SizedBox(height: 8),
        Wrap(
          spacing: 6,
          runSpacing: 6,
          children: List<Widget>.generate(_kLuts.length, (int idx) {
            final _LutPreset item = _kLuts[idx];
            final bool active = idx == _lutIdx;
            return InkWell(
              key: ValueKey<String>('m7_lut_preset_${item.id}'),
              onTap: () => setState(() { _lutIdx = idx; _syncLutFx(); }),
              borderRadius: BorderRadius.circular(12),
              child: Container(
                padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 6),
                decoration: BoxDecoration(
                  color: active ? StudioTokens.accentCyan.withValues(alpha: 0.16) : Colors.white.withValues(alpha: 0.04),
                  borderRadius: BorderRadius.circular(12),
                  border: Border.all(
                    color: active ? StudioTokens.accentCyan.withValues(alpha: 0.65) : StudioTokens.borderGlass,
                  ),
                ),
                child: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: <Widget>[
                    Container(
                      width: 12,
                      height: 12,
                      decoration: BoxDecoration(shape: BoxShape.circle, gradient: LinearGradient(colors: item.swatch)),
                    ),
                    const SizedBox(width: 6),
                    Flexible(
                      child: Text(
                        item.title,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(
                          color: active ? StudioTokens.textPrimary : StudioTokens.textSecondary,
                          fontSize: 10.5,
                          fontWeight: FontWeight.w600,
                        ),
                      ),
                    ),
                  ],
                ),
              ),
            );
          }),
        ),
        const SizedBox(height: 8),
        _slider('LUT Intensity', '${(_lutIntensity * 100).round()}%', const ValueKey<String>('m7_lut_intensity_slider'),
          _lutIntensity, 0.0, 1.0, (double v) => setState(() { _lutIntensity = v; _syncLutFx(); })),
        const SizedBox(height: 10),
        _header('WGSL GPU Transitions', 'Linear-Light'),
        const SizedBox(height: 8),
        Wrap(
          spacing: 6,
          runSpacing: 6,
          children: _kTx.map((_TxItem tx) {
            final bool active = tx.id == _txId;
            return SizedBox(
              width: micro ? 96 : 138,
              child: InkWell(
                key: ValueKey<String>('m7_tx_${tx.id}'),
                onTap: () => setState(() { _txId = tx.id; _syncLutFx(); }),
                borderRadius: BorderRadius.circular(12),
                child: StudioGlassPanel(
                  radius: 12,
                  padding: const EdgeInsets.all(8),
                  blurSigma: 0,
                  borderColor: active ? StudioTokens.accentCyan : StudioTokens.borderGlass,
                  color: active ? StudioTokens.accentIndigo.withValues(alpha: 0.22) : StudioTokens.cardBg,
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: <Widget>[
                      Icon(tx.icon, size: 15, color: active ? StudioTokens.accentCyan : StudioTokens.textMuted),
                      const SizedBox(height: 4),
                      Text(tx.name, maxLines: 1, overflow: TextOverflow.ellipsis,
                          style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 11, fontWeight: FontWeight.w600)),
                      Text(tx.detail, maxLines: 1, overflow: TextOverflow.ellipsis,
                          style: const TextStyle(color: StudioTokens.textMuted, fontSize: 9.5)),
                    ],
                  ),
                ),
              ),
            );
          }).toList(growable: false),
        ),
        const SizedBox(height: 6),
        _ffiLine(const ValueKey<String>('m7_lutfx_ffi_status'), _lutFxTelemetry.statusLabel, _lutFxTelemetry.usedNativeFfi),
        const SizedBox(height: 10),
        ProM7HdrCard(engineService: widget.engineService),
        const SizedBox(height: 10),
        VideoScopesCard(engineService: widget.engineService),
        const SizedBox(height: 10),
        ChromaKeyCard(engineService: widget.engineService),
        const SizedBox(height: 10),
        ColorMatchCard(engineService: widget.engineService),
        const SizedBox(height: 10),
        HslPowerWindowCard(engineService: widget.engineService),
      ],
    );
  }

  Widget _buildAudio(bool micro) {
    final double meterFill = ((_lufsTarget + 30.0) / 20.0).clamp(0.15, 0.95);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        _header('EBU R128 Loudness', '2-Pass Master'),
        const SizedBox(height: 8),
        Wrap(
          spacing: 6,
          runSpacing: 6,
          children: const <int>[-14, -16, -23].map((int lufs) {
            return _fitChip(key: ValueKey<String>('m7_lufs_${lufs.abs()}'), icon: Icons.volume_up_rounded, label: '$lufs LUFS', active: _lufsTarget == lufs, accent: StudioTokens.accentMint, onTap: () => setState(() { _lufsTarget = lufs; _syncAudio(); }));
          }).toList(growable: false),
        ),
        const SizedBox(height: 8),
        const Wrap(
          spacing: 6,
          runSpacing: 6,
          children: <Widget>[
            StudioBadgePill(
              key: ValueKey<String>('m7_brickwall_ceiling_badge'),
              label: '-1.0 dBTP Brickwall',
              accent: StudioTokens.accentAmber,
              icon: Icons.shield_outlined,
            ),
            StudioBadgePill(label: '2.2 kHz Voice Carve', accent: StudioTokens.accentCyan, icon: Icons.record_voice_over_outlined),
          ],
        ),
        const SizedBox(height: 10),
        StudioGlassPanel(
          radius: 12,
          padding: const EdgeInsets.all(10),
          blurSigma: 0,
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: <Widget>[
              Text(
                'Target $_lufsTarget.0 LUFS · True Peak ≤ -1.0 dBTP',
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 10.5, fontWeight: FontWeight.w600),
              ),
              const SizedBox(height: 6),
              ClipRRect(
                borderRadius: BorderRadius.circular(999),
                child: SizedBox(
                  height: micro ? 6 : 8,
                  child: LinearProgressIndicator(
                    value: meterFill,
                    backgroundColor: Colors.white.withValues(alpha: 0.08),
                    valueColor: const AlwaysStoppedAnimation<Color>(StudioTokens.accentMint),
                  ),
                ),
              ),
            ],
          ),
        ),
        const SizedBox(height: 10),
        _slider('Sidechain Ducking', '${_duckingDb.toStringAsFixed(0)} dB', const ValueKey<String>('m7_ducking_depth_slider'),
          _duckingDb, -24.0, 0.0, (double v) => setState(() { _duckingDb = v; _syncAudio(); })),
        _ffiLine(const ValueKey<String>('m7_audio_ffi_status'), _audioTelemetry.statusLabel, _audioTelemetry.usedNativeFfi),
        const SizedBox(height: 10),
        BeatSyncMontageCard(engineService: widget.engineService),
        const SizedBox(height: 10),
        ParametricEqDeesserCard(engineService: widget.engineService),
      ],
    );
  }

  Widget _buildReframe(bool micro) {
    final double cx = _reframeTelemetry.normalizedCenterX;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        _header('9:16 Smart Auto-Reframe', '1-Euro Tracker'),
        const SizedBox(height: 8),
        _toggle('9:16 Auto-Reframe', _reframeOn, const ValueKey<String>('m7_reframe_enable_switch'),
            (bool v) => setState(() { _reframeOn = v; _syncReframe(); })),
        _toggle('Shot-Boundary Snap', _shotSnap, const ValueKey<String>('m7_reframe_snap_switch'),
            (bool v) => setState(() { _shotSnap = v; _syncReframe(); })),
        const SizedBox(height: 6),
        _slider('1-Euro Smoothness', '${(_smoothness * 100).round()}%', const ValueKey<String>('m7_reframe_smoothness_slider'),
          _smoothness, 0.1, 1.0, (double v) => setState(() { _smoothness = v; _syncReframe(); })),
        const SizedBox(height: 8),
        StudioGlassPanel(
          radius: 14, padding: const EdgeInsets.all(10), blurSigma: 0,
          child: SizedBox(height: micro ? 68 : 104, child: CustomPaint(key: const ValueKey<String>('m7_reframe_crop_indicator'), painter: ReframeCropPainter(enabled: _reframeOn, cropCenterX: cx, snapActive: _shotSnap), size: Size.infinite)),
        ),
        const SizedBox(height: 6),
        _ffiLine(const ValueKey<String>('m7_reframe_ffi_status'), _reframeTelemetry.statusLabel, _reframeTelemetry.usedNativeFfi),
        const SizedBox(height: 10),
        MulticamDirectorCard(engineService: widget.engineService),
        const SizedBox(height: 10),
        MotionTrackerCard(engineService: widget.engineService),
        const SizedBox(height: 10),
        VfxStabilizerCard(engineService: widget.engineService),
      ],
    );
  }

  Widget _fitChip({required Key key, required IconData icon, required String label, required bool active, Color accent = StudioTokens.accentCyan, required VoidCallback onTap}) =>
      FittedBox(fit: BoxFit.scaleDown, alignment: Alignment.centerLeft, child: StudioGlassActionChip(key: key, icon: icon, label: label, active: active, accent: accent, onTap: onTap));

  Widget _header(String title, String badge) => Wrap(
        alignment: WrapAlignment.spaceBetween,
        crossAxisAlignment: WrapCrossAlignment.center,
        spacing: 6,
        runSpacing: 4,
        children: <Widget>[
          Text(title, maxLines: 1, overflow: TextOverflow.ellipsis,
              style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 12, fontWeight: FontWeight.w700)),
          StudioBadgePill(label: badge, accent: StudioTokens.accentCyan),
        ],
      );

  Widget _slider(String label, String val, Key key, double value, double min, double max, ValueChanged<double> onChanged) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Row(
          children: <Widget>[
            Expanded(
              child: Text(label, maxLines: 1, overflow: TextOverflow.ellipsis,
                  style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 10.5, fontWeight: FontWeight.w600)),
            ),
            const SizedBox(width: 6),
            Text(val, style: const TextStyle(color: StudioTokens.accentCyan, fontSize: 10.5, fontWeight: FontWeight.w700)),
          ],
        ),
        SliderTheme(
          data: SliderTheme.of(context).copyWith(
            trackHeight: 3,
            thumbShape: const RoundSliderThumbShape(enabledThumbRadius: 6),
            overlayShape: const RoundSliderOverlayShape(overlayRadius: 12),
            activeTrackColor: StudioTokens.accentCyan,
            inactiveTrackColor: Colors.white.withValues(alpha: 0.12),
            thumbColor: StudioTokens.textPrimary,
          ),
          child: Slider(key: key, value: value, min: min, max: max, onChanged: onChanged),
        ),
      ],
    );
  }

  Widget _toggle(String label, bool value, Key key, ValueChanged<bool> onChanged) => Row(
        children: <Widget>[
          Expanded(
            child: Text(label, maxLines: 1, overflow: TextOverflow.ellipsis,
                style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 11, fontWeight: FontWeight.w600)),
          ),
          Switch(key: key, value: value, activeThumbColor: StudioTokens.accentCyan, onChanged: onChanged),
        ],
      );

  Widget _ffiLine(Key key, String text, bool live) => Text(
        text,
        key: key,
        maxLines: 1,
        overflow: TextOverflow.ellipsis,
        style: TextStyle(
          color: live ? StudioTokens.accentMint : StudioTokens.textMuted,
          fontSize: 10,
          fontWeight: FontWeight.w600,
        ),
      );
}
