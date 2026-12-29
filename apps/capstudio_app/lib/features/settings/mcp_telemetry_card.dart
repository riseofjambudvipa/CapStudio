// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_ai_offline_ffi.dart';
import '../../core/ffi/capstudio_native_bridge.dart';
import '../../core/theme/studio_glass.dart';
import '../../core/theme/studio_glass_theme.dart';
import 'settings_controller.dart';
import 'settings_screen.dart';

/// Callback signature for invoking stateless MCP `2026-07-28` telemetry probes.
typedef McpTelemetryInvoker =
    Map<String, Object?> Function(Map<String, Object?> request);

/// Responsive Liquid Glass telemetry card showing stateless MCP `2026-07-28`
/// `server/discover` capability card, deterministic FNV-1a ETag cache status,
/// and `io.modelcontextprotocol/tasks` queue telemetry inside [StudioSettingsScreen].
class McpTelemetryCard extends StatefulWidget {
  const McpTelemetryCard({
    super.key,
    required this.controller,
    required this.glass,
    required this.isMicro,
    this.invoker,
  });

  final StudioSettingsController controller;
  final StudioGlassTheme glass;
  final bool isMicro;
  final McpTelemetryInvoker? invoker;

  @override
  State<McpTelemetryCard> createState() => _McpTelemetryCardState();
}

class _McpTelemetryCardState extends State<McpTelemetryCard> {
  CapStudioNativeBridge? _nativeBridge;
  bool _nativeBacked = false;
  String _protocolVersion = '2026-07-28';
  bool _stateless = true;
  String _etag = '';
  int _ttlMs = 300000;
  String _cacheScope = 'server';
  bool _notModified = false;
  int _toolCount = 0;
  List<String> _extensions = const <String>['io.modelcontextprotocol/tasks'];
  int _activeTasks = 0;
  int _completedTasks = 0;
  int _totalTasks = 0;
  List<Map<String, Object?>> _tasks = const <Map<String, Object?>>[];
  String? _lastError;

  static const List<Map<String, Object?>> _defaultTaskProbes =
      <Map<String, Object?>>[
        <String, Object?>{
          'tool_name': 'timeline.transcribe',
          'target_state': 'running',
          'progress_pct': 60,
          'arguments': <String, Object?>{'language': 'hi-en'},
        },
        <String, Object?>{
          'tool_name': 'export.hdr10',
          'target_state': 'completed',
          'progress_pct': 100,
          'result': <String, Object?>{'profile': 'p010_bt2020'},
        },
      ];

  @override
  void initState() {
    super.initState();
    _initBridge();
    _probeTelemetry();
  }

  void _initBridge() {
    if (widget.invoker != null) {
      _nativeBacked = true;
      return;
    }
    final StudioSettingsController ctrl = widget.controller;
    if (ctrl.engineService != null && ctrl.engineService!.isNativeLoaded) {
      _nativeBacked = true;
      return;
    }
    try {
      _nativeBridge = CapStudioNativeBridge.open();
      _nativeBacked = true;
    } catch (_) {
      _nativeBacked = false;
    }
  }

  Map<String, Object?> _invoke(Map<String, Object?> req) {
    if (widget.invoker != null) {
      return widget.invoker!(req);
    }
    final StudioSettingsController ctrl = widget.controller;
    if (ctrl.engineService != null && ctrl.engineService!.isNativeLoaded) {
      return ctrl.engineService!.mcpTelemetry(req);
    }
    if (_nativeBridge != null) {
      return _nativeBridge!.mcpTelemetry(req);
    }
    // Deterministic pure-Dart fallback when native .so/.dylib is unavailable.
    const String fallbackEtag = '"mcp-tools-fallback-20260728"';
    final bool cacheHit = req['if_none_match'] == fallbackEtag;
    return <String, Object?>{
      'ok': true,
      'discover': <String, Object?>{
        'protocolVersion': '2026-07-28',
        'serverName': 'capstudio-mcp',
        'serverVersion': StudioSettingsController.kAppVersion,
        'stateless': true,
        'toolsCache': <String, Object?>{
          'etag': fallbackEtag,
          'ttlMs': 300000,
          'cacheScope': 'server',
        },
        'subscriptionsSupported': true,
        'extensions': <String>['io.modelcontextprotocol/tasks'],
      },
      'tools_list': <String, Object?>{
        'etag': fallbackEtag,
        'ttlMs': 300000,
        'cacheScope': 'server',
        'notModified': cacheHit,
        'toolCount': 6,
        'returnedToolCount': cacheHit ? 0 : 6,
      },
      'tasks_summary': <String, Object?>{
        'maxActiveTasks': 16,
        'activeTasks': 1,
        'completedTasks': 1,
        'totalTasks': 2,
      },
      'tasks': <Map<String, Object?>>[
        <String, Object?>{
          'taskId': 'task-000001',
          'toolName': 'timeline.transcribe',
          'state': 'running',
          'progressPct': 60,
        },
        <String, Object?>{
          'taskId': 'task-000002',
          'toolName': 'export.hdr10',
          'state': 'completed',
          'progressPct': 100,
        },
      ],
    };
  }

  void _probeTelemetry({bool conditionalEtag = false}) {
    final Map<String, Object?> req = <String, Object?>{
      'max_active_tasks': 16,
      'tasks': _defaultTaskProbes,
      if (conditionalEtag && _etag.isNotEmpty) 'if_none_match': _etag,
    };
    final Map<String, Object?> resp = _invoke(req);
    if (!mounted) return;
    if (resp['ok'] != true) {
      setState(() {
        _lastError = (resp['error'] as String?) ?? 'MCP telemetry probe failed';
      });
      return;
    }

    final Map<String, Object?> discover =
        (resp['discover'] as Map<Object?, Object?>?)?.cast<String, Object?>() ??
        <String, Object?>{};
    final Map<String, Object?> toolsList =
        (resp['tools_list'] as Map<Object?, Object?>?)
            ?.cast<String, Object?>() ??
        <String, Object?>{};
    final Map<String, Object?> summary =
        (resp['tasks_summary'] as Map<Object?, Object?>?)
            ?.cast<String, Object?>() ??
        <String, Object?>{};
    final List<Object?> rawExts =
        (discover['extensions'] as List<Object?>?) ?? const <Object?>[];
    final List<Object?> rawTasks =
        (resp['tasks'] as List<Object?>?) ?? const <Object?>[];

    setState(() {
      _lastError = null;
      _protocolVersion =
          (discover['protocolVersion'] as String?) ?? '2026-07-28';
      _stateless = (discover['stateless'] as bool?) ?? true;
      _etag = (toolsList['etag'] as String?) ?? '';
      _ttlMs = (toolsList['ttlMs'] as int?) ?? 300000;
      _cacheScope = (toolsList['cacheScope'] as String?) ?? 'server';
      _notModified = (toolsList['notModified'] as bool?) ?? false;
      _toolCount = (toolsList['toolCount'] as int?) ?? 0;
      _extensions = rawExts.whereType<String>().toList(growable: false);
      _activeTasks = (summary['activeTasks'] as int?) ?? 0;
      _completedTasks = (summary['completedTasks'] as int?) ?? 0;
      _totalTasks = (summary['totalTasks'] as int?) ?? 0;
      _tasks = rawTasks
          .whereType<Map<Object?, Object?>>()
          .map((Map<Object?, Object?> m) => m.cast<String, Object?>())
          .toList(growable: false);
    });
  }

  @override
  Widget build(BuildContext context) {
    final StudioGlassTheme glass = widget.glass;
    final bool isMicro = widget.isMicro;

    return SettingsGlassCard(
      key: const Key('mcp_telemetry_card'),
      title: isMicro ? 'MCP 2026' : 'MCP 2026-07-28 Discover & Tasks',
      glass: glass,
      isMicro: isMicro,
      trailing: StudioBadgePill(
        key: const Key('mcp_protocol_badge'),
        label: _stateless ? '$_protocolVersion · Stateless' : _protocolVersion,
        accent: glass.accent,
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          Wrap(
            spacing: isMicro ? 4 : 6,
            runSpacing: isMicro ? 4 : 6,
            children: <Widget>[
              StudioBadgePill(
                key: const Key('mcp_bridge_mode_badge'),
                label: _nativeBacked ? 'Rust FFI' : 'Local Spec',
                accent: StudioTokens.accentMint,
              ),
              StudioBadgePill(
                key: const Key('mcp_tools_count_badge'),
                label: '$_toolCount tools · ${_ttlMs ~/ 1000}s $_cacheScope',
                accent: glass.accent,
              ),
              StudioBadgePill(
                key: const Key('mcp_etag_cache_badge'),
                label: _notModified ? '304 Cache Hit' : '200 Catalog',
                accent: _notModified ? StudioTokens.accentMint : glass.accent,
              ),
              for (final String ext in _extensions)
                StudioBadgePill(label: ext, accent: glass.accent),
            ],
          ),
          SizedBox(height: isMicro ? 4 : 8),
          Text(
            'ETag: ${_etag.isEmpty ? '—' : _etag}',
            key: const Key('mcp_etag_text'),
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(
              color: glass.textSecondary,
              fontFamily: 'monospace',
              fontSize: isMicro ? 8.5 : 10.5,
            ),
          ),
          if (_lastError != null) ...<Widget>[
            const SizedBox(height: 4),
            Text(
              _lastError!,
              key: const Key('mcp_telemetry_error'),
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                color: Theme.of(context).colorScheme.error,
                fontSize: isMicro ? 9 : 11,
              ),
            ),
          ],
          SizedBox(height: isMicro ? 6 : 8),
          Text(
            'Tasks: $_activeTasks active · $_completedTasks done · $_totalTasks total',
            key: const Key('mcp_tasks_summary_text'),
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(
              color: glass.textPrimary,
              fontSize: isMicro ? 9.5 : 11.5,
              fontWeight: FontWeight.w600,
            ),
          ),
          SizedBox(height: isMicro ? 4 : 6),
          for (final Map<String, Object?> task in _tasks)
            Padding(
              padding: const EdgeInsets.only(bottom: 4),
              child: Container(
                key: Key('mcp_task_row_${task['taskId'] ?? task['toolName']}'),
                padding: EdgeInsets.all(isMicro ? 4 : 8),
                decoration: BoxDecoration(
                  color: glass.elevatedSurface,
                  borderRadius: BorderRadius.circular(8),
                  border: Border.all(color: glass.borderGlass),
                ),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: <Widget>[
                    Wrap(
                      spacing: 6,
                      runSpacing: 2,
                      crossAxisAlignment: WrapCrossAlignment.center,
                      children: <Widget>[
                        Text(
                          '${task['toolName'] ?? 'task'}',
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(
                            color: glass.textPrimary,
                            fontSize: isMicro ? 9 : 11,
                            fontWeight: FontWeight.w600,
                          ),
                        ),
                        Text(
                          '${task['state'] ?? 'queued'} · ${task['progressPct'] ?? 0}%',
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(
                            color: glass.textSecondary,
                            fontSize: isMicro ? 8.5 : 10.5,
                          ),
                        ),
                      ],
                    ),
                    const SizedBox(height: 4),
                    LinearProgressIndicator(
                      value: ((task['progressPct'] as num?) ?? 0).toDouble() / 100.0,
                      minHeight: isMicro ? 3 : 4,
                      backgroundColor: glass.borderGlass,
                      color: glass.accent,
                    ),
                  ],
                ),
              ),
            ),
          SizedBox(height: isMicro ? 4 : 6),
          Wrap(
            spacing: 6,
            runSpacing: 6,
            children: <Widget>[
              SettingsPillChip(
                key: const Key('mcp_refresh_telemetry_btn'),
                label: isMicro ? 'Refresh' : 'Refresh Discover',
                selected: false,
                onTap: () => _probeTelemetry(conditionalEtag: false),
                glass: glass,
                isMicro: isMicro,
              ),
              SettingsPillChip(
                key: const Key('mcp_probe_etag_btn'),
                label: isMicro ? '304 Probe' : 'Probe ETag 304',
                selected: true,
                onTap: () => _probeTelemetry(conditionalEtag: true),
                glass: glass,
                isMicro: isMicro,
              ),
            ],
          ),
        ],
      ),
    );
  }
}
