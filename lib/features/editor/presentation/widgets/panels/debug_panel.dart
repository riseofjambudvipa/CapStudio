import 'dart:async';
import 'dart:io';
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:path/path.dart' as p;
import '../../../../../app/theme.dart';
import '../../../../../app/theme_provider.dart';
import '../../../../../core/logger/logger_service.dart';
import '../../../../../core/settings/settings_service.dart';
import '../../../../../core/utils/share_service.dart';
import '../../../../../core/assets/asset_path_service.dart';
import '../../../../../l10n/app_localizations.dart';
import '../../controllers/editor_controller.dart';

class DebugPanel extends ConsumerStatefulWidget {
  final bool isFullscreen;
  const DebugPanel({super.key, this.isFullscreen = false});

  static void showFullscreen(BuildContext context) {
    showDebugConsoleStudio(context);
  }

  @override
  ConsumerState<DebugPanel> createState() => _DebugPanelState();
}

/// Opens the full-window Diagnostics & Telemetry Studio view covering the editor,
/// matching the exact flow and layout of Export Video Studio.
void showDebugConsoleStudio(BuildContext context) {
  Navigator.of(context).push(
    PageRouteBuilder<void>(
      opaque: true,
      transitionDuration: const Duration(milliseconds: 220),
      reverseTransitionDuration: const Duration(milliseconds: 180),
      pageBuilder: (context, animation, secondaryAnimation) {
        return const DebugConsoleStudioScreen();
      },
      transitionsBuilder: (context, animation, secondaryAnimation, child) {
        final curved = CurvedAnimation(
          parent: animation,
          curve: Curves.easeOutCubic,
        );
        return FadeTransition(
          opacity: curved,
          child: SlideTransition(
            position: Tween<Offset>(
              begin: const Offset(0.0, 0.03),
              end: Offset.zero,
            ).animate(curved),
            child: child,
          ),
        );
      },
    ),
  );
}

class DebugConsoleStudioScreen extends ConsumerStatefulWidget {
  const DebugConsoleStudioScreen({super.key});

  @override
  ConsumerState<DebugConsoleStudioScreen> createState() => _DebugConsoleStudioScreenState();
}

class _DebugConsoleStudioScreenState extends ConsumerState<DebugConsoleStudioScreen> {
  String _searchQuery = '';
  LogLevel? _selectedLevel;
  final _searchController = TextEditingController();
  final _scrollController = ScrollController();
  bool _autoScroll = true;
  Timer? _statsTimer;
  Map<String, dynamic> _logStats = {};

  @override
  void initState() {
    super.initState();
    _loadStats();
    _statsTimer = Timer.periodic(const Duration(milliseconds: 2500), (_) {
      if (mounted) _loadStats();
    });
  }

  @override
  void dispose() {
    _statsTimer?.cancel();
    _searchController.dispose();
    _scrollController.dispose();
    super.dispose();
  }

  Future<void> _loadStats() async {
    final stats = await LoggerService.instance.getLogStats();
    if (!mounted) return;
    setState(() => _logStats = stats);
  }

  Future<void> _exportLogs(BuildContext context) async {
    final rawEntries = LoggerService.instance.logsNotifier.value;
    var filtered = rawEntries;
    if (_selectedLevel != null) {
      filtered = filtered.where((e) {
        if (_selectedLevel == LogLevel.trace) {
          return e.level == LogLevel.trace || e.level == LogLevel.debug;
        }
        return e.level == _selectedLevel;
      }).toList();
    }
    if (_searchQuery.isNotEmpty) {
      filtered = filtered.where((e) =>
        e.source.toLowerCase().contains(_searchQuery.toLowerCase()) ||
        e.message.toLowerCase().contains(_searchQuery.toLowerCase())
      ).toList();
    }

    final buffer = StringBuffer();
    buffer.writeln('=== CapStudio Diagnostic Report ===');
    buffer.writeln('Generated: ${DateTime.now().toIso8601String()}');
    buffer.writeln('Entries: ${filtered.length}');
    buffer.writeln('');
    for (final e in filtered) {
      final timeStr = e.timestamp.toIso8601String().substring(11, 23);
      final lvlStr = e.level.name.toUpperCase().padRight(7);
      buffer.writeln('[$timeStr] [$lvlStr] [${e.source}] ${e.message}');
    }
    final logs = buffer.toString();
    if (logs.isEmpty) return;

    if (!kIsWeb && (Platform.isAndroid || Platform.isIOS)) {
      final tempDir = AssetPathService.instance.tempDir;
      final tempFile = File(p.join(tempDir, 'diagnostics_${DateTime.now().millisecondsSinceEpoch}.txt'));
      await tempFile.writeAsString(logs, flush: true);
      await ShareService.shareFile(tempFile.path, mimeType: 'text/plain');
    } else {
      await Clipboard.setData(ClipboardData(text: logs));
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(
          SnackBar(
            content: Text('Copied ${filtered.length} diagnostic logs to clipboard!'),
            backgroundColor: AppTheme.accentGreen,
            duration: const Duration(seconds: 2),
          ),
        );
      }
    }
  }

  Widget _buildStatPill(IconData icon, String value, String label, Color color) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 3),
      decoration: BoxDecoration(
        color: color.withValues(alpha: 0.08),
        borderRadius: BorderRadius.circular(6),
        border: Border.all(color: color.withValues(alpha: 0.2)),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(icon, size: 11, color: color),
          const SizedBox(width: 4),
          Text(value, style: TextStyle(fontSize: 10, fontFamily: 'monospace', fontWeight: FontWeight.bold, color: AppTheme.primaryText)),
          const SizedBox(width: 3),
          Text(label, style: TextStyle(fontSize: 8, color: AppTheme.mutedText)),
        ],
      ),
    );
  }

  Widget _buildFilterChip(String label, LogLevel? level, [Color? color]) {
    final isSelected = _selectedLevel == level;
    final chipColor = color ?? AppTheme.secondaryText;
    return Padding(
      padding: const EdgeInsets.only(right: 6),
      child: InkWell(
        onTap: () => setState(() => _selectedLevel = isSelected ? null : level),
        borderRadius: BorderRadius.circular(6),
        child: Container(
          padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
          decoration: BoxDecoration(
            color: isSelected ? chipColor.withValues(alpha: 0.18) : AppTheme.cardBgElevated,
            borderRadius: BorderRadius.circular(6),
            border: Border.all(
              color: isSelected ? chipColor : AppTheme.borderGlass,
              width: 1,
            ),
          ),
          child: Text(
            label,
            style: TextStyle(
              fontSize: 10,
              fontWeight: isSelected ? FontWeight.bold : FontWeight.w500,
              color: isSelected ? chipColor : AppTheme.secondaryText,
            ),
          ),
        ),
      ),
    );
  }

  Widget _buildStudioLogRow(LogEntry entry) {
    Color levelColor = AppTheme.secondaryText;
    switch (entry.level) {
      case LogLevel.error:
        levelColor = AppTheme.accentRed;
        break;
      case LogLevel.warning:
        levelColor = AppTheme.accentOrange;
        break;
      case LogLevel.action:
        levelColor = AppTheme.accentCyan;
        break;
      case LogLevel.info:
        levelColor = AppTheme.accentGreen;
        break;
      case LogLevel.debug:
      case LogLevel.trace:
        levelColor = AppTheme.accentPink;
        break;
    }

    final timeStr = entry.timestamp.toIso8601String().substring(11, 23);

    return Container(
      margin: const EdgeInsets.only(bottom: 2),
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
      decoration: BoxDecoration(
        color: AppTheme.cardBgElevated.withValues(alpha: 0.3),
        borderRadius: BorderRadius.circular(4),
        border: Border(
          left: BorderSide(color: levelColor, width: 3),
        ),
      ),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            timeStr,
            style: TextStyle(fontSize: 10.5, fontFamily: 'monospace', color: AppTheme.mutedText),
          ),
          const SizedBox(width: 8),
          Container(
            padding: const EdgeInsets.symmetric(horizontal: 5, vertical: 1),
            decoration: BoxDecoration(
              color: levelColor.withValues(alpha: 0.12),
              borderRadius: BorderRadius.circular(4),
            ),
            child: Text(
              entry.source.toUpperCase(),
              style: TextStyle(fontSize: 9.5, fontWeight: FontWeight.bold, color: levelColor),
            ),
          ),
          const SizedBox(width: 8),
          Expanded(
            child: SelectableText(
              entry.message,
              style: TextStyle(
                fontSize: 11,
                fontFamily: 'monospace',
                color: AppTheme.primaryText,
                height: 1.3,
              ),
            ),
          ),
          IconButton(
            icon: const Icon(Icons.copy_rounded, size: 12),
            padding: EdgeInsets.zero,
            constraints: const BoxConstraints(minWidth: 20, minHeight: 20),
            tooltip: 'Copy line',
            color: AppTheme.mutedText,
            onPressed: () async {
              await Clipboard.setData(ClipboardData(text: '[$timeStr] [${entry.level.name.toUpperCase()}] [${entry.source}] ${entry.message}'));
            },
          ),
        ],
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    ref.watch(themeProvider);
    final uptimeSeconds = (_logStats['uptimeSeconds'] as num?)?.toInt() ?? 0;
    final totalSizeKB = (_logStats['totalSizeKB'] as num?)?.toInt() ?? 0;
    final memoryLogCount = (_logStats['memoryLogCount'] as num?)?.toInt() ?? 0;
    final uptimeText = uptimeSeconds >= 60
        ? '${uptimeSeconds ~/ 60}m ${uptimeSeconds % 60}s'
        : '${uptimeSeconds}s';

    final screenWidth = MediaQuery.sizeOf(context).width;
    final isCompact = screenWidth < 700;

    return Scaffold(
      backgroundColor: AppTheme.background,
      body: SafeArea(
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            // UNIFIED TOP STUDIO BAR (Height 54)
            Container(
              height: 54,
              padding: EdgeInsets.symmetric(horizontal: isCompact ? 10 : 16),
              decoration: BoxDecoration(
                color: AppTheme.cardBg,
                border: Border(
                  bottom: BorderSide(color: AppTheme.borderGlass, width: 1),
                ),
              ),
              child: Row(
                children: [
                  // Back to Editor Button
                  Tooltip(
                    message: 'Back to Editor',
                    child: InkWell(
                      onTap: () => Navigator.of(context).pop(),
                      borderRadius: BorderRadius.circular(8),
                      child: Container(
                        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                        decoration: BoxDecoration(
                          color: AppTheme.cardBgElevated,
                          borderRadius: BorderRadius.circular(8),
                          border: Border.all(color: AppTheme.borderGlass),
                        ),
                        child: Row(
                          mainAxisSize: MainAxisSize.min,
                          children: [
                            Icon(Icons.arrow_back_rounded, size: 16, color: AppTheme.primaryText),
                            const SizedBox(width: 6),
                            Text(
                              'Back to Editor',
                              style: TextStyle(
                                fontSize: 12,
                                fontWeight: FontWeight.w600,
                                color: AppTheme.primaryText,
                              ),
                            ),
                          ],
                        ),
                      ),
                    ),
                  ),
                  const SizedBox(width: 12),
                  Icon(Icons.terminal_rounded, size: 18, color: AppTheme.accentOrange),
                  const SizedBox(width: 6),
                  Text(
                    'Diagnostics Studio',
                    style: TextStyle(
                      fontSize: 14,
                      fontWeight: FontWeight.bold,
                      color: AppTheme.primaryText,
                    ),
                  ),
                  const SizedBox(width: 8),
                  Container(
                    padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                    decoration: BoxDecoration(
                      color: AppTheme.accentGreen.withValues(alpha: 0.15),
                      borderRadius: BorderRadius.circular(4),
                    ),
                    child: Row(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        Container(width: 5, height: 5, decoration: BoxDecoration(color: AppTheme.accentGreen, shape: BoxShape.circle)),
                        const SizedBox(width: 4),
                        Text('LIVE', style: TextStyle(fontSize: 9, fontWeight: FontWeight.bold, color: AppTheme.accentGreen)),
                      ],
                    ),
                  ),
                  if (!isCompact) ...[
                    const SizedBox(width: 14),
                    _buildStatPill(Icons.timer_outlined, uptimeText, 'uptime', AppTheme.accentCyan),
                    const SizedBox(width: 6),
                    _buildStatPill(Icons.storage_outlined, '${totalSizeKB}KB', 'disk', AppTheme.accentPink),
                    const SizedBox(width: 6),
                    _buildStatPill(Icons.memory_rounded, '$memoryLogCount', 'buffer', AppTheme.accentGreen),
                  ],
                  const Spacer(),
                  TextButton.icon(
                    icon: Icon(Icons.download_rounded, size: 14, color: AppTheme.accentCyan),
                    label: const Text('Export Logs', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold)),
                    style: TextButton.styleFrom(
                      foregroundColor: AppTheme.accentCyan,
                      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                    ),
                    onPressed: () => _exportLogs(context),
                  ),
                  const SizedBox(width: 6),
                  TextButton.icon(
                    icon: Icon(Icons.delete_outline, size: 14, color: AppTheme.accentRed),
                    label: const Text('Clear', style: TextStyle(fontSize: 11, fontWeight: FontWeight.bold)),
                    style: TextButton.styleFrom(
                      foregroundColor: AppTheme.accentRed,
                      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                    ),
                    onPressed: () async {
                      await LoggerService.instance.clear();
                    },
                  ),
                ],
              ),
            ),

            // SINGLE COMPACT TOOLBAR (Height 42)
            Container(
              height: 42,
              padding: const EdgeInsets.symmetric(horizontal: 16),
              decoration: BoxDecoration(
                color: AppTheme.cardBgElevated.withValues(alpha: 0.4),
                border: Border(
                  bottom: BorderSide(color: AppTheme.borderGlass, width: 1),
                ),
              ),
              child: Row(
                children: [
                  // Compact search input
                  SizedBox(
                    width: isCompact ? 160 : 260,
                    height: 28,
                    child: TextField(
                      controller: _searchController,
                      style: TextStyle(fontSize: 11, color: AppTheme.primaryText),
                      decoration: InputDecoration(
                        hintText: 'Filter logs (source, message)...',
                        hintStyle: TextStyle(fontSize: 11, color: AppTheme.mutedText),
                        prefixIcon: Icon(Icons.search, size: 14, color: AppTheme.secondaryText),
                        prefixIconConstraints: const BoxConstraints(minWidth: 26, minHeight: 26),
                        suffixIcon: _searchQuery.isNotEmpty
                            ? IconButton(
                                icon: const Icon(Icons.clear, size: 12),
                                padding: EdgeInsets.zero,
                                constraints: const BoxConstraints(minWidth: 24, minHeight: 24),
                                onPressed: () {
                                  _searchController.clear();
                                  setState(() => _searchQuery = '');
                                },
                              )
                            : null,
                        contentPadding: const EdgeInsets.symmetric(vertical: 4, horizontal: 8),
                        filled: true,
                        fillColor: AppTheme.cardBgElevated,
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(6), borderSide: BorderSide(color: AppTheme.borderGlass)),
                        enabledBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(6), borderSide: BorderSide(color: AppTheme.borderGlass)),
                        focusedBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(6), borderSide: BorderSide(color: AppTheme.accentOrange, width: 1)),
                      ),
                      onChanged: (val) => setState(() => _searchQuery = val.trim().toLowerCase()),
                    ),
                  ),
                  const SizedBox(width: 12),
                  // Filter Chips
                  Expanded(
                    child: SingleChildScrollView(
                      scrollDirection: Axis.horizontal,
                      child: Row(
                        children: [
                          _buildFilterChip('All', null),
                          _buildFilterChip('Errors', LogLevel.error, AppTheme.accentRed),
                          _buildFilterChip('Warnings', LogLevel.warning, AppTheme.accentOrange),
                          _buildFilterChip('Actions', LogLevel.action, AppTheme.accentCyan),
                          _buildFilterChip('Info', LogLevel.info, AppTheme.accentGreen),
                          _buildFilterChip('Debug', LogLevel.trace, AppTheme.accentPink),
                        ],
                      ),
                    ),
                  ),
                  const SizedBox(width: 8),
                  // Auto-scroll toggle button
                  InkWell(
                    onTap: () => setState(() => _autoScroll = !_autoScroll),
                    borderRadius: BorderRadius.circular(4),
                    child: Padding(
                      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 3),
                      child: Row(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          Icon(
                            _autoScroll ? Icons.arrow_downward_rounded : Icons.pause_circle_outline,
                            size: 13,
                            color: _autoScroll ? AppTheme.accentGreen : AppTheme.mutedText,
                          ),
                          const SizedBox(width: 4),
                          Text(
                            _autoScroll ? 'Auto-scroll' : 'Paused',
                            style: TextStyle(
                              fontSize: 10,
                              fontWeight: FontWeight.w600,
                              color: _autoScroll ? AppTheme.accentGreen : AppTheme.mutedText,
                            ),
                          ),
                        ],
                      ),
                    ),
                  ),
                ],
              ),
            ),

            // PURE LOG STREAM WORKSPACE (Takes 100% of remaining screen height!)
            Expanded(
              child: ValueListenableBuilder<List<LogEntry>>(
                valueListenable: LoggerService.instance.logsNotifier,
                builder: (context, entries, _) {
                  var filtered = entries;
                  if (_selectedLevel != null) {
                    filtered = filtered.where((e) {
                      if (_selectedLevel == LogLevel.trace) {
                        return e.level == LogLevel.trace || e.level == LogLevel.debug;
                      }
                      return e.level == _selectedLevel;
                    }).toList();
                  }
                  if (_searchQuery.isNotEmpty) {
                    filtered = filtered.where((e) =>
                      e.source.toLowerCase().contains(_searchQuery) ||
                      e.message.toLowerCase().contains(_searchQuery)
                    ).toList();
                  }

                  if (filtered.isEmpty) {
                    return Center(
                      child: Column(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          Icon(Icons.check_circle_outline, size: 36, color: AppTheme.accentGreen.withValues(alpha: 0.5)),
                          const SizedBox(height: 8),
                          Text(
                            _searchQuery.isNotEmpty || _selectedLevel != null
                                ? 'No logs match the current filter.'
                                : 'No diagnostic logs recorded yet.',
                            style: TextStyle(fontSize: 12, color: AppTheme.secondaryText),
                          ),
                        ],
                      ),
                    );
                  }

                  if (_autoScroll && _scrollController.hasClients) {
                    WidgetsBinding.instance.addPostFrameCallback((_) {
                      if (_scrollController.hasClients) {
                        _scrollController.jumpTo(_scrollController.position.maxScrollExtent);
                      }
                    });
                  }

                  return ListView.builder(
                    controller: _scrollController,
                    padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 8),
                    itemCount: filtered.length,
                    itemBuilder: (context, index) {
                      final entry = filtered[index];
                      return _buildStudioLogRow(entry);
                    },
                  );
                },
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class _DebugPanelState extends ConsumerState<DebugPanel> {
  String _logSearchQuery = '';
  LogLevel? _selectedLogLevelFilter;
  final _logSearchController = TextEditingController();
  
  // Storage stats & periodic refresh state
  Timer? _statsTimer;
  Map<String, dynamic> _logStats = {};
  String _lastStatsSignature = '';
  bool _verboseMode = false;
  bool _showMetrics = true;
  bool _initializedMetricsCollapse = false;

  @override
  void initState() {
    super.initState();
    _loadStats();
    // Periodically refresh stats (every 2.5 seconds) to track real-time memory & storage growth
    _statsTimer = Timer.periodic(const Duration(milliseconds: 2500), (_) {
      if (mounted) _loadStats();
    });
  }

  @override
  void dispose() {
    _statsTimer?.cancel();
    _logSearchController.dispose();
    super.dispose();
  }

  Future<void> _loadStats() async {
    final stats = await LoggerService.instance.getLogStats();
    if (!mounted) return;
    // Suppress unnecessary widget rebuilds when log statistics remain unchanged.
    final buffer = StringBuffer();
    stats.forEach((k, v) => buffer.write('$k=$v;'));
    final signature = buffer.toString();
    if (signature == _lastStatsSignature) return;
    _lastStatsSignature = signature;
    setState(() {
      _logStats = stats;
      final minLevelName = stats['minimumLevel'] as String?;
      if (minLevelName != null) {
        _verboseMode = minLevelName == 'trace';
      }
    });
  }

  void _toggleVerboseMode(bool enabled) {
    setState(() {
      _verboseMode = enabled;
    });
    final level = enabled ? LogLevel.trace : LogLevel.info;
    LoggerService.instance.setMinimumLevel(level);
    SettingsService.instance.setLogMinimumLevel(level.name);
    _loadStats();
  }

  Widget _buildMetricCard({
    required IconData icon,
    required String title,
    required String value,
    required String subtitle,
    required Color color,
  }) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
      decoration: AppTheme.glassDecoration(
        color: AppTheme.cardBgElevated,
        borderRadius: 10,
        borderOpacity: 0.06,
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Icon(icon, size: 14, color: color),
              const SizedBox(width: 6),
              Expanded(
                child: Text(
                  title,
                  style: TextStyle(
                    fontSize: 8,
                    fontWeight: FontWeight.bold,
                    color: AppTheme.secondaryText,
                    letterSpacing: 0.8,
                  ),
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                ),
              ),
            ],
          ),
          const SizedBox(height: 6),
          Text(
            value,
            style: TextStyle(
              fontSize: 12,
              fontFamily: 'monospace',
              fontWeight: FontWeight.w900,
              color: AppTheme.primaryText,
            ),
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
          ),
          const SizedBox(height: 2),
          Text(
            subtitle,
            style: TextStyle(
              fontSize: 8,
              color: AppTheme.mutedText,
            ),
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
          ),
        ],
      ),
    );
  }

  Widget _buildDialogLogFilterChip(String label, LogLevel? level) {
    final isSelected = _selectedLogLevelFilter == level;
    Color chipColor = AppTheme.secondaryText;
    if (level == LogLevel.trace || level == LogLevel.debug) chipColor = AppTheme.accentPink;
    if (level == LogLevel.error) chipColor = AppTheme.accentRed;
    if (level == LogLevel.warning) chipColor = AppTheme.accentOrange;
    if (level == LogLevel.action) chipColor = AppTheme.accentCyan;
    if (level == LogLevel.info) chipColor = AppTheme.accentGreen;

    return Padding(
      padding: const EdgeInsets.only(right: 6.0),
      child: ChoiceChip(
        label: Text(label, style: const TextStyle(fontSize: 9, fontWeight: FontWeight.bold)),
        selected: isSelected,
        selectedColor: chipColor.withValues(alpha: 0.15),
        checkmarkColor: chipColor,
        backgroundColor: AppTheme.cardBgElevated,
        labelStyle: TextStyle(
          color: isSelected ? chipColor : AppTheme.secondaryText,
        ),
        onSelected: (selected) {
          if (selected) {
            setState(() {
              _selectedLogLevelFilter = level;
            });
          }
        },
      ),
    );
  }

  Widget _buildLogItemRow(LogEntry entry) {
    Color indicatorColor = AppTheme.secondaryText;
    IconData levelIcon = Icons.notes_rounded;
    
    switch (entry.level) {
      case LogLevel.trace:
      case LogLevel.debug:
        indicatorColor = AppTheme.accentPink;
        levelIcon = Icons.bug_report_outlined;
        break;
      case LogLevel.info:
        indicatorColor = AppTheme.accentGreen;
        levelIcon = Icons.info_outline_rounded;
        break;
      case LogLevel.action:
        indicatorColor = AppTheme.accentCyan;
        levelIcon = Icons.touch_app_outlined;
        break;
      case LogLevel.warning:
        indicatorColor = AppTheme.accentOrange;
        levelIcon = Icons.warning_amber_rounded;
        break;
      case LogLevel.error:
        indicatorColor = AppTheme.accentRed;
        levelIcon = Icons.error_outline_rounded;
        break;
    }

    return Container(
      margin: const EdgeInsets.only(bottom: 6.0),
      decoration: AppTheme.glassDecoration(
        color: AppTheme.cardBg.withValues(alpha: 0.1),
        borderRadius: 6,
        borderOpacity: 0.05,
      ).copyWith(
        border: Border(
          left: BorderSide(color: indicatorColor, width: 3.5),
        ),
      ),
      child: Material(
        color: AppTheme.transparent,
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            // Level Icon & Timestamp
            Padding(
              padding: const EdgeInsets.only(left: 8.0, top: 8.0, bottom: 8.0),
              child: Icon(levelIcon, size: 12, color: indicatorColor.withValues(alpha: 0.7)),
            ),
            const SizedBox(width: 8),
            // Log Details
            Expanded(
              child: Padding(
                padding: const EdgeInsets.symmetric(vertical: 8.0),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      children: [
                        Text(
                          '[${entry.formattedTime}]',
                          style: TextStyle(
                            fontFamily: 'monospace',
                            fontSize: 9,
                            color: AppTheme.mutedText,
                          ),
                        ),
                        const SizedBox(width: 6),
                        Flexible(
                          child: Container(
                            padding: const EdgeInsets.symmetric(horizontal: 4, vertical: 1),
                            decoration: AppTheme.glassDecoration(
                              color: indicatorColor.withValues(alpha: 0.08),
                              borderRadius: 4,
                              borderOpacity: 0.1,
                            ),
                            child: Text(
                              entry.source.toUpperCase(),
                              overflow: TextOverflow.ellipsis,
                              maxLines: 1,
                              style: TextStyle(
                                fontFamily: 'monospace',
                                fontSize: 8,
                                fontWeight: FontWeight.bold,
                                color: indicatorColor,
                                letterSpacing: 0.5,
                              ),
                            ),
                          ),
                        ),
                      ],
                    ),
                    const SizedBox(height: 4),
                    SelectableText(
                      entry.message,
                      style: TextStyle(
                        fontFamily: 'monospace',
                        fontSize: 10,
                        height: 1.35,
                        color: AppTheme.primaryText,
                      ),
                    ),
                    if (entry.stackTrace != null) ...[
                      const SizedBox(height: 4),
                      Container(
                        width: double.infinity,
                        padding: const EdgeInsets.all(6),
                        decoration: AppTheme.glassDecoration(
                          color: AppTheme.cardBgElevated,
                          borderRadius: 4,
                          borderOpacity: 0.05,
                        ),
                        child: SelectableText(
                          entry.stackTrace!,
                          style: TextStyle(
                            fontFamily: 'monospace',
                            fontSize: 8.5,
                            color: AppTheme.mutedText,
                          ),
                        ),
                      ),
                    ],
                  ],
                ),
              ),
            ),
            // Copy Log Line Action Button
            IconButton(
              icon: Icon(Icons.copy_rounded, size: 12, color: AppTheme.mutedText),
              tooltip: 'Copy entry line',
              splashRadius: 16,
              onPressed: () async {
                final l10n = AppLocalizations.of(context);
                await Clipboard.setData(ClipboardData(text: entry.toString()));
                if (mounted) {
                  ScaffoldMessenger.of(context).showSnackBar(
                    SnackBar(
                      content: Text(
                        l10n?.logLineCopied(entry.message) ??
                            'Copied log line to clipboard: "${entry.message}"',
                      ),
                      duration: const Duration(seconds: 1),
                      backgroundColor: AppTheme.accentGreen,
                    ),
                  );
                }
              },
            ),
          ],
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    ref.watch(themeProvider);
    final hasProject = ref.watch(editorProvider.select((s) => s.project != null));
    if (!hasProject) return const SizedBox.shrink();

    if (!_initializedMetricsCollapse) {
      final isLandscape = MediaQuery.of(context).orientation == Orientation.landscape;
      final isCompactWidth = MediaQuery.of(context).size.width < 600;
      if (isLandscape && isCompactWidth) {
        _showMetrics = false;
      }
      _initializedMetricsCollapse = true;
    }

    final uptimeSeconds = (_logStats['uptimeSeconds'] as num?)?.toInt() ?? 0;
    final totalSizeKB = (_logStats['totalSizeKB'] as num?)?.toInt() ?? 0;
    final totalFiles = (_logStats['totalFiles'] as num?)?.toInt() ?? 0;
    final memoryLogCount = (_logStats['memoryLogCount'] as num?)?.toInt() ?? 0;

    final uptimeText = uptimeSeconds >= 60
        ? '${uptimeSeconds ~/ 60}m ${uptimeSeconds % 60}s'
        : '${uptimeSeconds}s';

    return Padding(
      padding: const EdgeInsets.all(16.0),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Flexible(
                  child: SingleChildScrollView(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        // Telemetry and Metrics Section Header
                        LayoutBuilder(
                          builder: (context, constraints) {
                            final useVerticalLayout = constraints.maxWidth < 500;

                            final titleRow = Row(
                              mainAxisSize: MainAxisSize.min,
                              children: [
                                Flexible(
                                  child: Text(
                                    'DIAGNOSTICS & TELEMETRY',
                                    style: TextStyle(
                                      fontSize: 9,
                                      fontWeight: FontWeight.bold,
                                      color: AppTheme.secondaryText,
                                      letterSpacing: 1.2,
                                    ),
                                  ),
                                ),
                                const SizedBox(width: 4),
                                IconButton(
                                  icon: Icon(
                                    _showMetrics ? Icons.keyboard_arrow_up : Icons.keyboard_arrow_down,
                                    size: 16,
                                    color: AppTheme.secondaryText,
                                  ),
                                  onPressed: () {
                                    setState(() {
                                      _showMetrics = !_showMetrics;
                                    });
                                  },
                                  padding: const EdgeInsets.all(8),
                                  constraints: const BoxConstraints(minWidth: 36, minHeight: 36),
                                  splashRadius: 18,
                                ),
                              ],
                            );

                            final actionButtons = Row(
                              mainAxisSize: MainAxisSize.min,
                              children: [
                                 TextButton.icon(
                                   icon: Icon(Icons.download_rounded, size: 12, color: AppTheme.accentCyan),
                                   label: Text('EXPORT', style: TextStyle(fontSize: 10, color: AppTheme.accentCyan, fontWeight: FontWeight.bold)),
                                   onPressed: () async {
                                     try {
                                       final l10n = AppLocalizations.of(context);
                                       final rawEntries = LoggerService.instance.logsNotifier.value;
                                       var filteredEntries = rawEntries;
                                       
                                       if (_selectedLogLevelFilter != null) {
                                         filteredEntries = filteredEntries.where((e) {
                                           if (_selectedLogLevelFilter == LogLevel.trace) {
                                             return e.level == LogLevel.trace || e.level == LogLevel.debug;
                                           }
                                           return e.level == _selectedLogLevelFilter;
                                         }).toList();
                                       }
                                       
                                       if (_logSearchQuery.isNotEmpty) {
                                         filteredEntries = filteredEntries.where((e) => 
                                           e.source.toLowerCase().contains(_logSearchQuery) ||
                                           e.message.toLowerCase().contains(_logSearchQuery)
                                         ).toList();
                                       }

                                       final buffer = StringBuffer();
                                       buffer.writeln('=== CapStudio Diagnostic Report (Filtered) ===');
                                       buffer.writeln('Generated: ${DateTime.now().toIso8601String()}');
                                       final activeFilterName = _selectedLogLevelFilter?.name.toUpperCase() ?? 'ALL';
                                       buffer.writeln('Active Filter: $activeFilterName');
                                       if (_logSearchQuery.isNotEmpty) {
                                         buffer.writeln('Search Query: "$_logSearchQuery"');
                                       }
                                       buffer.writeln('Entries: ${filteredEntries.length}');
                                       buffer.writeln('');
                                       
                                       for (final entry in filteredEntries) {
                                         final timeStr = entry.timestamp.toIso8601String().substring(11, 23);
                                         final lvlStr = entry.level.name.toUpperCase().padRight(7);
                                         buffer.writeln('[$timeStr] [$lvlStr] [${entry.source}] ${entry.message}');
                                       }
                                       
                                       final logs = buffer.toString();

                                       if (logs.isNotEmpty) {
                                         if (!kIsWeb && (Platform.isAndroid || Platform.isIOS)) {
                                           // Write to a temporary file and share via system share sheet
                                           final tempDir = AssetPathService.instance.tempDir;
                                           final tempFile = File(p.join(tempDir, 'diagnostics_report_${DateTime.now().millisecondsSinceEpoch}.txt'));
                                           await tempFile.writeAsString(logs, flush: true);
 
                                           final shared = await ShareService.shareFile(tempFile.path, mimeType: 'text/plain');
                                           if (shared && context.mounted) {
                                             ScaffoldMessenger.of(context).showSnackBar(
                                               SnackBar(
                                                 content: Text(
                                                   l10n?.diagnosticsExported ??
                                                       'Filtered diagnostic report opened in share sheet.',
                                                 ),
                                                 backgroundColor: AppTheme.accentGreen,
                                               ),
                                             );
                                           }
                                         } else {
                                           // On desktop/web, copy to clipboard safely with a truncation safeguard
                                           String safeLogs = logs;
                                           bool wasTruncated = false;
                                           const maxBytes = 150 * 1024; // 150 KB safety limit
                                           if (logs.length > maxBytes) {
                                             safeLogs = '... [TRUNCATED FOR CLIPBOARD SAFETY] ...\n${logs.substring(logs.length - maxBytes)}';
                                             wasTruncated = true;
                                           }
 
                                           await Clipboard.setData(ClipboardData(text: safeLogs));
                                           if (context.mounted) {
                                             ScaffoldMessenger.of(context).showSnackBar(
                                               SnackBar(
                                                 content: Text(wasTruncated
                                                     ? 'Filtered diagnostics report (recent logs) copied to clipboard.'
                                                     : 'Filtered diagnostics report copied to clipboard.'),
                                                 backgroundColor: AppTheme.accentGreen,
                                               ),
                                             );
                                           }
                                         }
                                       }
                                     } catch (e) {
                                        if (context.mounted) {
                                          final l10n = AppLocalizations.of(context);
                                          ScaffoldMessenger.of(context).showSnackBar(
                                            SnackBar(
                                              content: Text(
                                                l10n?.errorDiagnosticsFailed(e.toString()) ??
                                                    'Failed to export diagnostics report: $e',
                                              ),
                                              backgroundColor: AppTheme.accentRed,
                                            ),
                                          );
                                        }
                                     }
                                   },
                                 ),
                                const SizedBox(width: 4),
                                TextButton.icon(
                                  icon: Icon(Icons.delete_outline, size: 12, color: AppTheme.accentRed),
                                  label: Text(AppLocalizations.of(context)?.btnReset ?? 'CLEAR', style: TextStyle(fontSize: 10, color: AppTheme.accentRed, fontWeight: FontWeight.bold)),
                                  onPressed: () async {
                                    // The list updates reactively via logsNotifier stream.
                                    await LoggerService.instance.clear();
                                  },
                                ),
                                if (!widget.isFullscreen) ...[
                                  const SizedBox(width: 4),
                                  Tooltip(
                                    message: 'Open Fullscreen Diagnostics Studio',
                                    child: TextButton.icon(
                                      icon: const Icon(Icons.open_in_new_rounded, size: 13, color: Color(0xFFFF5C00)),
                                      label: const Text('FULLSCREEN STUDIO', style: TextStyle(fontSize: 10, color: Color(0xFFFF5C00), fontWeight: FontWeight.bold)),
                                      onPressed: () => showDebugConsoleStudio(context),
                                    ),
                                  ),
                                ],
                              ],
                            );

                            if (useVerticalLayout) {
                              return Column(
                                crossAxisAlignment: CrossAxisAlignment.stretch,
                                children: [
                                  Row(
                                    mainAxisAlignment: MainAxisAlignment.spaceBetween,
                                    children: [
                                      titleRow,
                                    ],
                                  ),
                                  Align(
                                    alignment: Alignment.centerLeft,
                                    child: actionButtons,
                                  ),
                                ],
                              );
                            }

                            return Row(
                              mainAxisAlignment: MainAxisAlignment.spaceBetween,
                              children: [
                                titleRow,
                                actionButtons,
                              ],
                            );
                          },
                        ),

                        if (_showMetrics) ...[
                          const SizedBox(height: 8),
                          // Diagnostic cards wrap
                          LayoutBuilder(
                            builder: (context, constraints) {
                              final cardWidth = constraints.maxWidth < 320
                                  ? (constraints.maxWidth - 10) / 2
                                  : (constraints.maxWidth - 20) / 3;
                              return Wrap(
                                spacing: 10,
                                runSpacing: 10,
                                children: [
                                  SizedBox(
                                    width: cardWidth,
                                    child: _buildMetricCard(
                                      icon: Icons.timer_outlined,
                                      title: 'SESSION UPTIME',
                                      value: uptimeText,
                                      subtitle: 'Active session',
                                      color: AppTheme.accentCyan,
                                    ),
                                  ),
                                  SizedBox(
                                    width: cardWidth,
                                    child: _buildMetricCard(
                                      icon: Icons.storage_rounded,
                                      title: 'PERSISTENT LOGS',
                                      value: '$totalSizeKB KB',
                                      subtitle: '$totalFiles file(s)',
                                      color: AppTheme.accentOrange,
                                    ),
                                  ),
                                  SizedBox(
                                    width: cardWidth,
                                    child: _buildMetricCard(
                                      icon: Icons.memory_rounded,
                                      title: 'BUFFER COUNTER',
                                      value: '$memoryLogCount/500',
                                      subtitle: 'Ring capacity',
                                      color: AppTheme.accentGreen,
                                    ),
                                  ),
                                ],
                              );
                            },
                          ),
                          Container(
                            padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
                            decoration: AppTheme.glassDecoration(
                              color: AppTheme.accentOrange.withValues(alpha: 0.02),
                              borderRadius: 12,
                              borderOpacity: 0.08,
                            ),
                            child: Row(
                              children: [
                                Expanded(
                                  child: Column(
                                    crossAxisAlignment: CrossAxisAlignment.start,
                                    children: [
                                      Row(
                                        children: [
                                          Icon(Icons.developer_mode_rounded, size: 14, color: AppTheme.accentOrange),
                                          const SizedBox(width: 8),
                                          Expanded(
                                            child: Text(
                                              'VERBOSE DIAGNOSTIC MODE',
                                              style: TextStyle(
                                                fontSize: 10,
                                                fontWeight: FontWeight.bold,
                                                color: AppTheme.primaryText,
                                                letterSpacing: 0.5,
                                              ),
                                              maxLines: 1,
                                              overflow: TextOverflow.ellipsis,
                                            ),
                                          ),
                                        ],
                                      ),
                                      const SizedBox(height: 4),
                                      Text(
                                        'Track deep micro-interactions, state updates, coordinates, and engine timings. Intended for technical diagnostics.',
                                        style: TextStyle(
                                          fontSize: 8.5,
                                          color: AppTheme.secondaryText,
                                          height: 1.25,
                                        ),
                                      ),
                                    ],
                                  ),
                                ),
                                const SizedBox(width: 16),
                                Switch(
                                  value: _verboseMode,
                                  activeThumbColor: AppTheme.accentOrange,
                                  activeTrackColor: AppTheme.accentOrange.withValues(alpha: 0.3),
                                  inactiveThumbColor: AppTheme.mutedText,
                                  inactiveTrackColor: AppTheme.dividerColor,
                                  onChanged: _toggleVerboseMode,
                                ),
                              ],
                            ),
                          ),
                        ],
                        const SizedBox(height: 16),

                        // Console Filters Header
                        Text(
                          'CONSOLE FILTERS',
                          style: TextStyle(
                            fontSize: 9,
                            fontWeight: FontWeight.bold,
                            color: AppTheme.secondaryText,
                            letterSpacing: 1.5,
                          ),
                        ),
                        const SizedBox(height: 8),

                        TextField(
                          controller: _logSearchController,
                          decoration: InputDecoration(
                            hintText: 'Search console logs by source, keyword, or message...',
                            hintStyle: TextStyle(fontSize: 11, color: AppTheme.mutedText),
                            prefixIcon: Icon(Icons.search, size: 14, color: AppTheme.mutedText),
                            isDense: true,
                            contentPadding: const EdgeInsets.symmetric(horizontal: 8, vertical: 8),
                            border: OutlineInputBorder(
                              borderRadius: BorderRadius.circular(8),
                              borderSide: BorderSide(color: AppTheme.borderGlass),
                            ),
                            focusedBorder: OutlineInputBorder(
                              borderRadius: BorderRadius.circular(8),
                              borderSide: BorderSide(color: AppTheme.accentCyan.withValues(alpha: 0.5)),
                            ),
                            suffixIcon: _logSearchQuery.isNotEmpty
                                ? IconButton(
                                    icon: Icon(Icons.clear, size: 14, color: AppTheme.mutedText),
                                    onPressed: () {
                                      setState(() {
                                        _logSearchQuery = '';
                                        _logSearchController.clear();
                                      });
                                    },
                                  )
                                : null,
                          ),
                          style: TextStyle(fontSize: 12, color: AppTheme.primaryText),
                          onChanged: (val) {
                            setState(() {
                              _logSearchQuery = val.trim().toLowerCase();
                            });
                          },
                        ),
                        const SizedBox(height: 8),

                        SizedBox(
                          height: 28,
                          child: ListView(
                            scrollDirection: Axis.horizontal,
                            children: [
                              _buildDialogLogFilterChip('ALL', null),
                              if (_verboseMode) _buildDialogLogFilterChip('DEBUG/TRACE', LogLevel.trace),
                              _buildDialogLogFilterChip('ACTIONS', LogLevel.action),
                              _buildDialogLogFilterChip('INFO', LogLevel.info),
                              _buildDialogLogFilterChip('WARNINGS', LogLevel.warning),
                              _buildDialogLogFilterChip('ERRORS', LogLevel.error),
                            ],
                          ),
                        ),
                      ],
                    ),
                  ),
                ),
                const SizedBox(height: 12),
                Text(
                  'LIVE SYSTEM DIAGNOSTIC CONSOLE',
                  style: TextStyle(
                    fontSize: 9,
                    fontWeight: FontWeight.bold,
                    color: AppTheme.secondaryText,
                    letterSpacing: 1.5,
                  ),
                ),
                const SizedBox(height: 8),

                Expanded(
                  child: ValueListenableBuilder<List<LogEntry>>(
                    valueListenable: LoggerService.instance.logsNotifier,
                    builder: (context, logEntries, child) {
                      var filteredLogs = logEntries;
                      if (_selectedLogLevelFilter != null) {
                        filteredLogs = filteredLogs.where((e) {
                          if (_selectedLogLevelFilter == LogLevel.trace) {
                            return e.level == LogLevel.trace || e.level == LogLevel.debug;
                          }
                          return e.level == _selectedLogLevelFilter;
                        }).toList();
                      }
                      if (_logSearchQuery.isNotEmpty) {
                        filteredLogs = filteredLogs.where((e) => 
                          e.source.toLowerCase().contains(_logSearchQuery) ||
                          e.message.toLowerCase().contains(_logSearchQuery)
                        ).toList();
                      }

                      if (filteredLogs.isEmpty) {
                        return Center(
                          child: Text(
                            'No matching console entries recorded.',
                            style: TextStyle(color: AppTheme.mutedText, fontSize: 11, fontStyle: FontStyle.italic),
                          ),
                        );
                      }

                      return Container(
                        decoration: AppTheme.glassDecoration(
                          color: AppTheme.cardBg.withValues(alpha: 0.1),
                          borderRadius: 10,
                          borderOpacity: 0.05,
                        ),
                        child: ListView.builder(
                          padding: const EdgeInsets.all(10),
                          itemCount: filteredLogs.length,
                          itemBuilder: (context, index) {
                            return _buildLogItemRow(filteredLogs[index]);
                          },
                        ),
                      );
                    },
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}
