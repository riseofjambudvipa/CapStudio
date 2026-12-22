// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_glass.dart';

/// Smart proxy transcode profile options.
enum ProxyProfileOption {
  p540('540p_h264', '540p'),
  p720('720p_h264', '720p'),
  p1080('1080p_prores', '1080p');

  const ProxyProfileOption(this.id, this.label);
  final String id;
  final String label;
}

/// Snapshot from live Rust Smart Proxy Relink FFI or Offline fallback.
class SmartProxyRelinkUiSnapshot {
  const SmartProxyRelinkUiSnapshot({
    required this.usedNativeFfi,
    required this.ok,
    required this.relinkedCount,
    required this.missingCount,
    required this.estimatedBytesSaved,
    required this.statusLine,
  });

  final bool usedNativeFfi;
  final bool ok;
  final int relinkedCount;
  final int missingCount;
  final int estimatedBytesSaved;
  final String statusLine;
}

/// Invokes `planProxyRelink` on live Rust FFI or falls back cleanly offline.
SmartProxyRelinkUiSnapshot probeSmartProxyRelinkFfi({
  required CapStudioEngineService? engineService,
  required ProxyProfileOption profile,
  required bool verifyHash,
}) {
  if (engineService == null || !engineService.isNativeLoaded) {
    return SmartProxyRelinkUiSnapshot(
      usedNativeFfi: false,
      ok: false,
      relinkedCount: 0,
      missingCount: 0,
      estimatedBytesSaved: 0,
      statusLine:
          'Offline Fallback · ${profile.label} · ${verifyHash ? "Hash Check" : "Path Only"}',
    );
  }
  try {
    final ProxyPlanRelinkResult res =
        engineService.planProxyRelink(<String, Object?>{
      'proxy_profile': profile.id,
      'verify_hash': verifyHash,
      'assets': const <Map<String, Object?>>[],
    });
    if (!res.ok) {
      return SmartProxyRelinkUiSnapshot(
        usedNativeFfi: true,
        ok: false,
        relinkedCount: 0,
        missingCount: 0,
        estimatedBytesSaved: 0,
        statusLine: 'Error: ${res.error ?? 'Proxy plan/relink FFI failed'}',
      );
    }
    return SmartProxyRelinkUiSnapshot(
      usedNativeFfi: true,
      ok: true,
      relinkedCount: res.relinkedCount,
      missingCount: res.missingCount,
      estimatedBytesSaved: res.estimatedBytesSaved,
      statusLine:
          '● Rust FFI · ${profile.label} · ${res.relinkedCount} relinked',
    );
  } catch (e) {
    return SmartProxyRelinkUiSnapshot(
      usedNativeFfi: true,
      ok: false,
      relinkedCount: 0,
      missingCount: 0,
      estimatedBytesSaved: 0,
      statusLine: 'Error: $e',
    );
  }
}

/// Liquid Glass Smart Proxy & Relink card wired to M21.6 Rust FFI.
class SmartProxyRelinkCard extends StatefulWidget {
  const SmartProxyRelinkCard({
    super.key,
    this.engineService,
    this.localeCode = 'en',
  });

  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<SmartProxyRelinkCard> createState() => _SmartProxyRelinkCardState();
}

class _SmartProxyRelinkCardState extends State<SmartProxyRelinkCard> {
  ProxyProfileOption _profile = ProxyProfileOption.p540;
  bool _verifyHash = true;
  late SmartProxyRelinkUiSnapshot _snap;

  @override
  void initState() {
    super.initState();
    _snap = _compute();
  }

  SmartProxyRelinkUiSnapshot _compute() => probeSmartProxyRelinkFfi(
        engineService: widget.engineService,
        profile: _profile,
        verifyHash: _verifyHash,
      );

  void _refresh() => setState(() => _snap = _compute());

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n l10n = CapStudioL10n(widget.localeCode);
    final String title = l10n.t('m21_proxy_title');
    final String action = l10n.t('m21_proxy_action');
    return Semantics(
      label:
          '$title, ${_profile.label}, ${_snap.usedNativeFfi ? "Live Rust FFI" : "Offline Fallback"}',
      container: true,
      child: StudioGlassPanel(
        key: const ValueKey<String>('m21_smart_proxy_relink_card'),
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
                  key: const ValueKey<String>('m21_proxy_backend_badge'),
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
              children: ProxyProfileOption.values.map((ProxyProfileOption p) {
                return Semantics(
                  label: '$action ${p.label}',
                  button: true,
                  selected: _profile == p,
                  child: FittedBox(
                    fit: BoxFit.scaleDown,
                    child: StudioGlassActionChip(
                      key: ValueKey<String>('m21_proxy_profile_${p.id}'),
                      icon: Icons.link_rounded,
                      label: p.label,
                      active: _profile == p,
                      onTap: () {
                        _profile = p;
                        _refresh();
                      },
                    ),
                  ),
                );
              }).toList(growable: false),
            ),
            const SizedBox(height: 6),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: <Widget>[
                Semantics(
                  label: 'Toggle hash verification',
                  button: true,
                  selected: _verifyHash,
                  child: FittedBox(
                    fit: BoxFit.scaleDown,
                    child: StudioGlassActionChip(
                      key: const ValueKey<String>('m21_proxy_hash_toggle'),
                      icon: Icons.fingerprint_rounded,
                      label: _verifyHash ? 'Hash On' : 'Hash Off',
                      active: _verifyHash,
                      onTap: () {
                        _verifyHash = !_verifyHash;
                        _refresh();
                      },
                    ),
                  ),
                ),
              ],
            ),
            const SizedBox(height: 6),
            Text(
              _snap.statusLine,
              key: const ValueKey<String>('m21_proxy_status'),
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                color: _snap.ok ? StudioTokens.accentMint : StudioTokens.textMuted,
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
