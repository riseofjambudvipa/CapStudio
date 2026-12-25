// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Unified AI, Autopilot & Code Studio Sub-Tab Hub
// Module:      apps/capstudio_app/lib/features/studio/pro_ai_workspace_hub.dart
// Purpose:     Exposes ContentToolsScreen, AiStudioScreen,
//              AutopilotDashboardScreen, and CodeStudioScreen via compact
//              zero-overflow sub-tabs inside ProStudioWorkspace.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly <120 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import '../ai_studio/ai_studio_screen.dart';
import '../autopilot/autopilot_screen.dart';
import '../code_studio/code_studio_screen.dart';
import '../content_tools/content_tools_screen.dart';
import '../content_tools/story_studio_screen.dart';

/// Sub-tabs hosted inside the Pro Studio AI workspace panel.
enum ProAiHubTab {
  contentTools('Content Tools', 'Tools', Icons.auto_awesome_outlined),
  storyStudio('Story Studio', 'Story', Icons.auto_stories_outlined),
  aiStudio('AI Studio', 'AI', Icons.psychology_outlined),
  autopilot('Autopilot', 'Auto', Icons.rocket_launch_outlined),
  codeStudio('Code Studio', 'Code', Icons.code_rounded);

  const ProAiHubTab(this.label, this.shortLabel, this.icon);

  final String label;
  final String shortLabel;
  final IconData icon;
}

/// Responsive zero-overflow hub switching between Content Tools, AI Studio,
/// Autopilot Dashboard, and Live Code-to-Video Studio.
class ProAiWorkspaceHub extends StatefulWidget {
  const ProAiWorkspaceHub({
    super.key,
    this.initialTab = ProAiHubTab.contentTools,
  });

  final ProAiHubTab initialTab;

  @override
  State<ProAiWorkspaceHub> createState() => _ProAiWorkspaceHubState();
}

class _ProAiWorkspaceHubState extends State<ProAiWorkspaceHub> {
  late ProAiHubTab _activeTab;

  @override
  void initState() {
    super.initState();
    _activeTab = widget.initialTab;
  }

  @override
  Widget build(BuildContext context) {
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
                ProAiHubTab.storyStudio => const StoryStudioScreen(),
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
