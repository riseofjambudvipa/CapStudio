// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_palettes.dart';
import 'content_tools_catalog.dart';

/// Shared pill badge styled with WCAG-AA palette tokens.
class ToolBadge extends StatelessWidget {
  const ToolBadge({
    super.key,
    required this.label,
    required this.background,
    required this.foreground,
    required this.borderColor,
    required this.isMicro,
  });

  final String label;
  final Color background;
  final Color foreground;
  final Color borderColor;
  final bool isMicro;

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: EdgeInsets.symmetric(
        horizontal: isMicro ? 5 : 8,
        vertical: isMicro ? 2 : 4,
      ),
      decoration: BoxDecoration(
        color: background,
        border: Border.all(color: borderColor),
        borderRadius: BorderRadius.circular(12),
      ),
      child: Text(
        label,
        maxLines: 1,
        overflow: TextOverflow.ellipsis,
        style: TextStyle(
          color: foreground,
          fontSize: isMicro ? 9 : 11,
          fontWeight: FontWeight.w600,
        ),
      ),
    );
  }
}

/// Interactive card representing one of the 16 Viral Creator Content Tools.
class ContentToolCard extends StatelessWidget {
  const ContentToolCard({
    super.key,
    required this.tool,
    required this.l10n,
    required this.palette,
    required this.categoryLabel,
    required this.selected,
    required this.isMicro,
    required this.onTap,
  });

  final ContentToolDefinition tool;
  final CapStudioL10n l10n;
  final StudioPalette palette;
  final String categoryLabel;
  final bool selected;
  final bool isMicro;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    return InkWell(
      key: Key('content_tool_card_${tool.id}'),
      onTap: onTap,
      borderRadius: BorderRadius.circular(10),
      child: Container(
        padding: EdgeInsets.all(isMicro ? 6 : 10),
        decoration: BoxDecoration(
          color: palette.surface,
          border: Border.all(
            color: selected ? palette.accent : palette.border,
            width: selected ? 1.5 : 1.0,
          ),
          borderRadius: BorderRadius.circular(10),
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: <Widget>[
            Row(
              children: <Widget>[
                Icon(tool.icon, size: isMicro ? 14 : 18, color: palette.accent),
                SizedBox(width: isMicro ? 4 : 6),
                Expanded(
                  child: Text(
                    tool.title,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      color: palette.onSurface,
                      fontSize: isMicro ? 11 : 14,
                      fontWeight: FontWeight.w600,
                    ),
                  ),
                ),
              ],
            ),
            if (!isMicro) ...<Widget>[
              const SizedBox(height: 4),
              Text(
                tool.description,
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(color: palette.secondaryText, fontSize: 12),
              ),
            ],
            const SizedBox(height: 6),
            Wrap(
              spacing: 4,
              runSpacing: 4,
              children: <Widget>[
                ToolBadge(
                  label: categoryLabel,
                  background: palette.background,
                  foreground: palette.secondaryText,
                  borderColor: palette.border,
                  isMicro: isMicro,
                ),
                ToolBadge(
                  label: tool.offlineCapable
                      ? l10n.t('offline_badge')
                      : l10n.t('hybrid_badge'),
                  background: tool.offlineCapable
                      ? palette.accent
                      : palette.background,
                  foreground: tool.offlineCapable
                      ? palette.onAccent
                      : palette.accent,
                  borderColor: palette.accent,
                  isMicro: isMicro,
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}

/// Interactive deterministic dry-run runner panel for the selected tool.
class ContentToolRunnerPanel extends StatelessWidget {
  const ContentToolRunnerPanel({
    super.key,
    required this.tool,
    required this.l10n,
    required this.palette,
    required this.inputController,
    required this.result,
    required this.isMicro,
    required this.onExecute,
  });

  final ContentToolDefinition tool;
  final CapStudioL10n l10n;
  final StudioPalette palette;
  final TextEditingController inputController;
  final ToolDryRunResult? result;
  final bool isMicro;
  final VoidCallback onExecute;

  @override
  Widget build(BuildContext context) {
    final OutlineInputBorder border = OutlineInputBorder(
      borderSide: BorderSide(color: palette.border),
      borderRadius: BorderRadius.circular(8),
    );

    return Container(
      key: const Key('content_tools_runner_panel'),
      padding: EdgeInsets.all(isMicro ? 6 : 12),
      decoration: BoxDecoration(
        color: palette.surface,
        border: Border.all(color: palette.border),
        borderRadius: BorderRadius.circular(10),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          Text(
            tool.title,
            key: const Key('runner_selected_title'),
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(
              color: palette.onSurface,
              fontSize: isMicro ? 12 : 16,
              fontWeight: FontWeight.w700,
            ),
          ),
          const SizedBox(height: 4),
          Text(
            tool.description,
            maxLines: 3,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(
              color: palette.secondaryText,
              fontSize: isMicro ? 10 : 12,
            ),
          ),
          SizedBox(height: isMicro ? 6 : 10),
          TextField(
            key: const Key('runner_input_field'),
            controller: inputController,
            style: TextStyle(
              color: palette.onSurface,
              fontSize: isMicro ? 10 : 13,
            ),
            decoration: InputDecoration(
              isDense: true,
              filled: true,
              fillColor: palette.background,
              hintText: l10n.t('input_hint'),
              hintStyle: TextStyle(
                color: palette.secondaryText,
                fontSize: isMicro ? 10 : 12,
              ),
              contentPadding: EdgeInsets.symmetric(
                horizontal: isMicro ? 6 : 10,
                vertical: isMicro ? 6 : 8,
              ),
              border: border,
              enabledBorder: border,
            ),
          ),
          SizedBox(height: isMicro ? 6 : 8),
          FilledButton(
            key: const Key('runner_execute_button'),
            onPressed: onExecute,
            style: FilledButton.styleFrom(
              backgroundColor: palette.accent,
              foregroundColor: palette.onAccent,
              minimumSize: Size.zero,
              tapTargetSize: MaterialTapTargetSize.shrinkWrap,
              padding: EdgeInsets.symmetric(
                horizontal: isMicro ? 6 : 12,
                vertical: isMicro ? 6 : 10,
              ),
            ),
            child: Text(
              l10n.t('run_dry_run'),
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(fontSize: isMicro ? 10 : 13),
            ),
          ),
          if (result != null) ...<Widget>[
            SizedBox(height: isMicro ? 6 : 10),
            Text(
              l10n.t('dry_run_ready'),
              key: const Key('runner_result_header'),
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                color: palette.accent,
                fontSize: isMicro ? 10 : 13,
                fontWeight: FontWeight.w700,
              ),
            ),
            const SizedBox(height: 4),
            Text(
              result!.outputSummary,
              key: const Key('runner_result_summary'),
              style: TextStyle(
                color: palette.onSurface,
                fontSize: isMicro ? 10 : 12,
              ),
            ),
            for (final String step in result!.steps)
              Padding(
                padding: const EdgeInsets.only(top: 2),
                child: Text(
                  step,
                  style: TextStyle(
                    color: palette.secondaryText,
                    fontSize: isMicro ? 9 : 11,
                  ),
                ),
              ),
          ],
        ],
      ),
    );
  }
}
