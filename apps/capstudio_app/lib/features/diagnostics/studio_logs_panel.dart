// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

// =============================================================================
// CapStudio — Live Diagnostics & Debug Logs Studio Panel (v1.0 Parity)
// Module:      apps/capstudio_app/lib/features/diagnostics/studio_logs_panel.dart
// Purpose:     Dedicated live Logs & Telemetry console separate from Video
//              Export, with level filtering, search, clipboard log export,
//              clear action, and full-window console modal.
// Platforms:   Windows, macOS, Linux, Android, iOS, Web
// Invariants:  package:material_ui/material_ui.dart only; strictly < 300 LOC.
// License:     SPDX-License-Identifier: Apache-2.0
// =============================================================================

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/theme/studio_glass.dart';
import 'diagnostics_controller.dart';

/// Severity level for CapStudio diagnostic log entries.
enum StudioLogLevel { error, warning, action, info, debug }

/// Immutable timestamped log record displayed in [StudioLogsPanel].
class StudioLogEntry {
  const StudioLogEntry({
    required this.timestamp,
    required this.level,
    required this.source,
    required this.message,
  });

  final DateTime timestamp;
  final StudioLogLevel level;
  final String source;
  final String message;

  String formatLine() {
    final String hh = timestamp.hour.toString().padLeft(2, '0');
    final String mm = timestamp.minute.toString().padLeft(2, '0');
    final String ss = timestamp.second.toString().padLeft(2, '0');
    final String ms = timestamp.millisecond.toString().padLeft(3, '0');
    final String lvl = level.name.toUpperCase().padRight(7);
    return '[$hh:$mm:$ss.$ms] [$lvl] [$source] $message';
  }
}

/// Cross-platform in-memory ring-buffer logger powering the Debug Logs tab.
class StudioLogService extends ChangeNotifier {
  StudioLogService._() {
    log(StudioLogLevel.info, 'Studio', 'CapStudio 0.1.0 initialized (Local Offline Engine)');
    log(StudioLogLevel.action, 'Theme', 'Obsidian Amber studio palette active');
    log(StudioLogLevel.debug, 'Renderer', '141 kinetic caption presets loaded');
  }

  static final StudioLogService instance = StudioLogService._();
  static const int _maxEntries = 400;
  final List<StudioLogEntry> _entries = <StudioLogEntry>[];

  List<StudioLogEntry> get entries => List<StudioLogEntry>.unmodifiable(_entries);

  void log(StudioLogLevel level, String source, String message) {
    _entries.add(StudioLogEntry(timestamp: DateTime.now(), level: level, source: source, message: message));
    if (_entries.length > _maxEntries) {
      _entries.removeRange(0, _entries.length - _maxEntries);
    }
    notifyListeners();
  }

  void clear() {
    _entries.clear();
    notifyListeners();
  }
}

/// Live Diagnostics & Debug Logs panel matching v1.0's dedicated Logs tab.
class StudioLogsPanel extends StatefulWidget {
  const StudioLogsPanel({super.key, this.isFullscreen = false});

  final bool isFullscreen;

  static void showFullscreen(BuildContext context) {
    showDialog<void>(
      context: context,
      builder: (BuildContext ctx) => Dialog(
        backgroundColor: StudioTokens.bgCanvas,
        insetPadding: const EdgeInsets.all(20),
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(16),
          side: const BorderSide(color: StudioTokens.borderAccent),
        ),
        child: const Padding(
          padding: EdgeInsets.all(14),
          child: StudioLogsPanel(isFullscreen: true),
        ),
      ),
    );
  }

  @override
  State<StudioLogsPanel> createState() => _StudioLogsPanelState();
}

class _StudioLogsPanelState extends State<StudioLogsPanel> {
  StudioLogLevel? _selectedLevel;
  String _query = '';
  final TextEditingController _searchCtrl = TextEditingController();

  @override
  void dispose() {
    _searchCtrl.dispose();
    super.dispose();
  }

  List<StudioLogEntry> _filtered(List<StudioLogEntry> all) {
    final String q = _query.trim().toLowerCase();
    return all.where((StudioLogEntry e) {
      if (_selectedLevel != null && e.level != _selectedLevel) return false;
      if (q.isEmpty) return true;
      return e.source.toLowerCase().contains(q) || e.message.toLowerCase().contains(q);
    }).toList(growable: false);
  }

  Future<void> _exportLogs(BuildContext context, List<StudioLogEntry> filtered) async {
    final StringBuffer buf = StringBuffer()
      ..writeln('=== CapStudio Diagnostic Logs ===')
      ..writeln('Generated: ${DateTime.now().toIso8601String()}')
      ..writeln('Entries: ${filtered.length}')
      ..writeln();
    for (final StudioLogEntry e in filtered) {
      buf.writeln(e.formatLine());
    }
    final String scrubbed = const DiagnosticRedactor().redact(buf.toString()).redactedText;
    await Clipboard.setData(ClipboardData(text: scrubbed));
    if (!context.mounted) return;
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(
        content: Text('Copied ${filtered.length} diagnostic log entries to clipboard.'),
        duration: const Duration(seconds: 2),
      ),
    );
  }

  Color _colorFor(StudioLogLevel level) => switch (level) {
        StudioLogLevel.error => const Color(0xFFF87171),
        StudioLogLevel.warning => StudioTokens.accentAmber,
        StudioLogLevel.action => const Color(0xFF38BDF8),
        StudioLogLevel.info => StudioTokens.accentMint,
        StudioLogLevel.debug => StudioTokens.accentViolet,
      };

  @override
  Widget build(BuildContext context) {
    return AnimatedBuilder(
      animation: StudioLogService.instance,
      builder: (BuildContext ctx, Widget? _) {
        final List<StudioLogEntry> filtered = _filtered(StudioLogService.instance.entries);
        return LayoutBuilder(
          builder: (BuildContext _, BoxConstraints box) {
            final bool compactH = box.maxHeight < 280;
            final Widget listBody = filtered.isEmpty
                ? const Center(child: Text('No log entries.', style: TextStyle(color: StudioTokens.textMuted, fontSize: 11.5)))
                : ListView.builder(
                    itemCount: filtered.length,
                    itemBuilder: (BuildContext _, int i) {
                      final StudioLogEntry e = filtered[filtered.length - 1 - i];
                      final Color c = _colorFor(e.level);
                      return Container(
                        margin: const EdgeInsets.only(bottom: 4),
                        padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 5),
                        decoration: BoxDecoration(
                          color: Colors.white.withValues(alpha: 0.03),
                          borderRadius: BorderRadius.circular(6),
                          border: BorderDirectional(start: BorderSide(color: c, width: 3)),
                        ),
                        child: Text(
                          e.formatLine(),
                          style: const TextStyle(color: StudioTokens.textSecondary, fontSize: 10.5, fontFamily: 'monospace', height: 1.3),
                        ),
                      );
                    },
                  );
            final List<Widget> headerChildren = <Widget>[
            Wrap(
              spacing: 6,
              runSpacing: 6,
              alignment: WrapAlignment.spaceBetween,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: <Widget>[
                Row(
                  mainAxisSize: MainAxisSize.min,
                  children: <Widget>[
                    const Icon(Icons.terminal_outlined, size: 16, color: StudioTokens.accentAmber),
                    const SizedBox(width: 6),
                    const Flexible(child: Text('Debug Logs', maxLines: 1, overflow: TextOverflow.ellipsis, style: TextStyle(color: StudioTokens.textPrimary, fontSize: 14, fontWeight: FontWeight.w700))),
                    const SizedBox(width: 6),
                    StudioBadgePill(label: '${filtered.length}', accent: StudioTokens.accentAmber),
                  ],
                ),
                Wrap(
                  spacing: 6,
                  runSpacing: 4,
                  children: <Widget>[
                    StudioGlassActionChip(
                      key: const ValueKey<String>('logs_export_btn'),
                      icon: Icons.copy_all_rounded,
                      label: 'Export Logs',
                      accent: StudioTokens.accentAmber,
                      onTap: () => _exportLogs(ctx, filtered),
                    ),
                    StudioGlassActionChip(
                      key: const ValueKey<String>('logs_clear_btn'),
                      icon: Icons.delete_sweep_outlined,
                      tooltip: 'Clear Logs',
                      onTap: StudioLogService.instance.clear,
                    ),
                    if (!widget.isFullscreen)
                      StudioGlassActionChip(
                        key: const ValueKey<String>('logs_fullscreen_btn'),
                        icon: Icons.open_in_full_rounded,
                        tooltip: 'Fullscreen Console',
                        onTap: () => StudioLogsPanel.showFullscreen(ctx),
                      )
                    else
                      StudioGlassActionChip(
                        icon: Icons.close_rounded,
                        label: 'Close',
                        onTap: () => Navigator.of(ctx).pop(),
                      ),
                  ],
                ),
              ],
            ),
            const SizedBox(height: 8),
            TextField(
              key: const ValueKey<String>('logs_search_input'),
              controller: _searchCtrl,
              onChanged: (String v) => setState(() => _query = v),
              style: const TextStyle(color: StudioTokens.textPrimary, fontSize: 11.5),
              decoration: InputDecoration(
                isDense: true,
                hintText: 'Filter logs by module or message...',
                hintStyle: const TextStyle(color: StudioTokens.textMuted, fontSize: 11),
                prefixIcon: const Icon(Icons.search_rounded, size: 14, color: StudioTokens.textMuted),
                filled: true,
                fillColor: Colors.white.withValues(alpha: 0.04),
                border: OutlineInputBorder(borderRadius: BorderRadius.circular(9), borderSide: const BorderSide(color: StudioTokens.borderGlass)),
              ),
            ),
            const SizedBox(height: 6),
            Wrap(
              spacing: 5,
              runSpacing: 5,
              children: <Widget>[
                _levelChip('All', null, StudioTokens.accentAmber),
                _levelChip('Error', StudioLogLevel.error, _colorFor(StudioLogLevel.error)),
                _levelChip('Warn', StudioLogLevel.warning, _colorFor(StudioLogLevel.warning)),
                _levelChip('Action', StudioLogLevel.action, _colorFor(StudioLogLevel.action)),
                _levelChip('Info', StudioLogLevel.info, _colorFor(StudioLogLevel.info)),
                _levelChip('Debug', StudioLogLevel.debug, _colorFor(StudioLogLevel.debug)),
              ],
            ),
            const SizedBox(height: 8),
            ];
            if (compactH) {
              return SingleChildScrollView(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: <Widget>[...headerChildren, SizedBox(height: 110, child: listBody)],
                ),
              );
            }
            return Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: <Widget>[...headerChildren, Expanded(child: listBody)],
            );
          },
        );
      },
    );
  }

  Widget _levelChip(String label, StudioLogLevel? level, Color color) {
    final bool active = _selectedLevel == level;
    return InkWell(
      onTap: () => setState(() => _selectedLevel = active ? null : level),
      borderRadius: BorderRadius.circular(6),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 3),
        decoration: BoxDecoration(
          color: active ? color.withValues(alpha: 0.2) : Colors.white.withValues(alpha: 0.04),
          borderRadius: BorderRadius.circular(6),
          border: Border.all(color: active ? color : StudioTokens.borderGlass, width: 0.8),
        ),
        child: Text(label, style: TextStyle(color: active ? color : StudioTokens.textMuted, fontSize: 10, fontWeight: active ? FontWeight.w700 : FontWeight.w500)),
      ),
    );
  }
}
