// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import 'm27_visual_cards.dart';

/// Liquid Glass M27.3 True-Peak Brickwall Limiter card (`#104`).
class TruePeakLimiterCard extends StatefulWidget {
  const TruePeakLimiterCard({
    super.key,
    this.engineService,
    this.localeCode = 'en',
  });

  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<TruePeakLimiterCard> createState() => _TruePeakLimiterCardState();
}

class _TruePeakLimiterCardState extends State<TruePeakLimiterCard> {
  double _ceilingDbtp = -1.0;
  double _inputPeakDbtp = 0.8;
  String _status = 'Offline Fallback · ceiling -1.0 dBTP · Ready';
  bool _native = false;

  void _run() {
    final Map<String, Object?> req = <String, Object?>{
      'ceiling_dbtp': _ceilingDbtp,
      'input_peak_dbtp': _inputPeakDbtp,
      'lookahead_ms': 5.0,
      'release_ms': 50.0,
      'sample_rate_hz': 48000,
    };
    final CapStudioEngineService? svc = widget.engineService;
    final TruePeakLimiterResult r = svc == null
        ? TruePeakLimiterResult.fallback(req)
        : svc.runTruePeakLimiter(req);
    setState(() {
      _native = !r.isFallback && r.ok;
      _status = r.ok
          ? '${_native ? '● Rust FFI' : 'Offline Fallback'} · out ${r.outputTruePeakDbtp.toStringAsFixed(1)} dBTP · GR ${r.maxGainReductionDb.toStringAsFixed(1)} dB'
          : 'Error: ${r.error ?? 'True-Peak Limiter FFI failed'}';
    });
  }

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n t = CapStudioL10n(widget.localeCode);
    return buildM27GlassShell(
      cardKey: const ValueKey<String>('m27_true_peak_card'),
      actionKey: const ValueKey<String>('m27_true_peak_action'),
      semanticsLabel: t.t('m27_limiter_title'),
      title: t.t('m27_limiter_title'),
      subtitle: t.t('m27_limiter_subtitle'),
      actionLabel: t.t('m27_limiter_action'),
      statusLine: _status,
      usedNativeFfi: _native,
      onRun: _run,
      controls: <Widget>[
        Slider(
          value: _ceilingDbtp,
          min: -3.0,
          max: 0.0,
          divisions: 12,
          onChanged: (double v) => setState(() => _ceilingDbtp = v),
        ),
        Slider(
          value: _inputPeakDbtp,
          min: -2.0,
          max: 3.0,
          divisions: 20,
          onChanged: (double v) => setState(() => _inputPeakDbtp = v),
        ),
      ],
    );
  }
}

/// Liquid Glass M27.4 Marker & Chapter Sync card (`#105`).
class MarkerChapterSyncCard extends StatefulWidget {
  const MarkerChapterSyncCard({
    super.key,
    this.engineService,
    this.localeCode = 'en',
  });

  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<MarkerChapterSyncCard> createState() => _MarkerChapterSyncCardState();
}

class _MarkerChapterSyncCardState extends State<MarkerChapterSyncCard> {
  bool _rippleEdit = true;
  String _status = 'Offline Fallback · 3 chapters · YouTube/CSV/EDL';
  bool _native = false;

  void _run() {
    final Map<String, Object?> req = <String, Object?>{
      'ripple_edit': _rippleEdit,
      'export_youtube': true,
      'export_csv': true,
      'export_edl': true,
    };
    final CapStudioEngineService? svc = widget.engineService;
    final MarkerChapterSyncResult r = svc == null
        ? MarkerChapterSyncResult.fallback(req)
        : svc.syncMarkerChapters(req);
    setState(() {
      _native = !r.isFallback && r.ok;
      _status = r.ok
          ? '${_native ? '● Rust FFI' : 'Offline Fallback'} · ${r.chapterCount} ch · ${r.validYoutube ? 'YT OK' : 'YT WARN'}'
          : 'Error: ${r.error ?? 'Marker Sync FFI failed'}';
    });
  }

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n t = CapStudioL10n(widget.localeCode);
    return buildM27GlassShell(
      cardKey: const ValueKey<String>('m27_marker_sync_card'),
      actionKey: const ValueKey<String>('m27_marker_sync_action'),
      semanticsLabel: t.t('m27_markers_title'),
      title: t.t('m27_markers_title'),
      subtitle: t.t('m27_markers_subtitle'),
      actionLabel: t.t('m27_markers_action'),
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
              'Ripple sync',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(fontSize: 11),
            ),
            value: _rippleEdit,
            onChanged: (bool v) => setState(() => _rippleEdit = v),
          ),
        ),
      ],
    );
  }
}

/// Liquid Glass M27.5 ADM/BWF Spatial Audio Validator card (`#106`).
class AdmBwfValidateCard extends StatefulWidget {
  const AdmBwfValidateCard({
    super.key,
    this.engineService,
    this.localeCode = 'en',
  });

  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<AdmBwfValidateCard> createState() => _AdmBwfValidateCardState();
}

class _AdmBwfValidateCardState extends State<AdmBwfValidateCard> {
  String _preset = 'stereo';
  String _status = 'Offline Fallback · stereo · WAV Ready';
  bool _native = false;

  void _run() {
    final Map<String, Object?> req = <String, Object?>{
      'preset': _preset,
      'validate_wav_roundtrip': true,
    };
    final CapStudioEngineService? svc = widget.engineService;
    final AdmBwfValidateResult r = svc == null
        ? AdmBwfValidateResult.fallback(req)
        : svc.validateAdmBwf(req);
    setState(() {
      _native = !r.isFallback && r.ok;
      _status = r.ok
          ? '${_native ? '● Rust FFI' : 'Offline Fallback'} · ${r.valid ? 'VALID' : 'INVALID'} · ${r.objectCount} obj · ${r.issueCount} err'
          : 'Error: ${r.error ?? 'ADM/BWF Validate FFI failed'}';
    });
  }

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n t = CapStudioL10n(widget.localeCode);
    return buildM27GlassShell(
      cardKey: const ValueKey<String>('m27_adm_bwf_card'),
      actionKey: const ValueKey<String>('m27_adm_bwf_action'),
      semanticsLabel: t.t('m27_adm_title'),
      title: t.t('m27_adm_title'),
      subtitle: t.t('m27_adm_subtitle'),
      actionLabel: t.t('m27_adm_action'),
      statusLine: _status,
      usedNativeFfi: _native,
      onRun: _run,
      controls: <Widget>[
        Wrap(
          spacing: 4,
          runSpacing: 2,
          children: const <String>['stereo', '5_1', 'atmos_7_1_4']
              .map((String preset) {
                return ChoiceChip(
                  label: Text(
                    preset,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: const TextStyle(fontSize: 10),
                  ),
                  selected: _preset == preset,
                  onSelected: (_) => setState(() => _preset = preset),
                  visualDensity: VisualDensity.compact,
                );
              })
              .toList(growable: false),
        ),
      ],
    );
  }
}
