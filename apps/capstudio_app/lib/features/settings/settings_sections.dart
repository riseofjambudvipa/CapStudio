// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';
import '../../core/theme/studio_palettes.dart';
import 'mcp_telemetry_card.dart';
import 'settings_controller.dart';
import 'settings_screen.dart';

Widget _toggleRow({
  required Key switchKey,
  required String label,
  required bool value,
  required ValueChanged<bool> onChanged,
  required StudioGlassTheme glass,
  required bool isMicro,
  String? subtitle,
}) {
  final Switch toggle = Switch(
    key: switchKey,
    value: value,
    activeThumbColor: glass.onAccent,
    activeTrackColor: glass.accent,
    onChanged: onChanged,
  );
  final Column textCol = Column(
    crossAxisAlignment: CrossAxisAlignment.start,
    children: <Widget>[
      Text(
        label,
        maxLines: 2,
        overflow: TextOverflow.ellipsis,
        style: TextStyle(color: glass.textPrimary, fontSize: isMicro ? 10.5 : 12.5, fontWeight: FontWeight.w600),
      ),
      if (subtitle != null)
        Text(
          subtitle,
          maxLines: 2,
          overflow: TextOverflow.ellipsis,
          style: TextStyle(color: glass.textSecondary, fontSize: isMicro ? 9.5 : 11),
        ),
    ],
  );
  return isMicro
      ? Column(crossAxisAlignment: CrossAxisAlignment.start, children: <Widget>[textCol, toggle])
      : Row(children: <Widget>[Expanded(child: textCol), const SizedBox(width: 8), toggle]);
}

InputDecoration _glassInput(StudioGlassTheme glass, {String? hint}) => InputDecoration(
  isDense: true,
  hintText: hint,
  filled: true,
  fillColor: glass.elevatedSurface,
  border: OutlineInputBorder(borderRadius: BorderRadius.circular(10), borderSide: BorderSide(color: glass.borderGlass)),
);

/// Section 1: General & 12-Language Selector with live Arabic RTL preview badge.
Widget buildGeneralSettingsSection(StudioSettingsController ctrl, StudioGlassTheme glass, bool isMicro) {
  final CapStudioL10n l10n = ctrl.l10n;
  final double gap = isMicro ? 4 : 6;
  return Column(
    crossAxisAlignment: CrossAxisAlignment.stretch,
    children: <Widget>[
      SettingsGlassCard(
        title: l10n.t('locale_label'),
        glass: glass,
        isMicro: isMicro,
        trailing: l10n.isRtl
            ? StudioBadgePill(
                key: const Key('settings_rtl_badge'),
                label: '${l10n.t('rtl_active')} · AR',
                accent: glass.accent,
                icon: Icons.format_textdirection_r_to_l_rounded,
              )
            : StudioBadgePill(
                key: const Key('settings_ltr_badge'),
                label: '${l10n.localeCode.toUpperCase()} · LTR',
                accent: glass.accent,
              ),
        child: Wrap(
          spacing: gap,
          runSpacing: gap,
          children: CapStudioL10n.localeInfos
              .map(
                (CapStudioLocaleInfo info) => SettingsPillChip(
                  key: Key('settings_locale_${info.code}'),
                  label: isMicro ? info.code.toUpperCase() : '${info.code.toUpperCase()} · ${info.nativeName}',
                  selected: ctrl.localeCode == info.code,
                  onTap: () => ctrl.setLocaleCode(info.code),
                  glass: glass,
                  isMicro: isMicro,
                ),
              )
              .toList(growable: false),
        ),
      ),
      SizedBox(height: isMicro ? 6 : 10),
      SettingsGlassCard(
        title: l10n.t('palette_label'),
        glass: glass,
        isMicro: isMicro,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Wrap(
              spacing: gap,
              runSpacing: gap,
              children: StudioPalettes.all
                  .map(
                    (StudioPalette p) => SettingsPillChip(
                      key: Key('settings_palette_${p.id.name}'),
                      label: p.name,
                      selected: ctrl.paletteId == p.id,
                      onTap: () => ctrl.setPaletteId(p.id),
                      glass: glass,
                      isMicro: isMicro,
                    ),
                  )
                  .toList(growable: false),
            ),
            SizedBox(height: isMicro ? 6 : 10),
            _toggleRow(
              switchKey: const Key('settings_reduce_transparency_switch'),
              label: l10n.t('settings_reduce_transparency'),
              value: ctrl.reduceTransparency,
              onChanged: ctrl.setReduceTransparency,
              glass: glass,
              isMicro: isMicro,
            ),
            SizedBox(height: gap),
            _toggleRow(
              switchKey: const Key('settings_autosave_switch'),
              label: l10n.t('settings_autosave'),
              value: ctrl.autoSaveEnabled,
              onChanged: ctrl.setAutoSaveEnabled,
              glass: glass,
              isMicro: isMicro,
            ),
          ],
        ),
      ),
    ],
  );
}

/// Section 2: Whisper Transcription & Export Defaults.
Widget buildTranscriptionSettingsSection(
  StudioSettingsController ctrl,
  TextEditingController exportFolderCtrl,
  StudioGlassTheme glass,
  bool isMicro,
) {
  final CapStudioL10n l10n = ctrl.l10n;
  final double gap = isMicro ? 4 : 6;
  return Column(
    crossAxisAlignment: CrossAxisAlignment.stretch,
    children: <Widget>[
      SettingsGlassCard(
        title: l10n.t('whisper_model_label'),
        glass: glass,
        isMicro: isMicro,
        trailing: StudioBadgePill(label: '${ctrl.whisperThreads}T', accent: glass.accent),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Wrap(
              spacing: gap,
              runSpacing: gap,
              children: StudioSettingsController.whisperModelTiers
                  .map(
                    (String tier) => SettingsPillChip(
                      key: Key('settings_whisper_$tier'),
                      label: tier,
                      selected: ctrl.whisperModel == tier,
                      onTap: () => ctrl.setWhisperModel(tier),
                      glass: glass,
                      isMicro: isMicro,
                    ),
                  )
                  .toList(growable: false),
            ),
            SizedBox(height: isMicro ? 6 : 10),
            Text(
              '${l10n.t('whisper_threads_label')}: ${ctrl.whisperThreads}',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(color: glass.textSecondary, fontSize: isMicro ? 10 : 12, fontWeight: FontWeight.w600),
            ),
            Slider(
              key: const Key('settings_threads_slider'),
              min: 1,
              max: 16,
              divisions: 15,
              value: ctrl.whisperThreads.toDouble(),
              activeColor: glass.accent,
              onChanged: (double v) => ctrl.setWhisperThreads(v.round()),
            ),
            _toggleRow(
              switchKey: const Key('settings_vad_switch'),
              label: l10n.t('whisper_vad_label'),
              value: ctrl.useVad,
              onChanged: ctrl.setUseVad,
              glass: glass,
              isMicro: isMicro,
            ),
          ],
        ),
      ),
      SizedBox(height: isMicro ? 6 : 10),
      SettingsGlassCard(
        title: l10n.t('export_folder_label'),
        glass: glass,
        isMicro: isMicro,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            TextField(
              key: const Key('settings_export_folder_field'),
              controller: exportFolderCtrl,
              onChanged: ctrl.setDefaultExportFolder,
              style: TextStyle(color: glass.textPrimary, fontSize: isMicro ? 10.5 : 12.5),
              decoration: _glassInput(glass),
            ),
            SizedBox(height: isMicro ? 6 : 8),
            _toggleRow(
              switchKey: const Key('settings_always_ask_switch'),
              label: l10n.t('export_always_ask'),
              value: ctrl.alwaysAskExportPath,
              onChanged: ctrl.setAlwaysAskExportPath,
              glass: glass,
              isMicro: isMicro,
            ),
          ],
        ),
      ),
    ],
  );
}

/// Section 3: AI & Secrets (BYOK) — OpenRouter & Local Ollama loopback-only.
Widget buildAiSecretsSettingsSection(
  StudioSettingsController ctrl,
  TextEditingController keyInputCtrl,
  StudioGlassTheme glass,
  bool isMicro,
) {
  final CapStudioL10n l10n = ctrl.l10n;
  return SettingsGlassCard(
    title: l10n.t('ai_provider_label'),
    glass: glass,
    isMicro: isMicro,
    trailing: StudioBadgePill(label: '127.0.0.1', accent: glass.accent),
    child: Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Wrap(
          spacing: isMicro ? 4 : 6,
          runSpacing: isMicro ? 4 : 6,
          children: <Widget>[
            SettingsPillChip(
              key: const Key('settings_provider_ollama'),
              label: isMicro ? 'Ollama' : l10n.t('ai_ollama_loopback'),
              selected: ctrl.aiProvider == 'ollama',
              onTap: () => ctrl.setAiProvider('ollama'),
              glass: glass,
              isMicro: isMicro,
            ),
            SettingsPillChip(
              key: const Key('settings_provider_openrouter'),
              label: 'OpenRouter',
              selected: ctrl.aiProvider == 'openrouter',
              onTap: () => ctrl.setAiProvider('openrouter'),
              glass: glass,
              isMicro: isMicro,
            ),
          ],
        ),
        SizedBox(height: isMicro ? 6 : 10),
        Text(
          'Ollama: ${ctrl.ollamaBaseUrl}',
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: TextStyle(color: glass.textSecondary, fontSize: isMicro ? 9.5 : 11.5),
        ),
        SizedBox(height: isMicro ? 6 : 10),
        Text(
          '${l10n.t('ai_key_masked_label')}: ${ctrl.hasByokKey ? ctrl.byokRedactedPreview : '—'}',
          key: const Key('settings_byok_preview'),
          maxLines: 2,
          overflow: TextOverflow.ellipsis,
          style: TextStyle(color: glass.textPrimary, fontSize: isMicro ? 10 : 12, fontWeight: FontWeight.w600),
        ),
        SizedBox(height: isMicro ? 6 : 8),
        TextField(
          key: const Key('settings_byok_input'),
          controller: keyInputCtrl,
          obscureText: true,
          style: TextStyle(color: glass.textPrimary, fontSize: isMicro ? 10.5 : 12),
          decoration: _glassInput(glass, hint: 'sk-or-...'),
        ),
        SizedBox(height: isMicro ? 6 : 8),
        Wrap(
          spacing: 6,
          runSpacing: 6,
          children: <Widget>[
            SettingsPillChip(
              key: const Key('settings_save_key_button'),
              label: 'Mask & Save',
              selected: true,
              onTap: () {
                ctrl.setByokSecret(keyInputCtrl.text);
                keyInputCtrl.clear();
              },
              glass: glass,
              isMicro: isMicro,
            ),
            SettingsPillChip(
              key: const Key('settings_clear_keys_button'),
              label: l10n.t('ai_clear_keys'),
              selected: false,
              onTap: () {
                keyInputCtrl.clear();
                ctrl.clearKeys();
              },
              glass: glass,
              isMicro: isMicro,
            ),
          ],
        ),
      ],
    ),
  );
}

/// Section 4: Local MCP Integrations (127.0.0.1 loopback-only).
Widget buildMcpSettingsSection(
  StudioSettingsController ctrl,
  McpClientTarget selectedTarget,
  ValueChanged<McpClientTarget> onSelectTarget,
  StudioGlassTheme glass,
  bool isMicro,
) {
  final CapStudioL10n l10n = ctrl.l10n;
  final String snippet = ctrl.mcpClientSnippet(selectedTarget);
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
              onTap: () => Clipboard.setData(ClipboardData(text: snippet)),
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
              snippet,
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
