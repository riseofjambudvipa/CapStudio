// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../../core/ffi/capstudio_engine_service.dart';
import '../../../core/l10n/capstudio_l10n.dart';
import 'm26_visual_cards.dart';

/// Liquid Glass M26.3 Audio Restoration card (De-Hum, De-Plosive, De-Click, De-Clip).
class M26AudioRestoreCard extends StatefulWidget {
  const M26AudioRestoreCard({super.key, this.engineService, this.localeCode = 'en'});
  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<M26AudioRestoreCard> createState() => _M26AudioRestoreCardState();
}

class _M26AudioRestoreCardState extends State<M26AudioRestoreCard> {
  bool _hum60Hz = false;
  bool _deplosive = true;
  bool _declick = true;
  bool _declip = true;
  String _status = 'Offline Fallback · 50 Hz · De-Click/Clip ON';
  bool _native = false;

  void _run() {
    final double hz = _hum60Hz ? 60.0 : 50.0;
    final Map<String, Object?> req = <String, Object?>{
      'sample_rate_hz': 48000,
      'channels': 1,
      'dehum_hz': hz,
      'dehum_harmonics': 4,
      'deplosive_enabled': _deplosive,
      'declick_enabled': _declick,
      'declip_enabled': _declip,
    };
    final CapStudioEngineService? svc = widget.engineService;
    final AudioRestoreResult r = svc == null
        ? AudioRestoreResult.fallback(req)
        : svc.runAudioRestore(req);
    setState(() {
      _native = !r.isFallback && r.ok;
      _status = r.ok
          ? '${_native ? '● Rust FFI' : 'Offline Fallback'} · ${r.clicksRepaired} clicks · ${r.clippedRunsRepaired} clips'
          : 'Error: ${r.error ?? 'Audio Restore FFI failed'}';
    });
  }

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n t = CapStudioL10n(widget.localeCode);
    return buildM26GlassShell(
      cardKey: const ValueKey<String>('m26_audio_restore_card'),
      actionKey: const ValueKey<String>('m26_audio_restore_action'),
      semanticsLabel: t.t('m26_restore_title'),
      title: t.t('m26_restore_title'),
      subtitle: t.t('m26_restore_subtitle'),
      actionLabel: t.t('m26_restore_action'),
      statusLine: _status,
      usedNativeFfi: _native,
      onRun: _run,
      controls: <Widget>[
        Wrap(
          spacing: 4,
          runSpacing: 2,
          children: <Widget>[
            FilterChip(
              label: const Text('60 Hz', style: TextStyle(fontSize: 10)),
              selected: _hum60Hz,
              onSelected: (bool v) => setState(() => _hum60Hz = v),
              visualDensity: VisualDensity.compact,
            ),
            FilterChip(
              label: const Text('Plosive', style: TextStyle(fontSize: 10)),
              selected: _deplosive,
              onSelected: (bool v) => setState(() => _deplosive = v),
              visualDensity: VisualDensity.compact,
            ),
            FilterChip(
              label: const Text('Click', style: TextStyle(fontSize: 10)),
              selected: _declick,
              onSelected: (bool v) => setState(() => _declick = v),
              visualDensity: VisualDensity.compact,
            ),
            FilterChip(
              label: const Text('Clip', style: TextStyle(fontSize: 10)),
              selected: _declip,
              onSelected: (bool v) => setState(() => _declip = v),
              visualDensity: VisualDensity.compact,
            ),
          ],
        ),
      ],
    );
  }
}

/// Liquid Glass M26.4 Tempo Map & Musical Grid card.
class M26TempoMapCard extends StatefulWidget {
  const M26TempoMapCard({super.key, this.engineService, this.localeCode = 'en'});
  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<M26TempoMapCard> createState() => _M26TempoMapCardState();
}

class _M26TempoMapCardState extends State<M26TempoMapCard> {
  double _baseBpm = 120.0;
  double _targetBpm = 140.0;
  String _status = 'Offline Fallback · 120→140 BPM · Bar 1.1';
  bool _native = false;

  void _run() {
    final Map<String, Object?> req = <String, Object?>{
      'base_bpm': _baseBpm,
      'target_bpm': _targetBpm,
      'curve': 'linear',
      'ramp_end_sec': 4.0,
      'query_sec': 2.0,
      'time_sig_num': 4,
      'time_sig_den': 4,
      'grid_division': 4,
      'fps_num': 24,
      'fps_den': 1,
    };
    final CapStudioEngineService? svc = widget.engineService;
    final TempoMapEvalResult r = svc == null
        ? TempoMapEvalResult.fallback(req)
        : svc.evaluateTempoMap(req);
    setState(() {
      _native = !r.isFallback && r.ok;
      _status = r.ok
          ? '${_native ? '● Rust FFI' : 'Offline Fallback'} · Bar ${r.bar}.${r.beat} · ${r.bpmAtQuery.toStringAsFixed(1)} BPM'
          : 'Error: ${r.error ?? 'Tempo Map FFI failed'}';
    });
  }

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n t = CapStudioL10n(widget.localeCode);
    return buildM26GlassShell(
      cardKey: const ValueKey<String>('m26_tempo_map_card'),
      actionKey: const ValueKey<String>('m26_tempo_map_action'),
      semanticsLabel: t.t('m26_tempo_title'),
      title: t.t('m26_tempo_title'),
      subtitle: t.t('m26_tempo_subtitle'),
      actionLabel: t.t('m26_tempo_action'),
      statusLine: _status,
      usedNativeFfi: _native,
      onRun: _run,
      controls: <Widget>[
        Slider(
          value: _baseBpm,
          min: 60.0,
          max: 200.0,
          onChanged: (double v) => setState(() => _baseBpm = v),
        ),
        Slider(
          value: _targetBpm,
          min: 60.0,
          max: 200.0,
          onChanged: (double v) => setState(() => _targetBpm = v),
        ),
      ],
    );
  }
}

/// Liquid Glass M26.5 SMPTE ST 2067 IMF Package Validator card.
class M26ImfValidateCard extends StatefulWidget {
  const M26ImfValidateCard({super.key, this.engineService, this.localeCode = 'en'});
  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<M26ImfValidateCard> createState() => _M26ImfValidateCardState();
}

class _M26ImfValidateCardState extends State<M26ImfValidateCard> {
  bool _tamperTest = false;
  String _status = 'Offline Fallback · SHA-256 · Ready';
  bool _native = false;

  void _run() {
    final Map<String, Object?> req = <String, Object?>{
      'hash_algorithm': 'sha256',
      'tamper_test': _tamperTest,
    };
    final CapStudioEngineService? svc = widget.engineService;
    final ImfPackageValidateResult r = svc == null
        ? ImfPackageValidateResult.fallback(req)
        : svc.validateImfPackage(req);
    setState(() {
      _native = !r.isFallback && r.ok;
      _status = r.ok
          ? '${_native ? '● Rust FFI' : 'Offline Fallback'} · ${r.valid ? 'VALID' : 'INVALID'} · ${r.assetCount} assets · ${r.errorCount} err'
          : 'Error: ${r.error ?? 'IMF Validate FFI failed'}';
    });
  }

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n t = CapStudioL10n(widget.localeCode);
    return buildM26GlassShell(
      cardKey: const ValueKey<String>('m26_imf_validate_card'),
      actionKey: const ValueKey<String>('m26_imf_validate_action'),
      semanticsLabel: t.t('m26_imf_title'),
      title: t.t('m26_imf_title'),
      subtitle: t.t('m26_imf_subtitle'),
      actionLabel: t.t('m26_imf_action'),
      statusLine: _status,
      usedNativeFfi: _native,
      onRun: _run,
      controls: <Widget>[
        Material(
          type: MaterialType.transparency,
          child: SwitchListTile.adaptive(
            dense: true,
            contentPadding: EdgeInsets.zero,
            title: const Text(
              'Tamper test',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(fontSize: 11),
            ),
            value: _tamperTest,
            onChanged: (bool v) => setState(() => _tamperTest = v),
          ),
        ),
      ],
    );
  }
}
