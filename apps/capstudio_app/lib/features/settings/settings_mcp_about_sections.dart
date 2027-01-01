// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

part of 'settings_sections.dart';

/// Section 4: Local MCP Integrations (127.0.0.1 loopback-only).
Widget buildMcpSettingsSection(
  StudioSettingsController ctrl,
  McpClientTarget selectedTarget,
  ValueChanged<McpClientTarget> onSelectTarget,
  StudioGlassTheme glass,
  bool isMicro,
) {
  final CapStudioL10n l10n = ctrl.l10n;
  final String displaySnippet = ctrl.mcpClientSnippet(selectedTarget, redacted: true);
  final String copySnippet = ctrl.mcpClientSnippet(selectedTarget);
  return Column(
    crossAxisAlignment: CrossAxisAlignment.stretch,
    children: <Widget>[
      SettingsGlassCard(
        title: l10n.t('settings_tab_mcp'),
    glass: glass,
    isMicro: isMicro,
    trailing: StudioBadgePill(label: '${ctrl.mcpHost}:${ctrl.mcpPort}', accent: glass.accent),
    child: Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        _toggleRow(
          switchKey: const Key('settings_mcp_toggle'),
          label: l10n.t('mcp_enable_label'),
          subtitle: l10n.t('mcp_loopback_note'),
          value: ctrl.mcpEnabled,
          onChanged: ctrl.setMcpEnabled,
          glass: glass,
          isMicro: isMicro,
        ),
        SizedBox(height: isMicro ? 6 : 8),
        Wrap(
          spacing: 6,
          runSpacing: 6,
          children: <Widget>[
            ...McpClientTarget.values.map(
              (McpClientTarget target) => SettingsPillChip(
                key: Key('settings_mcp_target_${target.name}'),
                label: target.label,
                selected: selectedTarget == target,
                onTap: () => onSelectTarget(target),
                glass: glass,
                isMicro: isMicro,
              ),
            ),
            SettingsPillChip(
              key: const Key('settings_mcp_rotate_button'),
              label: l10n.t('mcp_rotate_token'),
              selected: false,
              onTap: ctrl.rotateMcpToken,
              glass: glass,
              isMicro: isMicro,
            ),
            SettingsPillChip(
              key: const Key('settings_mcp_copy_button'),
              label: l10n.t('mcp_copy_snippet'),
              selected: true,
              onTap: () => Clipboard.setData(ClipboardData(text: copySnippet)),
              glass: glass,
              isMicro: isMicro,
            ),
          ],
        ),
        SizedBox(height: isMicro ? 6 : 10),
        Container(
          padding: EdgeInsets.all(isMicro ? 6 : 10),
          decoration: BoxDecoration(
            color: glass.elevatedSurface,
            borderRadius: BorderRadius.circular(10),
            border: Border.all(color: glass.borderGlass),
          ),
          child: SingleChildScrollView(
            scrollDirection: Axis.horizontal,
            child: Text(
              displaySnippet,
              key: const Key('settings_mcp_snippet'),
              style: TextStyle(color: glass.textPrimary, fontFamily: 'monospace', fontSize: isMicro ? 9 : 11),
            ),
          ),
        ),
      ],
    ),
      ),
      SizedBox(height: isMicro ? 6 : 10),
      McpTelemetryCard(controller: ctrl, glass: glass, isMicro: isMicro),
    ],
  );
}

/// Section 5: About & Zero-GPL Licenses.
Widget buildAboutSettingsSection(StudioSettingsController ctrl, StudioGlassTheme glass, bool isMicro) {
  final CapStudioL10n l10n = ctrl.l10n;
  return SettingsGlassCard(
    title: l10n.t('app_title'),
    glass: glass,
    isMicro: isMicro,
    trailing: StudioBadgePill(
      key: const Key('settings_license_badge'),
      label: l10n.t('about_license_badge'),
      accent: glass.accent,
    ),
    child: Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Wrap(
          spacing: 6,
          runSpacing: 6,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: <Widget>[
            CapStudioBrandMark(size: isMicro ? 22 : 34),
            StudioBadgePill(
              key: const Key('settings_version_badge'),
              label: 'v${StudioSettingsController.kAppVersion}',
              accent: glass.accent,
            ),
            const StudioBadgePill(label: 'Zero-GPL', accent: StudioTokens.accentMint),
          ],
        ),
        SizedBox(height: isMicro ? 6 : 10),
        Text(
          l10n.t('about_zero_gpl_note'),
          key: const Key('settings_zero_gpl_note'),
          style: TextStyle(color: glass.textSecondary, fontSize: isMicro ? 10 : 12),
        ),
      ],
    ),
  );
}
