// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import 'm24_visual_cards.dart';

/// Liquid Glass M24.3 Laroche-Dolson Phase Vocoder Time-Stretch & Pitch-Shift card.
class PhaseVocoderStretchCard extends StatefulWidget {
  const PhaseVocoderStretchCard({super.key, this.engineService, this.localeCode = 'en'});
  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<PhaseVocoderStretchCard> createState() => _PhaseVocoderStretchCardState();
}

class _PhaseVocoderStretchCardState extends State<PhaseVocoderStretchCard> {
  double _stretch = 1.25;
  double _pitch = 0.0;
  String _status = 'Offline Fallback · 1.25x · 0 st';
  bool _native = false;

  void _run() {
    final CapStudioEngineService? svc = widget.engineService;
    if (svc == null || !svc.isNativeLoaded) {
      setState(() {
        _native = false;
        _status = 'Offline Fallback · ${_stretch.toStringAsFixed(2)}x · ${_pitch.round()} st';
      });
      return;
    }
    final PhaseVocoderFfiResult r = svc.processPhaseVocoder(<String, Object?>{
      'stretch_ratio': _stretch,
      'pitch_semitones': _pitch,
    });
    setState(() {
      _native = true;
      _status = r.ok
          ? '● Rust FFI · ${r.outputLen} smp · peak ${r.outputPeakAbs.toStringAsFixed(2)}'
          : 'Error: ${r.error ?? 'Phase Vocoder FFI failed'}';
    });
  }

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n t = CapStudioL10n(widget.localeCode);
    return buildM24GlassShell(
      cardKey: const ValueKey<String>('m24_phase_vocoder_card'),
      semanticsLabel: t.t('m24_pvoc_title'),
      title: t.t('m24_pvoc_title'),
      subtitle: t.t('m24_pvoc_subtitle'),
      actionLabel: t.t('m24_pvoc_action'),
      statusLine: _status,
      usedNativeFfi: _native,
      onRun: _run,
      controls: <Widget>[
        Slider(
          value: _stretch,
          min: 0.5,
          max: 2.0,
          onChanged: (double v) => setState(() => _stretch = v),
        ),
        Slider(
          value: _pitch,
          min: -12.0,
          max: 12.0,
          divisions: 24,
          onChanged: (double v) => setState(() => _pitch = v),
        ),
      ],
    );
  }
}

/// Liquid Glass M24.4 Myers O((N+M)D) Picture-Lock Timeline Reconform Diff card.
class ReconformDiffCard extends StatefulWidget {
  const ReconformDiffCard({super.key, this.engineService, this.localeCode = 'en'});
  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<ReconformDiffCard> createState() => _ReconformDiffCardState();
}

class _ReconformDiffCardState extends State<ReconformDiffCard> {
  bool _includeUnchanged = true;
  String _status = 'Offline Fallback · Myers O((N+M)D)';
  bool _native = false;

  void _run() {
    final CapStudioEngineService? svc = widget.engineService;
    if (svc == null || !svc.isNativeLoaded) {
      setState(() {
        _native = false;
        _status = 'Offline Fallback · Myers O((N+M)D)';
      });
      return;
    }
    final ReconformDiffFfiResult r = svc.computeReconformDiff(<String, Object?>{
      'include_unchanged': _includeUnchanged,
    });
    setState(() {
      _native = true;
      _status = r.ok
          ? '● Rust FFI · D=${r.myersDistance} · Δ${r.netFrameDelta}f · ${r.frameConservationOk ? 'OK' : 'ERR'}'
          : 'Error: ${r.error ?? 'Reconform FFI failed'}';
    });
  }

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n t = CapStudioL10n(widget.localeCode);
    return buildM24GlassShell(
      cardKey: const ValueKey<String>('m24_reconform_diff_card'),
      semanticsLabel: t.t('m24_reconform_title'),
      title: t.t('m24_reconform_title'),
      subtitle: t.t('m24_reconform_subtitle'),
      actionLabel: t.t('m24_reconform_action'),
      statusLine: _status,
      usedNativeFfi: _native,
      onRun: _run,
      controls: <Widget>[
        Material(type: MaterialType.transparency, child: SwitchListTile.adaptive(
          dense: true,
          contentPadding: EdgeInsets.zero,
          title: const Text('Unchanged', maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(fontSize: 11)),
          value: _includeUnchanged,
          onChanged: (bool v) => setState(() => _includeUnchanged = v),
        )),
      ],
    );
  }
}

/// Liquid Glass M24.5 Broadcast Wave `bext` v2 & `iXML` Metadata card.
class BwfIxmlMetaCard extends StatefulWidget {
  const BwfIxmlMetaCard({super.key, this.engineService, this.localeCode = 'en'});
  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<BwfIxmlMetaCard> createState() => _BwfIxmlMetaCardState();
}

class _BwfIxmlMetaCardState extends State<BwfIxmlMetaCard> {
  String _status = 'Offline Fallback · BWF v2 + iXML';
  bool _native = false;

  void _run() {
    final CapStudioEngineService? svc = widget.engineService;
    if (svc == null || !svc.isNativeLoaded) {
      setState(() {
        _native = false;
        _status = 'Offline Fallback · BWF v2 + iXML';
      });
      return;
    }
    final BwfIxmlMetaFfiResult r = svc.inspectBwfIxmlMeta(<String, Object?>{
      'scene': '12A',
      'take': '2',
      'loudness_value': -2300,
    });
    setState(() {
      _native = true;
      _status = r.ok
          ? '● Rust FFI · v${r.bextVersion} · Sc ${r.scene} Tk ${r.take} · ${r.totalBytes}B'
          : 'Error: ${r.error ?? 'BWF/iXML FFI failed'}';
    });
  }

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n t = CapStudioL10n(widget.localeCode);
    return buildM24GlassShell(
      cardKey: const ValueKey<String>('m24_bwf_ixml_card'),
      semanticsLabel: t.t('m24_bwf_title'),
      title: t.t('m24_bwf_title'),
      subtitle: t.t('m24_bwf_subtitle'),
      actionLabel: t.t('m24_bwf_action'),
      statusLine: _status,
      usedNativeFfi: _native,
      onRun: _run,
      controls: const <Widget>[],
    );
  }
}
