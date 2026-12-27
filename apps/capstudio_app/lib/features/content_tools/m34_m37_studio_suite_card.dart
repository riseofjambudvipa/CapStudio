// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';

/// Interactive M34–M37 Pro Studio Suite card driving live Rust C-ABI symbols
/// `#133–#146` with 4-viewport responsive & Arabic RTL layout safety.
class M34M37StudioSuiteCard extends StatefulWidget {
  const M34M37StudioSuiteCard({
    super.key,
    required this.engine,
    required this.l10n,
  });

  final CapStudioEngineService engine;
  final CapStudioL10n l10n;

  @override
  State<M34M37StudioSuiteCard> createState() => _M34M37StudioSuiteCardState();
}

class _M34M37StudioSuiteCardState extends State<M34M37StudioSuiteCard> {
  int _activeMilestone = 0;
  String _statusSummary = '';

  void _runActiveProbe() {
    Map<String, Object?> res;
    switch (_activeMilestone) {
      case 0:
        res = widget.engine.evalPseGamutQc();
        break;
      case 1:
        res = widget.engine.planCode2VideoArchetype();
        break;
      case 2:
        res = widget.engine.analyzeWritingIntelligence();
        break;
      default:
        res = widget.engine.compileVideoMdIr();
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
      l.t('m34_tab'),
      l.t('m35_tab'),
      l.t('m36_tab'),
      l.t('m37_tab'),
    ];
    final String status =
        _statusSummary.isEmpty ? l.t('m34_m37_ready') : _statusSummary;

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
                l.t('m34_m37_title'),
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: const TextStyle(
                  fontWeight: FontWeight.w700,
                  fontSize: 13,
                ),
              ),
              const SizedBox(height: 2),
              Text(
                l.t('m34_m37_sub'),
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
                      selected: _activeMilestone == i,
                      onSelected: (_) => setState(() {
                        _activeMilestone = i;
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
                      l.t('m34_m37_run'),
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
