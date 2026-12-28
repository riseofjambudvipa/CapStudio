// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';

/// Interactive M39 Pro Studio Optics & Delivery card driving live Rust C-ABI
/// symbols `#151–#154` with 4-viewport responsive & Arabic RTL layout safety.
class M39ProStudioCard extends StatefulWidget {
  const M39ProStudioCard({
    super.key,
    required this.engine,
    required this.l10n,
  });

  final CapStudioEngineService engine;
  final CapStudioL10n l10n;

  @override
  State<M39ProStudioCard> createState() => _M39ProStudioCardState();
}

class _M39ProStudioCardState extends State<M39ProStudioCard> {
  int _activeTab = 0;
  String _statusSummary = '';

  void _runActiveProbe() {
    Map<String, Object?> res;
    switch (_activeTab) {
      case 0:
        res = widget.engine.evalRollingShutterHalation();
        break;
      case 1:
        res = widget.engine.evalPodcastMulticamLipsync();
        break;
      case 2:
        res = widget.engine.masterSpectralVoice();
        break;
      default:
        res = widget.engine.validateC2paWitAbrDelivery();
        break;
    }
    setState(() {
      _statusSummary = res.entries
          .take(3)
          .map((MapEntry<String, Object?> e) => '${e.key}: ${e.value}')
          .join(' · ');
    });
  }

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n l = widget.l10n;
    final List<String> tabs = <String>[
      l.t('m39_tab_optics'),
      l.t('m39_tab_multicam'),
      l.t('m39_tab_voice'),
      l.t('m39_tab_delivery'),
    ];
    final String status =
        _statusSummary.isEmpty ? l.t('m39_ready') : _statusSummary;

    return Directionality(
      textDirection: l.textDirection,
      child: Card(
        margin: EdgeInsets.zero,
        child: Padding(
          padding: const EdgeInsets.all(10),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            mainAxisSize: MainAxisSize.min,
            children: <Widget>[
              Text(
                l.t('m39_title'),
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: const TextStyle(
                  fontWeight: FontWeight.w700,
                  fontSize: 13,
                ),
              ),
              const SizedBox(height: 2),
              Text(
                l.t('m39_sub'),
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: const TextStyle(fontSize: 11),
              ),
              const SizedBox(height: 8),
              Wrap(
                spacing: 6,
                runSpacing: 6,
                children: <Widget>[
                  for (int i = 0; i < tabs.length; i++)
                    ChoiceChip(
                      label: Text(
                        tabs[i],
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: const TextStyle(fontSize: 11),
                      ),
                      selected: _activeTab == i,
                      onSelected: (_) => setState(() {
                        _activeTab = i;
                        _statusSummary = '';
                      }),
                    ),
                ],
              ),
              const SizedBox(height: 8),
              Wrap(
                spacing: 8,
                runSpacing: 6,
                crossAxisAlignment: WrapCrossAlignment.center,
                children: <Widget>[
                  ElevatedButton(
                    onPressed: _runActiveProbe,
                    child: Text(
                      l.t('m39_run'),
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                    ),
                  ),
                  Text(
                    status,
                    maxLines: 2,
                    overflow: TextOverflow.ellipsis,
                    style: const TextStyle(fontSize: 11),
                  ),
                ],
              ),
            ],
          ),
        ),
      ),
    );
  }
}
