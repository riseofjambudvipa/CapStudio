import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../../../../app/theme.dart';
import '../../../../app/theme_provider.dart';
import '../../../../core/logger/logger_service.dart';
import '../../../../core/settings/settings_service.dart';
import '../controllers/editor_controller.dart';
import '../controllers/editor_state.dart';
import 'panels/style_panel.dart';
import 'panels/word_panel.dart';
import 'panels/b_roll_panel.dart';
import 'panels/transcription_panel.dart';
import 'panels/debug_panel.dart';
import 'panels/export_panel.dart';
import 'panels/ai_tools_dashboard_view.dart';
import 'panels/hook_title_panel.dart';
import 'panels/effects_panel.dart';
import 'shortcuts_panel.dart';
import '../../../../l10n/app_localizations.dart';

class EditorSidebar extends ConsumerWidget {
  final Future<void> Function({
    required bool useMock,
    String? language,
    String? whisperCliPath,
    String? whisperModelPath,
    String? ffmpegCliPath,
    bool? useVad,
    double? vadThreshold,
    bool? translate,
  })? onRetranscribe;

  const EditorSidebar({
    super.key,
    this.onRetranscribe,
  });

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    ref.watch(themeProvider);
    final l10n = AppLocalizations.of(context);
    final currentTab = ref.watch(editorProvider.select((s) => s.activeTab));
    final isLandscape =
        MediaQuery.of(context).orientation == Orientation.landscape;
    final isDesktop = isLandscape || MediaQuery.of(context).size.width >= 600;

    return LayoutBuilder(builder: (context, constraints) {
        final maxW = constraints.maxWidth;
        final isNarrow = maxW < 340;
        final double tabHPad = maxW >= 520
            ? 18.0
            : (maxW >= 360
                ? ((maxW - 360.0) / 160.0 * 10.0 + 8.0).clamp(8.0, 18.0)
                : 7.0);
        final double tabFontSize = maxW >= 480 ? 13.0 : (maxW >= 360 ? 11.5 : 10.5);
        final double tabIconSize = maxW >= 480 ? 18.0 : (maxW >= 360 ? 16.0 : 14.0);

        Widget buildPanelContent() {
          return AnimatedSwitcher(
            duration: const Duration(milliseconds: 250),
            switchInCurve: Curves.easeInOut,
            switchOutCurve: Curves.easeInOut,
            layoutBuilder:
                (Widget? currentChild, List<Widget> previousChildren) {
              return Stack(
                alignment: Alignment.topLeft,
                fit: StackFit.expand,
                children: <Widget>[
                  ...previousChildren,
                  if (currentChild != null) currentChild,
                ],
              );
            },
            transitionBuilder: (Widget child, Animation<double> animation) {
              return FadeTransition(
                opacity: animation,
                child: SlideTransition(
                  position: Tween<Offset>(
                    begin: const Offset(0.04, 0.0),
                    end: Offset.zero,
                  ).animate(animation),
                  child: child,
                ),
              );
            },
            child: KeyedSubtree(
              key: ValueKey<EditorTab>(currentTab),
              child: switch (currentTab) {
                EditorTab.style => const StylePanel(),
                EditorTab.caption => WordPanel(onRetranscribe: onRetranscribe),
                EditorTab.broll => const BRollPanel(),
                EditorTab.clipping => const AiToolsDashboardView(),
                EditorTab.hookTitle => const HookTitlePanel(),
                EditorTab.effects => const EffectsPanel(),
                EditorTab.transcription =>
                  TranscriptionPanel(onRetranscribe: onRetranscribe),
                EditorTab.debug => const DebugPanel(),
                EditorTab.export => const ExportPanel(),
                EditorTab.shortcuts => const ShortcutsPanel(),
                EditorTab.trim => const SizedBox.shrink(),
              },
            ),
          );
        }

        // Modern Viral AI Studio: Render vertical left icon rail on desktop
        if (isDesktop && maxW >= 360) {
          return RepaintBoundary(
            child: Container(
              decoration: AppTheme.glassDecoration(
                borderRadius: 16,
                borderOpacity: 0.08,
                color: AppTheme.cardBg,
              ),
              child: Row(
                children: [
                  // Slim Vertical Icon Rail
                  Container(
                    width: 68,
                    decoration: BoxDecoration(
                      color: AppTheme.cardBgElevated.withValues(alpha: 0.35),
                      border: Border(
                        right: BorderSide(
                          color: AppTheme.borderGlass,
                          width: 1,
                        ),
                      ),
                    ),
                    child: SingleChildScrollView(
                      child: Column(
                        children: [
                          // Space for floating sidebar toggle button at top of rail
                          const SizedBox(height: 52),
                          _VerticalRailButton(
                            tabId: EditorTab.style,
                            icon: Icons.tune_rounded,
                            label: l10n?.editorTabStyles ?? 'Style',
                            currentTab: currentTab,
                          ),
                          _VerticalRailButton(
                            tabId: EditorTab.caption,
                            icon: Icons.closed_caption_outlined,
                            label: l10n?.editorTabCaptions ?? 'Captions',
                            currentTab: currentTab,
                          ),
                          _VerticalRailButton(
                            tabId: EditorTab.clipping,
                            icon: Icons.auto_awesome,
                            label: 'AI Tools',
                            currentTab: currentTab,
                          ),
                          _VerticalRailButton(
                            tabId: EditorTab.broll,
                            icon: Icons.video_library_outlined,
                            label: 'B-rolls',
                            currentTab: currentTab,
                          ),
                          _VerticalRailButton(
                            tabId: EditorTab.effects,
                            icon: Icons.auto_awesome_motion_rounded,
                            label: 'Effects',
                            currentTab: currentTab,
                          ),
                          if (kDebugMode || SettingsService.instance.enableDebugConsole)
                            _VerticalRailButton(
                              tabId: EditorTab.debug,
                              icon: Icons.terminal_outlined,
                              label: l10n?.editorTabDebug ?? 'Logs',
                              currentTab: currentTab,
                            ),
                          const SizedBox(height: 8),
                        ],
                      ),
                    ),
                  ),
                  // Active Panel Workspace
                  Expanded(
                    child: buildPanelContent(),
                  ),
                ],
              ),
            ),
          );
        }

        return RepaintBoundary(
            child: Container(
          decoration: AppTheme.glassDecoration(
            borderRadius: 0,
            borderOpacity: 0.08,
            color: AppTheme.cardBg.withValues(alpha: 0.55),
          ),
        child: Column(
          children: [
            // Render Tab Switcher header ONLY on Desktop
            if (isDesktop)
              Container(
                height: 52,
                width: double.infinity,
                decoration: AppTheme.glassDecoration(
                  color: AppTheme.transparent,
                  borderRadius: 0,
                  borderOpacity: 0.0,
                ).copyWith(
                  border: Border(
                    bottom: BorderSide(
                      color: AppTheme.borderGlass,
                      width: 1,
                    ),
                  ),
                ),
                child: SingleChildScrollView(
                  scrollDirection: Axis.horizontal,
                  child: Row(
                    children: [
                      _TabButton(
                        tabId: EditorTab.caption,
                        icon: Icons.closed_caption_outlined,
                        label: isNarrow
                            ? 'CC'
                            : (l10n?.editorTabCaptions ?? 'Captions'),
                        currentTab: currentTab,
                        horizontalPadding: tabHPad,
                        fontSize: tabFontSize,
                        iconSize: tabIconSize,
                      ),
                      _TabButton(
                        tabId: EditorTab.style,
                        icon: Icons.palette_outlined,
                        label: isNarrow
                            ? 'Style'
                            : (l10n?.editorTabStyles ?? 'Styles'),
                        currentTab: currentTab,
                        horizontalPadding: tabHPad,
                        fontSize: tabFontSize,
                        iconSize: tabIconSize,
                      ),
                      _TabButton(
                        tabId: EditorTab.clipping,
                        icon: Icons.auto_awesome,
                        label: isNarrow ? 'AI' : 'AI Tools',
                        currentTab: currentTab,
                        horizontalPadding: tabHPad,
                        fontSize: tabFontSize,
                        iconSize: tabIconSize,
                      ),
                      _TabButton(
                        tabId: EditorTab.broll,
                        icon: Icons.video_library_outlined,
                        label: 'B-Roll',
                        currentTab: currentTab,
                        horizontalPadding: tabHPad,
                        fontSize: tabFontSize,
                        iconSize: tabIconSize,
                      ),
                      _TabButton(
                        tabId: EditorTab.effects,
                        icon: Icons.auto_awesome_motion_rounded,
                        label: isNarrow ? 'FX' : 'Effects',
                        currentTab: currentTab,
                        horizontalPadding: tabHPad,
                        fontSize: tabFontSize,
                        iconSize: tabIconSize,
                      ),
                      if (kDebugMode || SettingsService.instance.enableDebugConsole)
                        _TabButton(
                          tabId: EditorTab.debug,
                          icon: Icons.terminal_outlined,
                          label: l10n?.editorTabDebug ?? 'Logs',
                          currentTab: currentTab,
                          horizontalPadding: tabHPad,
                          fontSize: tabFontSize,
                          iconSize: tabIconSize,
                        ),
                    ],
                  ),
                ),
              ),

            // Render Selected Tab Panel Content with Premium AnimatedSwitcher Slide+Fade
            Expanded(
              child: buildPanelContent(),
            ),
          ],
        ),
      ));
    });
  }
}

class _VerticalRailButton extends ConsumerStatefulWidget {
  final EditorTab tabId;
  final IconData icon;
  final String label;
  final EditorTab currentTab;

  const _VerticalRailButton({
    required this.tabId,
    required this.icon,
    required this.label,
    required this.currentTab,
  });

  @override
  ConsumerState<_VerticalRailButton> createState() => _VerticalRailButtonState();
}

class _VerticalRailButtonState extends ConsumerState<_VerticalRailButton> {
  bool _isHovered = false;

  @override
  Widget build(BuildContext context) {
    final isSelected = widget.currentTab == widget.tabId;
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 4),
      child: MouseRegion(
        cursor: SystemMouseCursors.click,
        onEnter: (_) => setState(() => _isHovered = true),
        onExit: (_) => setState(() => _isHovered = false),
        child: GestureDetector(
          onTap: () {
            if (widget.tabId == EditorTab.debug) {
              showDebugConsoleStudio(context);
            } else {
              ref.read(editorProvider.notifier).setActiveTab(widget.tabId);
              LoggerService.instance.log(LogLevel.action, 'EditorSidebar',
                  'Tab switched to: ${widget.label}');
            }
          },
          child: AnimatedContainer(
            duration: const Duration(milliseconds: 180),
            padding: const EdgeInsets.symmetric(vertical: 8),
            decoration: BoxDecoration(
              color: isSelected
                  ? AppTheme.accentOrange.withValues(alpha: AppTheme.isDark ? 0.22 : 0.16)
                  : (_isHovered
                      ? AppTheme.hoverBg
                      : AppTheme.transparent),
              borderRadius: BorderRadius.circular(10),
              border: isSelected
                  ? Border.all(color: AppTheme.accentOrange.withValues(alpha: 0.65), width: 1.5)
                  : Border.all(color: AppTheme.transparent, width: 1.5),
              boxShadow: isSelected
                  ? [
                      BoxShadow(
                        color: AppTheme.accentOrange.withValues(alpha: 0.2),
                        blurRadius: 6,
                        offset: const Offset(0, 2),
                      ),
                    ]
                  : null,
            ),
            child: Center(
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Icon(
                    widget.icon,
                    size: 20,
                    color: isSelected
                        ? AppTheme.accentOrange
                        : (_isHovered ? AppTheme.primaryText : AppTheme.secondaryText),
                  ),
                  const SizedBox(height: 4),
                  Text(
                    widget.label,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      fontSize: 10,
                      fontWeight: isSelected ? FontWeight.w800 : FontWeight.w500,
                      color: isSelected
                          ? AppTheme.accentOrange
                          : (_isHovered ? AppTheme.primaryText : AppTheme.secondaryText),
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}

class _TabButton extends ConsumerStatefulWidget {
  final EditorTab tabId;
  final IconData icon;
  final String label;
  final EditorTab currentTab;
  final double horizontalPadding;
  final double fontSize;
  final double iconSize;

  const _TabButton({
    required this.tabId,
    required this.icon,
    required this.label,
    required this.currentTab,
    this.horizontalPadding = 18.0,
    this.fontSize = 13.0,
    this.iconSize = 18.0,
  });

  @override
  ConsumerState<_TabButton> createState() => _TabButtonState();
}

class _TabButtonState extends ConsumerState<_TabButton> {
  bool _isHovered = false;

  @override
  Widget build(BuildContext context) {
    final isActive = widget.currentTab == widget.tabId;

    return MouseRegion(
      onEnter: (_) => setState(() => _isHovered = true),
      onExit: (_) => setState(() => _isHovered = false),
      child: AnimatedScale(
        scale: _isHovered ? 1.04 : 1.0,
        duration: const Duration(milliseconds: 150),
        curve: Curves.easeOutCubic,
        child: InkWell(
          onTap: () {
            if (widget.tabId == EditorTab.debug) {
              showDebugConsoleStudio(context);
            } else {
              ref.read(editorProvider.notifier).setActiveTab(widget.tabId);
              LoggerService.instance.log(LogLevel.action, 'EditorSidebar',
                  'Tab switched to: ${widget.label}');
            }
          },
          child: AnimatedContainer(
            duration: const Duration(milliseconds: 180),
            padding: EdgeInsets.symmetric(
              horizontal: widget.horizontalPadding,
              vertical: 12,
            ),
            decoration: AppTheme.glassDecoration(
              color: isActive
                  ? AppTheme.accentOrange.withValues(alpha: 0.06)
                  : (_isHovered
                      ? AppTheme.cardBgElevated
                      : AppTheme.transparent),
              borderRadius: 0,
              borderOpacity: isActive ? 0.35 : 0.0,
              glowColor: isActive ? AppTheme.accentOrange : null,
              glowOpacity: isActive ? 0.06 : 0.0,
            ).copyWith(
              border: Border(
                bottom: BorderSide(
                  color: isActive ? AppTheme.accentOrange : AppTheme.transparent,
                  width: 3.0,
                ),
              ),
            ),
            child: Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                Icon(
                  widget.icon,
                  size: widget.iconSize,
                  color:
                      isActive ? AppTheme.accentOrange : AppTheme.secondaryText,
                ),
                if (widget.label.isNotEmpty) ...[
                  const SizedBox(width: 5),
                  Flexible(
                    child: Text(
                      widget.label,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        fontSize: widget.fontSize,
                        fontWeight: FontWeight.w900,
                        color: isActive
                            ? AppTheme.primaryText
                            : AppTheme.secondaryText,
                      ),
                    ),
                  ),
                ],
              ],
            ),
          ),
        ),
      ),
    );
  }
}
