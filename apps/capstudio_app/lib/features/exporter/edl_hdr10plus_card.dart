// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_glass.dart';

/// HDR10+ mastering display peak luminance presets.
enum Hdr10PlusNitsPreset {
  nits1000(1000, '1000 nits'),
  nits2000(2000, '2000 nits'),
  nits4000(4000, '4000 nits');

  const Hdr10PlusNitsPreset(this.nits, this.label);
  final int nits;
  final String label;
}

/// Snapshot from live Rust EDL/FCPXML/HDR10+ FFI or Offline fallback.
class EdlHdr10PlusUiSnapshot {
  const EdlHdr10PlusUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.eventCount,
    required this.edlRoundtripOk,
    required this.fcpxml114Valid,
    required this.t35RoundtripOk,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final int eventCount;
  final bool edlRoundtripOk;
  final bool fcpxml114Valid;
  final bool t35RoundtripOk;
  final String statusLine;
}

/// Invokes `exportEdlHdr10Plus` on live Rust FFI or falls back offline.
EdlHdr10PlusUiSnapshot probeEdlHdr10PlusFfi({
  required CapStudioEngineService? engineService,
  required String title,
  required bool dropFrame,
  required int targetNits,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    final String df = dropFrame ? 'DF' : 'NDF';
    return EdlHdr10PlusUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      eventCount: 0,
      edlRoundtripOk: false,
      fcpxml114Valid: false,
      t35RoundtripOk: false,
      statusLine: 'Offline Fallback · $df · $targetNits nits',
    );
  }
  try {
    final EdlHdr10PlusFfiResult res =
        engineService.exportEdlHdr10Plus(<String, Object?>{
      'title': title,
      'drop_frame': dropFrame,
      'target_nits': targetNits,
    });
    if (!res.ok) {
      return EdlHdr10PlusUiSnapshot(usedNativeFfi: true, ok: false, eventCount: 0, edlRoundtripOk: false, fcpxml114Valid: false, t35RoundtripOk: false, statusLine: 'Error: ${res.error ?? 'EDL/HDR10+ FFI failed'}');
    }
    return EdlHdr10PlusUiSnapshot(usedNativeFfi: true, ok: true, eventCount: res.eventCount, edlRoundtripOk: res.edlRoundtripOk, fcpxml114Valid: res.fcpxml114Valid, t35RoundtripOk: res.t35RoundtripOk, statusLine: '● Rust FFI · ${res.eventCount} events · ${res.t35BytesLen}B T.35');
  } catch (e) {
    return EdlHdr10PlusUiSnapshot(usedNativeFfi: true, ok: false, eventCount: 0, edlRoundtripOk: false, fcpxml114Valid: false, t35RoundtripOk: false, statusLine: 'Error: $e');
  }
}

/// Liquid Glass EDL / FCPXML 1.14 / HDR10+ card wired to M22.6 Rust FFI.
class EdlHdr10PlusCard extends StatefulWidget {
  const EdlHdr10PlusCard({
    super.key,
    this.engineService,
    this.projectTitle = 'CapStudio_Master',
    this.localeCode = 'en',
  });

  final CapStudioEngineService? engineService;
  final String projectTitle;
  final String localeCode;

  @override
  State<EdlHdr10PlusCard> createState() => _EdlHdr10PlusCardState();
}

class _EdlHdr10PlusCardState extends State<EdlHdr10PlusCard> {
  bool _dropFrame = false;
  Hdr10PlusNitsPreset _nits = Hdr10PlusNitsPreset.nits1000;
  late EdlHdr10PlusUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  EdlHdr10PlusUiSnapshot _compute() => probeEdlHdr10PlusFfi(
        engineService: widget.engineService,
        title: widget.projectTitle,
        dropFrame: _dropFrame,
        targetNits: _nits.nits,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n l10n = CapStudioL10n(widget.localeCode);
    final String title = l10n.t('m22_hdr10plus_title');
    final String action = l10n.t('m22_hdr10plus_action');
    return Semantics(
      label:
          '$title, ${_dropFrame ? "Drop-Frame" : "Non-Drop-Frame"}, ${_nits.label}, ${_snap.usedNativeFfi ? "Live Rust FFI" : "Offline Fallback"}',
      container: true,
      child: StudioGlassPanel(
        key: const ValueKey<String>('m22_edl_hdr10plus_card'),
        radius: 14,
        padding: const EdgeInsets.all(10),
        blurSigma: 0,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Wrap(
              alignment: WrapAlignment.spaceBetween,
              crossAxisAlignment: WrapCrossAlignment.center,
              spacing: 6,
              runSpacing: 4,
              children: <Widget>[
                Text(
                  title,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: const TextStyle(
                    color: StudioTokens.textPrimary,
                    fontSize: 11.5,
                    fontWeight: FontWeight.w700,
                  ),
                ),
                StudioBadgePill(
                  key: const ValueKey<String>('m22_hdr10plus_backend_badge'),
                  label: _snap.usedNativeFfi
                      ? 'Live Rust FFI'
                      : 'Offline Fallback',
                  accent: _snap.ok
                      ? StudioTokens.accentMint
                      : StudioTokens.accentAmber,
                ),
              ],
            ),
            const SizedBox(height: 6),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: <Widget>[
                Semantics(
                  label: '$action drop-frame toggle',
                  button: true,
                  toggled: _dropFrame,
                  child: FittedBox(
                    fit: BoxFit.scaleDown,
                    child: StudioGlassActionChip(
                      key: const ValueKey<String>('m22_hdr10plus_df_toggle'),
                      icon: Icons.av_timer_rounded,
                      label: _dropFrame ? 'DF' : 'NDF',
                      active: _dropFrame,
                      onTap: () {
                        _dropFrame = !_dropFrame;
                        _refresh();
                      },
                    ),
                  ),
                ),
                ...Hdr10PlusNitsPreset.values.map((Hdr10PlusNitsPreset p) {
                  return Semantics(
                    label: '$action ${p.label}',
                    button: true,
                    selected: _nits == p,
                    child: FittedBox(
                      fit: BoxFit.scaleDown,
                      child: StudioGlassActionChip(
                        key: ValueKey<String>('m22_hdr10plus_nits_${p.nits}'),
                        icon: Icons.hdr_on_rounded,
                        label: p.label,
                        active: _nits == p,
                        onTap: () {
                          _nits = p;
                          _refresh();
                        },
                      ),
                    ),
                  );
                }),
              ],
            ),
            const SizedBox(height: 6),
            Text(
              _snap.statusLine,
              key: const ValueKey<String>('m22_hdr10plus_status'),
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                color:
                    _snap.ok ? StudioTokens.accentMint : StudioTokens.textMuted,
                fontSize: 10,
                fontWeight: FontWeight.w600,
              ),
            ),
          ],
        ),
      ),
    );
  }
}
