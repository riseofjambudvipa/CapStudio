// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import 'm25_visual_cards.dart';

/// Liquid Glass M25.3 True-Stereo 8-Line Householder FDN Reverb card.
class FdnReverbCard extends StatefulWidget {
  const FdnReverbCard({super.key, this.engineService, this.localeCode = 'en'});
  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<FdnReverbCard> createState() => _FdnReverbCardState();
}

class _FdnReverbCardState extends State<FdnReverbCard> {
  double _wetMix = 0.35;
  double _roomSize = 1.0;
  String _status = 'Offline Fallback · Studio Plate · Wet 35%';
  bool _native = false;

  void _run() {
    final CapStudioEngineService? svc = widget.engineService;
    if (svc == null || !svc.isNativeLoaded) {
      setState(() {
        _native = false;
        _status =
            'Offline Fallback · Size ${_roomSize.toStringAsFixed(2)} · Wet ${(_wetMix * 100).round()}%';
      });
      return;
    }
    final FdnReverbFfiResult r = svc.processFdnReverb(<String, Object?>{
      'preset': 'studio_plate',
      'room_size': _roomSize,
      'wet_mix': _wetMix,
    });
    setState(() {
      _native = true;
      _status = r.ok
          ? '● Rust FFI · ${r.framesProcessed}f · peak ${r.outputPeakDbfs.toStringAsFixed(1)} dBFS'
          : 'Error: ${r.error ?? 'FDN Reverb FFI failed'}';
    });
  }

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n t = CapStudioL10n(widget.localeCode);
    return buildM25GlassShell(
      cardKey: const ValueKey<String>('m25_fdn_reverb_card'),
      semanticsLabel: t.t('m25_fdn_title'),
      title: t.t('m25_fdn_title'),
      subtitle: t.t('m25_fdn_subtitle'),
      actionLabel: t.t('m25_fdn_action'),
      statusLine: _status,
      usedNativeFfi: _native,
      onRun: _run,
      controls: <Widget>[
        Slider(
          value: _wetMix,
          min: 0.0,
          max: 1.0,
          onChanged: (double v) => setState(() => _wetMix = v),
        ),
        Slider(
          value: _roomSize,
          min: 0.25,
          max: 2.0,
          onChanged: (double v) => setState(() => _roomSize = v),
        ),
      ],
    );
  }
}

/// Liquid Glass M25.4 Multi-Version Take-Lane Comping & Audition card.
class TakeCompingCard extends StatefulWidget {
  const TakeCompingCard({super.key, this.engineService, this.localeCode = 'en'});
  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<TakeCompingCard> createState() => _TakeCompingCardState();
}

class _TakeCompingCardState extends State<TakeCompingCard> {
  double _crossfadeMs = 15.0;
  String _status = 'Offline Fallback · 3 Takes · 15ms EqualPower';
  bool _native = false;

  void _run() {
    final CapStudioEngineService? svc = widget.engineService;
    if (svc == null || !svc.isNativeLoaded) {
      setState(() {
        _native = false;
        _status = 'Offline Fallback · 3 Takes · ${_crossfadeMs.round()}ms EqualPower';
      });
      return;
    }
    final TakeCompingFfiResult r = svc.evaluateTakeComping(<String, Object?>{
      'crossfade_ms': _crossfadeMs.round(),
      'crossfade_curve': 'equal_power',
    });
    setState(() {
      _native = true;
      _status = r.ok
          ? '● Rust FFI · ${r.segmentCount} seg · ${r.crossfadeCount} xfade · ${r.durationConserved ? 'Exact' : 'Err'}'
          : 'Error: ${r.error ?? 'Take Comping FFI failed'}';
    });
  }

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n t = CapStudioL10n(widget.localeCode);
    return buildM25GlassShell(
      cardKey: const ValueKey<String>('m25_take_comping_card'),
      semanticsLabel: t.t('m25_comp_title'),
      title: t.t('m25_comp_title'),
      subtitle: t.t('m25_comp_subtitle'),
      actionLabel: t.t('m25_comp_action'),
      statusLine: _status,
      usedNativeFfi: _native,
      onRun: _run,
      controls: <Widget>[
        Slider(
          value: _crossfadeMs,
          min: 0.0,
          max: 100.0,
          divisions: 20,
          onChanged: (double v) => setState(() => _crossfadeMs = v),
        ),
      ],
    );
  }
}

/// Liquid Glass M25.5 Avid Log Exchange (ALE) Dailies & ASC CDL Sidecar card.
class AleDailiesCard extends StatefulWidget {
  const AleDailiesCard({super.key, this.engineService, this.localeCode = 'en'});
  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<AleDailiesCard> createState() => _AleDailiesCardState();
}

class _AleDailiesCardState extends State<AleDailiesCard> {
  bool _emitRoundtrip = true;
  String _status = 'Offline Fallback · ALE 23.976 + ASC CDL';
  bool _native = false;

  void _run() {
    final CapStudioEngineService? svc = widget.engineService;
    if (svc == null || !svc.isNativeLoaded) {
      setState(() {
        _native = false;
        _status = 'Offline Fallback · ALE 23.976 · ${_emitRoundtrip ? 'Roundtrip' : 'Parse'}';
      });
      return;
    }
    final AleDailiesFfiResult r = svc.inspectAleDailies(<String, Object?>{
      'emit_roundtrip': _emitRoundtrip,
    });
    setState(() {
      _native = true;
      _status = r.ok
          ? '● Rust FFI · ${r.rowCount} clips · ${r.cdlRowCount} CDL · Sc ${r.firstScene} Tk ${r.firstTake}'
          : 'Error: ${r.error ?? 'ALE Dailies FFI failed'}';
    });
  }

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n t = CapStudioL10n(widget.localeCode);
    return buildM25GlassShell(
      cardKey: const ValueKey<String>('m25_ale_dailies_card'),
      semanticsLabel: t.t('m25_ale_title'),
      title: t.t('m25_ale_title'),
      subtitle: t.t('m25_ale_subtitle'),
      actionLabel: t.t('m25_ale_action'),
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
              'Roundtrip',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(fontSize: 11),
            ),
            value: _emitRoundtrip,
            onChanged: (bool v) => setState(() => _emitRoundtrip = v),
          ),
        ),
      ],
    );
  }
}
