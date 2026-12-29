// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';
import 'settings_controller.dart';
import '../studio_manager/emoji_pack_manager_dialog.dart';
import '../studio_manager/studio_manager_controller.dart';
import 'settings_sections.dart';

/// Five canonical sections of [StudioSettingsScreen].
enum SettingsSectionTab {
  general('settings_tab_general', Icons.language_rounded),
  transcription('settings_tab_transcription', Icons.graphic_eq_rounded),
  aiSecrets('settings_tab_ai', Icons.key_rounded),
  localMcp('settings_tab_mcp', Icons.hub_rounded),
  about('settings_tab_about', Icons.verified_user_rounded);

  const SettingsSectionTab(this.l10nKey, this.icon);

  final String l10nKey;
  final IconData icon;
}

/// Shared frosted Liquid Glass card wrapper respecting [StudioGlassTheme].
class SettingsGlassCard extends StatelessWidget {
  const SettingsGlassCard({
    super.key,
    required this.title,
    required this.glass,
    required this.isMicro,
    required this.child,
    this.trailing,
  });

  final String title;
  final StudioGlassTheme glass;
  final bool isMicro;
  final Widget child;
  final Widget? trailing;

  @override
  Widget build(BuildContext context) {
    final Text headerText = Text(
      title,
      maxLines: isMicro ? 2 : 1,
      overflow: TextOverflow.ellipsis,
      style: TextStyle(color: glass.textPrimary, fontSize: isMicro ? 11 : 13.5, fontWeight: FontWeight.w700),
    );
    return StudioGlassPanel(
      padding: EdgeInsets.all(isMicro ? 6 : 14),
      radius: isMicro ? 10 : 16,
      color: glass.cardSurface,
      borderColor: glass.borderSpecular,
      blurSigma: glass.blurSigma,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          if (isMicro) ...<Widget>[
            headerText,
            if (trailing != null) ...<Widget>[const SizedBox(height: 4), trailing!],
          ] else
            Row(
              children: <Widget>[
                Expanded(child: headerText),
                if (trailing != null) ...<Widget>[const SizedBox(width: 8), trailing!],
              ],
            ),
          SizedBox(height: isMicro ? 6 : 10),
          child,
        ],
      ),
    );
  }
}

/// Compact pill button safe for `120x240` micro viewports.
class SettingsPillChip extends StatelessWidget {
  const SettingsPillChip({
    super.key,
    required this.label,
    required this.selected,
    required this.onTap,
    required this.glass,
    required this.isMicro,
  });

  final String label;
  final bool selected;
  final VoidCallback onTap;
  final StudioGlassTheme glass;
  final bool isMicro;

  @override
  Widget build(BuildContext context) {
    return Material(
      color: Colors.transparent,
      child: InkWell(
        onTap: onTap,
        borderRadius: BorderRadius.circular(999),
        child: Container(
          padding: EdgeInsets.symmetric(horizontal: isMicro ? 6 : 10, vertical: isMicro ? 4 : 6),
          decoration: BoxDecoration(
            color: selected ? glass.accent : glass.elevatedSurface,
            borderRadius: BorderRadius.circular(999),
            border: Border.all(color: selected ? glass.accent : glass.borderGlass, width: 0.9),
          ),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: <Widget>[
              Flexible(
                child: Text(
                  label,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    color: selected ? glass.onAccent : glass.textPrimary,
                    fontSize: isMicro ? 9.5 : 11.5,
                    fontWeight: selected ? FontWeight.w700 : FontWeight.w500,
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

/// Unified Apple Liquid Glass Settings Screen supporting 12-language L10n,
/// live Arabic RTL switching, Whisper/Export defaults, BYOK secret redaction,
/// loopback-only Local MCP integration snippets, and Zero-GPL license info.
class StudioSettingsScreen extends StatefulWidget {
  const StudioSettingsScreen({
    super.key,
    this.controller,
    this.initialTab = SettingsSectionTab.general,
    this.onManageEmojiPacks,
  });

  final StudioSettingsController? controller;
  final SettingsSectionTab initialTab;
  final VoidCallback? onManageEmojiPacks;

  @override
  State<StudioSettingsScreen> createState() => _StudioSettingsScreenState();
}

class _StudioSettingsScreenState extends State<StudioSettingsScreen> {
  late StudioSettingsController _controller;
  late bool _ownsController;
  late SettingsSectionTab _activeTab;
  McpClientTarget _mcpTarget = McpClientTarget.claudeDesktop;
  late final TextEditingController _exportFolderController;
  late final TextEditingController _byokInputController;
  late final StudioManagerController _packController;

  @override
  void initState() {
    super.initState();
    _ownsController = widget.controller == null;
    _controller = widget.controller ?? StudioSettingsController();
    _activeTab = widget.initialTab;
    _exportFolderController = TextEditingController(text: _controller.defaultExportFolder);
    _byokInputController = TextEditingController();
    _packController = StudioManagerController();
    _controller.addListener(_onControllerChanged);
  }

  @override
  void didUpdateWidget(covariant StudioSettingsScreen oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.controller != widget.controller) {
      _controller.removeListener(_onControllerChanged);
      if (_ownsController) _controller.dispose();
      _ownsController = widget.controller == null;
      _controller = widget.controller ?? StudioSettingsController();
      _exportFolderController.text = _controller.defaultExportFolder;
      _controller.addListener(_onControllerChanged);
    }
  }

  void _onControllerChanged() {
    if (!mounted) return;
    if (_exportFolderController.text != _controller.defaultExportFolder) {
      _exportFolderController.text = _controller.defaultExportFolder;
    }
    setState(() {});
  }

  @override
  void dispose() {
    _controller.removeListener(_onControllerChanged);
    if (_ownsController) _controller.dispose();
    _exportFolderController.dispose();
    _byokInputController.dispose();
    _packController.dispose();
    super.dispose();
  }

  Widget _buildActiveSection(StudioGlassTheme glass, bool isMicro) => switch (_activeTab) {
    SettingsSectionTab.general => buildGeneralSettingsSection(_controller, glass, isMicro, onManageEmojiPacks: widget.onManageEmojiPacks ?? () => showEmojiPackManagerDialog(context, controller: _packController)),
    SettingsSectionTab.transcription => buildTranscriptionSettingsSection(_controller, _exportFolderController, glass, isMicro),
    SettingsSectionTab.aiSecrets => buildAiSecretsSettingsSection(_controller, _byokInputController, glass, isMicro),
    SettingsSectionTab.localMcp => buildMcpSettingsSection(
      _controller,
      _mcpTarget,
      (McpClientTarget t) => setState(() => _mcpTarget = t),
      glass,
      isMicro,
    ),
    SettingsSectionTab.about => buildAboutSettingsSection(_controller, glass, isMicro),
  };

  Widget _buildTabBar(CapStudioL10n l10n, StudioGlassTheme glass, bool isMicro) {
    return SingleChildScrollView(
      scrollDirection: Axis.horizontal,
      child: Row(
        children: SettingsSectionTab.values.map((SettingsSectionTab tab) {
          return Padding(
            padding: EdgeInsetsDirectional.only(end: isMicro ? 4 : 6),
            child: SettingsPillChip(
              key: Key('settings_tab_${tab.name}'),
              label: l10n.t(tab.l10nKey),
              selected: tab == _activeTab,
              onTap: () => setState(() => _activeTab = tab),
              glass: glass,
              isMicro: isMicro,
            ),
          );
        }).toList(growable: false),
      ),
    );
  }

  Widget _buildSidebar(CapStudioL10n l10n, StudioGlassTheme glass) {
    return StudioGlassPanel(
      padding: const EdgeInsets.all(10),
      radius: 16,
      color: glass.windowSurface,
      borderColor: glass.borderSpecular,
      blurSigma: glass.blurSigma,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        mainAxisSize: MainAxisSize.min,
        children: SettingsSectionTab.values.map((SettingsSectionTab tab) {
          final bool active = tab == _activeTab;
          return Padding(
            padding: const EdgeInsets.only(bottom: 4),
            child: Material(
              color: Colors.transparent,
              child: InkWell(
                key: Key('settings_tab_${tab.name}'),
                onTap: () => setState(() => _activeTab = tab),
                borderRadius: BorderRadius.circular(10),
                child: Container(
                  padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 8),
                  decoration: BoxDecoration(
                    color: active ? glass.accent : Colors.transparent,
                    borderRadius: BorderRadius.circular(10),
                  ),
                  child: Row(
                    children: <Widget>[
                      Icon(tab.icon, size: 15, color: active ? glass.onAccent : glass.textSecondary),
                      const SizedBox(width: 8),
                      Expanded(
                        child: Text(
                          l10n.t(tab.l10nKey),
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(
                            color: active ? glass.onAccent : glass.textPrimary,
                            fontSize: 12.5,
                            fontWeight: active ? FontWeight.w700 : FontWeight.w500,
                          ),
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            ),
          );
        }).toList(growable: false),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final CapStudioL10n l10n = _controller.l10n;
    final bool effectiveReduceTransparency =
        _controller.reduceTransparency || MediaQuery.highContrastOf(context);
    final ThemeData themeData = buildStudioThemeData(
      _controller.palette,
      reduceTransparency: effectiveReduceTransparency,
    );
    final StudioGlassTheme glass = StudioGlassTheme.fromPalette(
      _controller.palette,
      reduceTransparency: effectiveReduceTransparency,
    );

    return Directionality(
      textDirection: l10n.textDirection,
      child: Theme(
        data: themeData,
        child: Scaffold(
          backgroundColor: glass.canvasBackground,
          body: SafeArea(
            child: LayoutBuilder(
              builder: (BuildContext context, BoxConstraints constraints) {
                final bool isMicro = constraints.maxWidth < 260;
                final bool isWide = constraints.maxWidth >= 780;
                final Widget section = _buildActiveSection(glass, isMicro);
                return SingleChildScrollView(
                  padding: EdgeInsets.all(isMicro ? 4 : 14),
                  child: Center(
                    child: ConstrainedBox(
                      constraints: const BoxConstraints(maxWidth: 1040),
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.stretch,
                        children: <Widget>[
                          StudioGlassPanel(
                            padding: EdgeInsets.all(isMicro ? 6 : 12),
                            radius: isMicro ? 10 : 16,
                            color: glass.windowSurface,
                            borderColor: glass.borderSpecular,
                            blurSigma: glass.blurSigma,
                            child: Row(
                              children: <Widget>[
                                if (!isMicro) ...<Widget>[
                                  const CapStudioBrandMark(size: 26),
                                  const SizedBox(width: 10),
                                ],
                                Expanded(
                                  child: Text(
                                    l10n.t('settings_title'),
                                    key: const Key('settings_screen_title'),
                                    maxLines: 1,
                                    overflow: TextOverflow.ellipsis,
                                    style: TextStyle(
                                      color: glass.textPrimary,
                                      fontSize: isMicro ? 12 : 16,
                                      fontWeight: FontWeight.w700,
                                    ),
                                  ),
                                ),
                              ],
                            ),
                          ),
                          SizedBox(height: isMicro ? 6 : 12),
                          if (isWide)
                            Row(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: <Widget>[
                                SizedBox(width: 220, child: _buildSidebar(l10n, glass)),
                                const SizedBox(width: 14),
                                Expanded(child: section),
                              ],
                            )
                          else ...<Widget>[
                            _buildTabBar(l10n, glass, isMicro),
                            SizedBox(height: isMicro ? 6 : 10),
                            section,
                          ],
                        ],
                      ),
                    ),
                  ),
                );
              },
            ),
          ),
        ),
      ),
    );
  }
}
