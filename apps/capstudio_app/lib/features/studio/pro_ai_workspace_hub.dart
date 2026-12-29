// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Unified AI, Autopilot, Pro Labs & Code Studio Sub-Tab Hub
// Module:      apps/capstudio_app/lib/features/studio/pro_ai_workspace_hub.dart
// Purpose:     Exposes ContentToolsScreen, ProStudioLabsSheet, StoryStudioScreen,
//              AiStudioScreen, AutopilotDashboardScreen, and CodeStudioScreen
//              via compact zero-overflow sub-tabs inside ProStudioWorkspace.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly <140 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_palettes.dart';
import '../ai_studio/ai_studio_screen.dart';
import '../autopilot/autopilot_screen.dart';
import '../code_studio/code_studio_screen.dart';
import '../content_tools/content_tools_screen.dart';
import '../content_tools/pro_studio_labs_sheet.dart';
import '../content_tools/story_studio_screen.dart';

/// Sub-tabs hosted inside the Pro Studio AI workspace panel.
enum ProAiHubTab {
  contentTools('Content Tools', 'Tools', Icons.auto_awesome_outlined),
  proLabs('Pro Labs', 'Labs', Icons.science_outlined),
  storyStudio('Story Studio', 'Story', Icons.auto_stories_outlined),
  aiStudio('AI Studio', 'AI', Icons.psychology_outlined),
  autopilot('Autopilot', 'Auto', Icons.rocket_launch_outlined),
  codeStudio('Code Studio', 'Code', Icons.code_rounded);

  const ProAiHubTab(this.label, this.shortLabel, this.icon);

  final String label;
  final String shortLabel;
  final IconData icon;
}

/// Responsive zero-overflow hub switching between Content Tools, Pro Labs,
/// Story Studio, AI Studio, Autopilot Dashboard, and Code Studio.
class ProAiWorkspaceHub extends StatefulWidget {
  const ProAiWorkspaceHub({
    super.key,
    this.initialTab = ProAiHubTab.contentTools,
    this.engineService,
    this.localeCode = 'en',
  });

  final ProAiHubTab initialTab;
  final CapStudioEngineService? engineService;
  final String localeCode;

  @override
  State<ProAiWorkspaceHub> createState() => _ProAiWorkspaceHubState();
}

class _ProAiWorkspaceHubState extends State<ProAiWorkspaceHub> {
  late ProAiHubTab _activeTab;
  CapStudioEngineService? _ownedEngine;

  CapStudioEngineService get _engine =>
      widget.engineService ?? (_ownedEngine ??= CapStudioEngineService()..initialize());

  @override
  void initState() {
    super.initState();
    _activeTab = widget.initialTab;
  }

  @override
  void dispose() {
    _ownedEngine?.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final bool isLight = Theme.of(context).brightness == Brightness.light;
    final StudioPalette palette =
        isLight ? StudioPalettes.paperLight : StudioPalettes.obsidianPro;
    return LayoutBuilder(
      builder: (BuildContext _, BoxConstraints constraints) {
        final bool isMicro = constraints.maxWidth < 220;
        return Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            SingleChildScrollView(
              scrollDirection: Axis.horizontal,
              child: StudioSegmentedControl<ProAiHubTab>(
                key: const ValueKey<String>('pro_ai_hub_tabs'),
                compact: true,
                selected: _activeTab,
                onChanged: (ProAiHubTab next) =>
                    setState(() => _activeTab = next),
                items: ProAiHubTab.values
                    .map(
                      (ProAiHubTab t) => StudioSegmentItem<ProAiHubTab>(
                        value: t,
                        label: isMicro ? t.shortLabel : t.label,
                        icon: isMicro ? null : t.icon,
                      ),
                    )
                    .toList(growable: false),
              ),
            ),
            SizedBox(height: isMicro ? 4 : 8),
            Expanded(
              child: switch (_activeTab) {
                ProAiHubTab.contentTools => const ContentToolsScreen(),
                ProAiHubTab.proLabs => SingleChildScrollView(
                    child: ProStudioLabsSheet(
                      engine: _engine,
                      l10n: CapStudioL10n(widget.localeCode),
                      palette: palette,
                    ),
                  ),
                ProAiHubTab.storyStudio => StoryStudioScreen(engineService: _engine),
                ProAiHubTab.aiStudio => const AiStudioScreen(),
                ProAiHubTab.autopilot => const AutopilotDashboardScreen(),
                ProAiHubTab.codeStudio => const CodeStudioScreen(),
              },
            ),
          ],
        );
      },
    );
  }
}
