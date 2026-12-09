import 'dart:convert';
import 'dart:async';
import 'dart:io';
import 'dart:math' as math;
import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import '../../../../l10n/app_localizations.dart';
import 'package:go_router/go_router.dart';
import 'package:file_picker/file_picker.dart';
import 'package:path/path.dart' as p;
import 'package:desktop_drop/desktop_drop.dart';
import 'package:collection/collection.dart';
import '../../../../app/theme.dart';
import '../../../../app/theme_provider.dart';
import '../../../../core/database/schemas/project.dart';
import '../../../../core/logger/logger_service.dart';
import '../controllers/dashboard_controller.dart';
import '../widgets/asset_warning_banner.dart';
import '../../../../core/database/isar_service.dart';
import '../../../../core/utils/premium_blur_dialog.dart';
import '../../../../core/video/video_web_helper.dart';

import 'dashboard/welcome_hero.dart';
import 'dashboard/delete_confirm_dialog.dart';
import 'dashboard/project_card.dart';
import 'dashboard/import_sheet.dart';
import 'dashboard/demo_selector_dialog.dart';
import 'dashboard/bundle_import_helper.dart';
import 'dashboard/studio_creation_cards.dart';
import 'dashboard/faceless_video_creator_dialog.dart';
import 'dashboard/talking_avatar_dialog.dart';
import 'dashboard/magic_clips_dialog.dart';
import 'dashboard/localise_video_dialog.dart';
import 'dashboard/brand_kit_dialog.dart';
import 'dashboard/ai_thumbnail_dialog.dart';
import 'dashboard/projects_filter_bar.dart';

class DashboardScreen extends ConsumerStatefulWidget {
  const DashboardScreen({super.key});

  @override
  ConsumerState<DashboardScreen> createState() => _DashboardScreenState();
}

class _DashboardScreenState extends ConsumerState<DashboardScreen> {
  bool _isDragOver = false;
  String _projectSearchQuery = '';
  bool _isArchiveSelected = false;
  String _sortOption = 'newest';
  final List<String> _folders = ['All Projects'];
  String _selectedFolder = 'All Projects';
  final Map<String, String> _projectFolderMap = {};

  Future<void> _loadSavedFolders() async {
    try {
      final prefs = await SharedPreferences.getInstance();
      final saved = prefs.getStringList('capstudio_dashboard_folders');
      final rawMap = prefs.getString('capstudio_project_folder_map');
      Map<String, String> parsedMap = {};
      if (rawMap != null && rawMap.isNotEmpty) {
        final decoded = jsonDecode(rawMap);
        if (decoded is Map) {
          parsedMap = decoded.map((k, v) => MapEntry(k.toString(), v.toString()));
        }
      }
      if (mounted) {
        setState(() {
          if (saved != null && saved.isNotEmpty) {
            _folders
              ..clear()
              ..add('All Projects')
              ..addAll(saved.where((f) => f != 'All Projects'));
          }
          _projectFolderMap
            ..clear()
            ..addAll(parsedMap);
        });
      }
    } catch (e) {
      LoggerService.instance.debug('DashboardScreen load folders error: $e');
    }
  }

  Future<void> _saveFolders() async {
    try {
      final prefs = await SharedPreferences.getInstance();
      await prefs.setStringList('capstudio_dashboard_folders', _folders);
      await prefs.setString('capstudio_project_folder_map', jsonEncode(_projectFolderMap));
    } catch (e) {
      LoggerService.instance.debug('DashboardScreen save folders error: $e');
    }
  }

  Future<void> _deleteFolder(String folder) async {
    if (folder == 'All Projects') return;
    setState(() {
      _folders.remove(folder);
      _projectFolderMap.removeWhere((_, v) => v == folder);
      if (_selectedFolder == folder) {
        _selectedFolder = 'All Projects';
      }
    });
    await _saveFolders();
  }

  Future<void> _moveProjectToFolder(String projectId, String folder) async {
    setState(() {
      if (folder == 'All Projects') {
        _projectFolderMap.remove(projectId);
      } else {
        _projectFolderMap[projectId] = folder;
      }
    });
    await _saveFolders();
  }

  Future<void> _showNewFolderDialog() async {
    final controller = TextEditingController();
    await showDialog<void>(
      context: context,
      builder: (context) => PremiumBlurDialog(
        maxWidth: 380,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              'Create New Folder',
              style: TextStyle(
                fontSize: 16,
                fontWeight: FontWeight.bold,
                color: AppTheme.primaryText,
              ),
            ),
            const SizedBox(height: 12),
            TextField(
              controller: controller,
              autofocus: true,
              style: TextStyle(fontSize: 13, color: AppTheme.primaryText),
              decoration: InputDecoration(
                hintText: 'Folder name (e.g. Shorts, Podcasts)',
                hintStyle: TextStyle(color: AppTheme.mutedText),
                filled: true,
                fillColor: AppTheme.cardBgElevated,
                border: OutlineInputBorder(borderRadius: BorderRadius.circular(8)),
              ),
            ),
            const SizedBox(height: 16),
            Row(
              mainAxisAlignment: MainAxisAlignment.end,
              children: [
                TextButton(
                  onPressed: () => Navigator.pop(context),
                  child: Text('Cancel', style: TextStyle(color: AppTheme.secondaryText)),
                ),
                const SizedBox(width: 8),
                ElevatedButton(
                  onPressed: () {
                    final name = controller.text.trim();
                    if (name.isNotEmpty && !_folders.contains(name)) {
                      setState(() {
                        _folders.add(name);
                        _selectedFolder = name;
                      });
                      _saveFolders();
                    }
                    Navigator.pop(context);
                  },
                  style: ElevatedButton.styleFrom(
                    backgroundColor: AppTheme.accentOrange,
                    foregroundColor: AppTheme.onAccentText,
                  ),
                  child: const Text('Create Folder'),
                ),
              ],
            ),
          ],
        ),
      ),
    );
    controller.dispose();
  }

  @override
  void initState() {
    super.initState();
    _loadSavedFolders();
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (mounted) {
        final backupPath = IsarService.instance.lastAutoRecoveredBackupPath;
        if (backupPath != null) {
          IsarService.instance.lastAutoRecoveredBackupPath = null; // Clear so it only shows once
          final l10n = AppLocalizations.of(context);
          showDialog<void>(
            context: context,
            builder: (context) => PremiumBlurDialog(
              maxWidth: 450,
              glowColor: AppTheme.accentOrange,
              glowOpacity: 0.1,
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    l10n?.dbRecoveredTitle ?? 'Database Automatically Recovered',
                    style: TextStyle(
                      fontSize: 16,
                      fontWeight: FontWeight.bold,
                      color: AppTheme.primaryText,
                    ),
                  ),
                  const SizedBox(height: 12),
                  Text(
                    l10n?.dbRecoveredBody(backupPath) ?? 'A database schema mismatch or corruption was detected. '
                    'The database was reset, and your previous data was backed up to:\n\n$backupPath',
                    style: TextStyle(color: AppTheme.secondaryText, fontSize: 13),
                  ),
                  const SizedBox(height: 20),
                  Row(
                    mainAxisAlignment: MainAxisAlignment.end,
                    children: [
                      TextButton(
                        onPressed: () => Navigator.pop(context),
                        child: Text(l10n?.okLabel ?? 'OK', style: TextStyle(color: AppTheme.secondaryText)),
                      ),
                    ],
                  ),
                ],
              ),
            ),
          );
        }
      }
    });
  }

  @override
  void dispose() {
    super.dispose();
  }

  void _showImportDialog(String filePath, {required bool isDemo}) {
    showDialog<void>(
      context: context,
      barrierDismissible: false,
      builder: (context) => ImportVideoDialog(filePath: filePath, isDemo: isDemo),
    );
  }

  Future<void> _pickVideoFile({required bool isDemo}) async {
    final result = await FilePicker.pickFiles(
      type: FileType.video,
    );

    if (!mounted) return;

    final pickedFile = result?.files.firstOrNull;
    final pickedPath = pickedFile == null ? null : (kIsWeb ? (getPlatformFilePathWeb(pickedFile) ?? pickedFile.name) : pickedFile.path);
    if (pickedPath != null) {
      _showImportDialog(pickedPath, isDemo: isDemo);
    }
  }

  Future<void> _startDemoMode(bool isLandscape) async {
    final l10n = AppLocalizations.of(context);
    try {
      unawaited(showDialog(
        context: context,
        barrierDismissible: false,
        builder: (context) => Center(
          child: CircularProgressIndicator(
            valueColor: AlwaysStoppedAnimation(AppTheme.accentOrange),
          ),
        ),
      ));
      
      final demoPath = await DemoSelectorDialog.prepareDemoVideo(isLandscape);
      
      if (mounted) {
        Navigator.pop(context); // Close the loading dialog
        _showImportDialog(demoPath, isDemo: true);
      }
    } catch (e) {
      if (mounted) {
        Navigator.pop(context); // Close loading if open
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text(l10n?.errorDemoLoadFailed(e.toString()) ?? 'Failed to load demo video: $e'),
            backgroundColor: AppTheme.accentRed,
          ),
        );
      }
    }
  }

  Widget _buildTopNavTab({required String label, required bool isActive, required VoidCallback onTap}) {
    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(6),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
        decoration: BoxDecoration(
          color: isActive ? AppTheme.accentOrange.withValues(alpha: 0.12) : AppTheme.transparent,
          borderRadius: BorderRadius.circular(6),
          border: isActive ? Border.all(color: AppTheme.accentOrange.withValues(alpha: 0.35)) : null,
        ),
        child: Text(
          label,
          style: TextStyle(
            fontSize: 12,
            fontWeight: isActive ? FontWeight.bold : FontWeight.w600,
            color: isActive ? AppTheme.accentOrange : AppTheme.secondaryText,
          ),
        ),
      ),
    );
  }

  void _showDemoSelectorDialog() {
    showDialog<void>(
      context: context,
      builder: (context) => DemoSelectorDialog(
        onSelectDemo: (isLandscape) => _startDemoMode(isLandscape),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final mediaData = MediaQuery.of(context).copyWith(
      textScaler: MediaQuery.of(context).textScaler.clamp(
        minScaleFactor: 1.0,
        maxScaleFactor: 1.15,
      ),
    );

    ref.listen<String?>(
      dashboardProvider.select((s) => s.errorMessage),
      (prev, next) {
        if (next != null && next.isNotEmpty && mounted) {
          ScaffoldMessenger.of(context).showSnackBar(
            SnackBar(
              content: Text(next),
              backgroundColor: AppTheme.accentRed,
            ),
          );
        }
      },
    );

    final state = ref.watch(dashboardProvider);
    final theme = ref.watch(themeProvider);
    final l10n = AppLocalizations.of(context);

    final mainContent = LayoutBuilder(
      builder: (context, constraints) {
        final isMobile = constraints.maxWidth < 600;
        final isSmallHeight = constraints.maxHeight < 550;
        final padding = (isMobile || isSmallHeight) ? 16.0 : 32.0;

        return Stack(
          children: [
            // Glowing Ambient background gradients
            Positioned.fill(
              child: RepaintBoundary(
                child: CustomPaint(
                  painter: GlowingBackgroundPainter(
                    primaryGlow: theme.accentOrange,
                    secondaryGlow: theme.accentCyan,
                    devicePixelRatio: MediaQuery.of(context).devicePixelRatio,
                  ),
                ),
              ),
            ),
            // Background layout
            Padding(
              padding: EdgeInsets.all(padding),
              child: CustomScrollView(
                slivers: [
                  // Asset status banner (required warnings or optional pack discovery)
                  const SliverToBoxAdapter(
                    child: AssetWarningBanner(),
                  ),
                  // Header Section
                  SliverToBoxAdapter(
                    child: Padding(
                      padding: const EdgeInsets.symmetric(vertical: 8.0),
                      child: FittedBox(
                        fit: BoxFit.scaleDown,
                        alignment: Alignment.centerLeft,
                        child: SizedBox(
                          width: math.max(constraints.maxWidth - padding * 2, isMobile ? 320.0 : 600.0),
                          child: Row(
                            mainAxisAlignment: MainAxisAlignment.spaceBetween,
                            crossAxisAlignment: CrossAxisAlignment.center,
                            children: [
                          // Left side: Title and Offline status badge (top-left)
                          Flexible(
                            child: Row(
                              mainAxisSize: MainAxisSize.min,
                              children: [
                                Flexible(
                                  child: Text(
                                    'CapStudio',
                                    maxLines: 1,
                                    overflow: TextOverflow.ellipsis,
                                    style: TextStyle(
                                      fontSize: isMobile ? 18 : 22,
                                      fontWeight: FontWeight.w900,
                                      color: AppTheme.accentOrange,
                                      letterSpacing: isMobile ? 0.5 : 2.0,
                                    ),
                                  ),
                                ),
                                SizedBox(width: isMobile ? 6 : 10),
                              Container(
                                padding: EdgeInsets.symmetric(horizontal: isMobile ? 5 : 8, vertical: 2),
                                decoration: AppTheme.glassDecoration(
                                  color: AppTheme.accentGreen.withValues(alpha: 0.1),
                                  borderRadius: 4,
                                  borderOpacity: 0.3,
                                ),
                                child: Row(
                                  mainAxisSize: MainAxisSize.min,
                                  children: [
                                    Container(
                                      width: 5,
                                      height: 5,
                                      decoration: BoxDecoration(
                                        color: AppTheme.accentGreen,
                                        shape: BoxShape.circle,
                                      ),
                                    ),
                                    SizedBox(width: isMobile ? 3 : 6),
                                    Text(
                                      isMobile ? 'OFFLINE' : (l10n?.statusLocalOffline ?? 'LOCAL OFFLINE'),
                                      style: TextStyle(
                                        color: AppTheme.accentGreen,
                                        fontSize: isMobile ? 8 : 9,
                                        fontWeight: FontWeight.w900,
                                        letterSpacing: 0.8,
                                      ),
                                    ),
                                  ],
                                ),
                              ),
                              if (constraints.maxWidth >= 850) ...[
                                const SizedBox(width: 20),
                                _buildTopNavTab(
                                  label: 'Projects',
                                  isActive: true,
                                  onTap: () => ref.read(dashboardProvider.notifier).loadProjects(),
                                ),
                                const SizedBox(width: 6),
                                _buildTopNavTab(
                                  label: '16 Tools',
                                  isActive: false,
                                  onTap: () => context.push('/tools'),
                                ),
                                const SizedBox(width: 6),
                                _buildTopNavTab(
                                  label: 'API & MCP',
                                  isActive: false,
                                  onTap: () => context.push('/integrations'),
                                ),
                              ],
                            ],
                          ),
                        ),
                        // Right side: Theme and Settings buttons (top-right)
                        Row(
                            mainAxisSize: MainAxisSize.min,
                            children: [
                              // Light / Dark mode toggle
                              Container(
                                width: isMobile ? 40 : 36,
                                height: isMobile ? 40 : 36,
                                decoration: AppTheme.glassDecoration(
                                  color: AppTheme.cardBg,
                                  borderRadius: 10,
                                  borderOpacity: 0.08,
                                ),
                                child: IconButton(
                                  padding: EdgeInsets.zero,
                                  iconSize: 18,
                                  icon: Icon(
                                    theme.isDark ? Icons.wb_sunny_rounded : Icons.nightlight_round,
                                    color: AppTheme.accentOrange,
                                  ),
                                  tooltip: theme.isDark ? 'Switch to Light Mode' : 'Switch to Dark Mode',
                                  onPressed: () {
                                    ref.read(themeProvider.notifier).toggleBrightness();
                                  },
                                ),
                              ),
                              SizedBox(width: isMobile ? 6 : 8),
                              // Small Theme Palette Icon Button
                              Container(
                                width: isMobile ? 40 : 36,
                                height: isMobile ? 40 : 36,
                                decoration: AppTheme.glassDecoration(
                                  color: AppTheme.cardBg,
                                  borderRadius: 10,
                                  borderOpacity: 0.08,
                                ),
                                child: Theme(
                                  data: Theme.of(context).copyWith(
                                    splashColor: AppTheme.transparent,
                                    highlightColor: AppTheme.transparent,
                                  ),
                                  child: PopupMenuButton<ThemePalette>(
                                    padding: EdgeInsets.zero,
                                    constraints: BoxConstraints(
                                      minWidth: math.min(160.0, MediaQuery.of(context).size.width),
                                    ),
                                    iconSize: 18,
                                    icon: Icon(Icons.palette_outlined, color: AppTheme.accentOrange),
                                    tooltip: l10n?.tooltipTheme ?? 'Theme Palette',
                                    offset: const Offset(0, 40),
                                    shape: RoundedRectangleBorder(
                                      borderRadius: BorderRadius.circular(8),
                                      side: BorderSide(color: AppTheme.borderGlass),
                                    ),
                                    color: AppTheme.cardBg,
                                    onSelected: (val) {
                                      ref.read(themeProvider.notifier).setPalette(val);
                                      LoggerService.instance.log(LogLevel.action, 'Dashboard', 'Global theme palette changed to: ${val.name}');
                                    },
                                    itemBuilder: (context) => ThemePalette.values
                                        .map(
                                          (p) {
                                            final pData = AppThemeData.getThemeFor(palette: p, isDark: theme.isDark);
                                            final isSelected = theme.activePalette == p;
                                            return PopupMenuItem(
                                              value: p,
                                              child: Row(
                                                children: [
                                                  Container(
                                                    width: 12,
                                                    height: 12,
                                                    decoration: BoxDecoration(
                                                      gradient: LinearGradient(
                                                        colors: [pData.accentPrimary, pData.accentSecondary],
                                                      ),
                                                      shape: BoxShape.circle,
                                                    ),
                                                  ),
                                                  const SizedBox(width: 8),
                                                  Expanded(
                                                    child: Text(
                                                      p.displayName,
                                                      style: TextStyle(
                                                        fontSize: 11,
                                                        fontWeight: isSelected ? FontWeight.bold : FontWeight.w500,
                                                        color: isSelected ? AppTheme.accentOrange : AppTheme.primaryText,
                                                      ),
                                                    ),
                                                  ),
                                                  if (isSelected)
                                                    Icon(Icons.check, size: 14, color: AppTheme.accentOrange),
                                                ],
                                              ),
                                            );
                                          },
                                        )
                                        .toList(),
                                  ),
                                ),
                              ),
                              SizedBox(width: isMobile ? 6 : 8),
                              // 16 Content Tools Button
                              Container(
                                width: isMobile ? 40 : 36,
                                height: isMobile ? 40 : 36,
                                decoration: AppTheme.glassDecoration(
                                  color: AppTheme.cardBg,
                                  borderRadius: 10,
                                  borderOpacity: 0.08,
                                ),
                                child: IconButton(
                                  padding: EdgeInsets.zero,
                                  iconSize: 18,
                                  icon: Icon(Icons.auto_awesome_rounded, color: AppTheme.accentOrange),
                                  tooltip: '16 Content Tools',
                                  onPressed: () => context.push('/tools'),
                                ),
                              ),
                              SizedBox(width: isMobile ? 6 : 8),
                              // API & MCP Integrations Button
                              Container(
                                width: isMobile ? 40 : 36,
                                height: isMobile ? 40 : 36,
                                decoration: AppTheme.glassDecoration(
                                  color: AppTheme.cardBg,
                                  borderRadius: 10,
                                  borderOpacity: 0.08,
                                ),
                                child: IconButton(
                                  padding: EdgeInsets.zero,
                                  iconSize: 18,
                                  icon: Icon(Icons.hub_rounded, color: AppTheme.accentLime),
                                  tooltip: 'API & MCP Integrations',
                                  onPressed: () => context.push('/integrations'),
                                ),
                              ),
                              SizedBox(width: isMobile ? 6 : 8),
                              // Small Settings Icon Button
                              Container(
                                width: isMobile ? 40 : 36,
                                height: isMobile ? 40 : 36,
                                decoration: AppTheme.glassDecoration(
                                  color: AppTheme.cardBg,
                                  borderRadius: 10,
                                  borderOpacity: 0.08,
                                ),
                                child: IconButton(
                                  padding: EdgeInsets.zero,
                                  iconSize: 18,
                                  icon: Icon(Icons.settings_outlined, color: AppTheme.accentOrange),
                                  onPressed: () {
                                    context.push('/settings');
                                  },
                                  tooltip: l10n?.tooltipSettings ?? 'Settings',
                                ),
                              ),
                            ],
                          ),
                        ],
                      ),
                    ),
                  ),
                ),
              ),
                  const SliverToBoxAdapter(child: SizedBox(height: 4)),
                  if (!isSmallHeight) ...[
                    SliverToBoxAdapter(
                      child: Text(
                        l10n?.dashboardSubtitle ??
                            'Professional local-first caption editor and subtitle export suite.',
                        style: Theme.of(context).textTheme.bodyMedium,
                      ),
                    ),
                    SliverToBoxAdapter(
                      child: SizedBox(height: isMobile ? 20 : 32),
                    ),
                  ] else ...[
                    const SliverToBoxAdapter(
                      child: SizedBox(height: 6),
                    ),
                  ],

                  // Main Dashboard Body slivers
                  ..._buildSliverBody(state, isMobile, isSmallHeight),
                ],
              ),
            ),

            if (state.isLoading)
              Container(
                color: AppTheme.isLight
                    ? AppTheme.cardBg.withValues(alpha: 0.6)
                    : AppTheme.background.withValues(alpha: 0.85),
                child: Center(
                  child: Container(
                    width: isMobile ? constraints.maxWidth - 48 : 380,
                    padding: EdgeInsets.all(isMobile ? 24 : 32),
                    decoration: AppTheme.glassDecoration(
                      color: AppTheme.cardBg,
                      borderRadius: 16,
                      borderOpacity: 0.12,
                    ),
                    child: Column(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        CircularProgressIndicator(
                          valueColor: AlwaysStoppedAnimation(AppTheme.accentOrange),
                        ),
                        const SizedBox(height: 24),
                        Text(
                          state.importStatusText,
                          style: Theme.of(context).textTheme.titleMedium?.copyWith(
                            fontWeight: FontWeight.bold,
                          ),
                          textAlign: TextAlign.center,
                        ),
                        const SizedBox(height: 12),
                        LinearProgressIndicator(
                          value: state.importProgress,
                          color: AppTheme.accentOrange,
                          backgroundColor: AppTheme.dividerColor,
                        ),
                        const SizedBox(height: 8),
                        Text(
                          AppLocalizations.of(context)?.importProgressPercent((state.importProgress * 100).toInt())
                              ?? '${(state.importProgress * 100).toInt()}% Completed',
                          style: Theme.of(context).textTheme.bodyMedium,
                        ),
                      ],
                    ),
                  ),
                ),
              ),
            if (_isDragOver)
              Positioned.fill(
                child: Container(
                  color: AppTheme.isLight
                      ? AppTheme.cardBg.withValues(alpha: 0.6)
                      : AppTheme.background.withValues(alpha: 0.85),
                  child: Center(
                    child: Container(
                      constraints: const BoxConstraints(maxWidth: 320, maxHeight: 200),
                      margin: const EdgeInsets.all(16),
                      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 12),
                      decoration: AppTheme.glassDecoration(
                        color: AppTheme.cardBg.withValues(alpha: 0.5),
                        borderRadius: 16,
                        borderOpacity: 0.0,
                        glowColor: AppTheme.accentOrange,
                        glowOpacity: 0.12,
                      ).copyWith(
                        border: Border.all(
                          color: AppTheme.accentOrange,
                          width: 3,
                        ),
                      ),
                      child: SingleChildScrollView(
                        child: Column(
                          mainAxisAlignment: MainAxisAlignment.center,
                          mainAxisSize: MainAxisSize.min,
                          children: [
                            Icon(Icons.cloud_upload_outlined, size: 56, color: AppTheme.accentOrange),
                            const SizedBox(height: 12),
                          Text(
                            l10n?.dropVideoHere ?? 'DROP VIDEO HERE',
                            style: TextStyle(
                              color: AppTheme.primaryText,
                              fontWeight: FontWeight.w900,
                              fontSize: 18,
                              letterSpacing: 1.5,
                            ),
                          ),
                          const SizedBox(height: 8),
                          Text(
                            l10n?.dropVideoSupported ?? 'Supports MP4, MOV, AVI, etc.',
                            style: TextStyle(
                              color: AppTheme.secondaryText,
                              fontSize: 12,
                            ),
                          ),
                        ],
                      ),
                    ),
                  ),
                ),
              ),
            ),
          ],
        );
      },
    );

    return MediaQuery(
      data: mediaData,
      child: Scaffold(
        body: (!kIsWeb && (Platform.isAndroid || Platform.isIOS))
            ? SafeArea(child: mainContent)
            : DropTarget(
                onDragDone: (details) {
                  setState(() => _isDragOver = false);
                  if (details.files.isNotEmpty) {
                    final bundleFile = details.files.firstWhereOrNull((f) {
                      final ext = p.extension(f.path).toLowerCase();
                      return ext == '.capstudio' || ext == '.json';
                    });
                    if (bundleFile != null) {
                      ref.read(dashboardProvider.notifier).importProjectBundle(filePath: bundleFile.path).then((proj) {
                        if (proj != null && context.mounted) {
                          context.go('/editor/${proj.projectId}');
                        }
                      });
                      return;
                    }

                    final videoFile = details.files.firstWhereOrNull((f) {
                      final ext = p.extension(f.path).toLowerCase();
                      return ['.mp4', '.mov', '.avi', '.mkv', '.webm', '.m4v'].contains(ext);
                    });
                    if (videoFile != null) {
                      _showImportDialog(videoFile.path, isDemo: false);
                    } else {
                      ScaffoldMessenger.of(context).showSnackBar(
                        SnackBar(
                          content: Text(
                            AppLocalizations.of(context)?.errorInvalidDropFileFormat
                                ?? 'Invalid file format. Please drop a video file or .capstudio bundle.',
                          ),
                          backgroundColor: AppTheme.accentRed,
                        ),
                      );
                    }
                  }
                },
                onDragEntered: (details) => setState(() => _isDragOver = true),
                onDragExited: (details) => setState(() => _isDragOver = false),
                child: mainContent,
              ),
      ),
    );
  }

  /// Builds the body slivers for the dashboard.
  List<Widget> _buildSliverBody(DashboardState state, bool isMobile, bool isSmallHeight) {
    final filteredProjects = state.projects.where((p) {
      if (_isArchiveSelected) {
        if (p.status != 'archived') return false;
      } else {
        if (p.status == 'archived') return false;
      }
      if (_selectedFolder != 'All Projects') {
        final assignedFolder = _projectFolderMap[p.projectId] ?? 'All Projects';
        if (assignedFolder != _selectedFolder) return false;
      }
      if (_projectSearchQuery.isNotEmpty) {
        final q = _projectSearchQuery.toLowerCase();
        final matchName = p.name.toLowerCase().contains(q);
        final matchVideo = p.videoPath.toLowerCase().contains(q);
        if (!matchName && !matchVideo) return false;
      }
      return true;
    }).toList();

    final creationCards = StudioCreationCards(
      onGenerateCaptions: state.isLoading ? () {} : () => _pickVideoFile(isDemo: false),
      onLocaliseMax: state.isLoading ? () {} : () => LocaliseVideoDialog.show(context),
      onFacelessVideos: state.isLoading ? () {} : () => FacelessVideoCreatorDialog.show(context),
      onTalkingAvatar: state.isLoading ? () {} : () => TalkingAvatarDialog.show(context),
      onMagicClips: state.isLoading ? () {} : () => MagicClipsDialog.show(context),
      onBrandKits: () => BrandKitDialog.show(context),
      onAiThumbnails: () => AiThumbnailDialog.show(context),
      onDemoMode: state.isLoading ? () {} : () => _showDemoSelectorDialog(),
      onOpenTools: () => context.push('/tools'),
      onOpenIntegrations: () => context.push('/integrations'),
    );

    // Apply sorting (Studio Sort)
    if (_sortOption == 'az') {
      filteredProjects.sort((a, b) => a.name.toLowerCase().compareTo(b.name.toLowerCase()));
    } else if (_sortOption == 'duration') {
      filteredProjects.sort((a, b) => b.duration.compareTo(a.duration));
    } else {
      filteredProjects.sort((a, b) => b.createdAt.compareTo(a.createdAt));
    }

    final filterBar = ProjectsFilterBar(
      searchQuery: _projectSearchQuery,
      onSearchChanged: (val) => setState(() => _projectSearchQuery = val),
      isArchiveSelected: _isArchiveSelected,
      onTabChanged: (val) => setState(() => _isArchiveSelected = val),
      totalCount: filteredProjects.length,
      onImport: () => pickAndImportProjectBundle(context, ref),
      onQuickCreate: state.isLoading ? null : () => _pickVideoFile(isDemo: false),
      sortOption: _sortOption,
      onSortChanged: (val) => setState(() => _sortOption = val),
      folders: _folders,
      selectedFolder: _selectedFolder,
      onFolderSelected: (folder) => setState(() => _selectedFolder = folder),
      onNewFolder: _showNewFolderDialog,
      onDeleteFolder: _deleteFolder,
    );

    if (isMobile) {
      return [
        SliverToBoxAdapter(
          child: _maybeAnimate(creationCards, beginY: 0.08, duration: const Duration(milliseconds: 350)),
        ),
        SliverToBoxAdapter(
          child: SizedBox(height: isSmallHeight ? 14 : 22),
        ),
        SliverToBoxAdapter(child: filterBar),
        const SliverToBoxAdapter(child: SizedBox(height: 12)),
        // Projects List
        filteredProjects.isEmpty
            ? const SliverToBoxAdapter(
                child: WelcomeHero(),
              )
            : SliverList(
                delegate: SliverChildBuilderDelegate(
                  (context, index) {
                    final project = filteredProjects[index];
                    return Padding(
                      padding: const EdgeInsets.only(bottom: 12),
                      child: _maybeAnimate(
                        SizedBox(
                          height: 154,
                          child: HoverableProjectCard(
                            project: project,
                            onEdit: () => context.go('/editor/${project.projectId}'),
                            onRename: () => _showRenameDialog(project),
                            onDelete: () => _showDeleteConfirm(project),
                            folders: _folders,
                            currentFolder: _projectFolderMap[project.projectId] ?? 'All Projects',
                            onMoveToFolder: (folder) => _moveProjectToFolder(project.projectId, folder),
                          ),
                        ),
                        delay: Duration(milliseconds: index * 50),
                        beginX: 0.05,
                      ),
                    );
                  },
                  childCount: filteredProjects.length,
                ),
              ),
        SliverToBoxAdapter(
          child: SizedBox(height: MediaQuery.of(context).padding.bottom + 24),
        ),
      ];
    } else {
      return [
        SliverToBoxAdapter(
          child: _maybeAnimate(creationCards, beginY: 0.08, duration: const Duration(milliseconds: 350)),
        ),
        SliverToBoxAdapter(
          child: SizedBox(height: isSmallHeight ? 16 : 28),
        ),
        SliverToBoxAdapter(child: filterBar),
        SliverToBoxAdapter(
          child: SizedBox(height: isSmallHeight ? 8 : 16),
        ),
        // Projects Grid
        filteredProjects.isEmpty
            ? const SliverToBoxAdapter(
                child: WelcomeHero(),
              )
            : SliverGrid(
                gridDelegate: SliverGridDelegateWithMaxCrossAxisExtent(
                  maxCrossAxisExtent: 320,
                  crossAxisSpacing: 16,
                  mainAxisSpacing: 16,
                  mainAxisExtent: isSmallHeight ? 136 : 154,
                ),
                delegate: SliverChildBuilderDelegate(
                  (context, index) {
                    final project = filteredProjects[index];
                    return _maybeAnimate(
                      HoverableProjectCard(
                        project: project,
                        onEdit: () => context.go('/editor/${project.projectId}'),
                        onRename: () => _showRenameDialog(project),
                        onDelete: () => _showDeleteConfirm(project),
                        folders: _folders,
                        currentFolder: _projectFolderMap[project.projectId] ?? 'All Projects',
                        onMoveToFolder: (folder) => _moveProjectToFolder(project.projectId, folder),
                      ),
                      delay: Duration(milliseconds: index * 50),
                      beginY: 0.08,
                    );
                  },
                  childCount: filteredProjects.length,
                ),
              ),
        SliverToBoxAdapter(
          child: SizedBox(height: MediaQuery.of(context).padding.bottom + 24),
        ),
      ];
    }
  }

  void _showRenameDialog(Project project) {
    showDialog<void>(
      context: context,
      builder: (context) {
        return RenameProjectDialog(project: project, ref: ref);
      },
    );
  }

  void _showDeleteConfirm(Project project) {
    showDialog<void>(
      context: context,
      builder: (context) {
        return DeleteConfirmDialog(
          project: project,
          onDelete: () {
            ref.read(dashboardProvider.notifier).deleteProject(project.projectId);
          },
        );
      },
    );
  }

  Widget _maybeAnimate(
    Widget child, {
    Duration? delay,
    Duration duration = const Duration(milliseconds: 300),
    double beginX = 0.0,
    double beginY = 0.0,
  }) {
    return child;
  }
}
