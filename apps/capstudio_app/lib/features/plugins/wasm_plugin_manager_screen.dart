// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import 'wasm_plugin_models.dart';

/// Responsive zero-overflow `.vskill` WebAssembly Plugin Manager screen displaying
/// SHA-256 verification status, deny-by-default capability badges, and deterministic
/// fuel/memory telemetry meters across `120x240` through `3840x2160`.
class WasmPluginManagerScreen extends StatefulWidget {
  const WasmPluginManagerScreen({super.key, this.controller, this.engineService});

  final WasmPluginManagerController? controller;
  final CapStudioEngineService? engineService;

  @override
  State<WasmPluginManagerScreen> createState() =>
      _WasmPluginManagerScreenState();
}

class _WasmPluginManagerScreenState extends State<WasmPluginManagerScreen> {
  late WasmPluginManagerController _controller;
  late bool _ownsController;

  @override
  void initState() {
    super.initState();
    _ownsController = widget.controller == null;
    _controller = widget.controller ?? WasmPluginManagerController(engineService: widget.engineService);
  }

  @override
  void dispose() {
    if (_ownsController) {
      _controller.dispose();
    }
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final ColorScheme scheme = Theme.of(context).colorScheme;
    return Scaffold(
      body: SafeArea(
        child: ListenableBuilder(
          listenable: _controller,
          builder: (BuildContext context, _) {
            return LayoutBuilder(
              builder: (BuildContext context, BoxConstraints constraints) {
                final bool isMicro = constraints.maxWidth < 260;
                final double maxWidth = constraints.maxWidth >= 1400
                    ? 1120
                    : constraints.maxWidth;
                final List<WasmPluginEntry> items = _controller.filteredPlugins;

                return SingleChildScrollView(
                  padding: EdgeInsets.all(isMicro ? 4 : 14),
                  child: Center(
                    child: ConstrainedBox(
                      constraints: BoxConstraints(maxWidth: maxWidth),
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.stretch,
                        children: <Widget>[
                          _buildHeader(scheme, isMicro),
                          SizedBox(height: isMicro ? 6 : 12),
                          _buildFilterBar(scheme, isMicro),
                          SizedBox(height: isMicro ? 6 : 10),
                          _buildStatusBanner(scheme, isMicro),
                          SizedBox(height: isMicro ? 6 : 12),
                          if (items.isEmpty)
                            Padding(
                              padding: const EdgeInsets.all(16),
                              child: Text(
                                'No matching .vskill plugins.',
                                key: const Key('wasm_plugin_empty_state'),
                                style: TextStyle(fontSize: isMicro ? 10 : 13),
                              ),
                            )
                          else
                            for (final WasmPluginEntry entry in items)
                              Padding(
                                padding: EdgeInsets.only(
                                  bottom: isMicro ? 6 : 10,
                                ),
                                child: _WasmPluginCard(
                                  entry: entry,
                                  isMicro: isMicro,
                                  onToggle: (bool v) =>
                                      _controller.togglePlugin(entry.id, v),
                                  onRunDryRun: () =>
                                      _controller.runSandboxDryRun(entry.id),
                                ),
                              ),
                        ],
                      ),
                    ),
                  ),
                );
              },
            );
          },
        ),
      ),
    );
  }

  Widget _buildHeader(ColorScheme scheme, bool isMicro) {
    return Wrap(
      spacing: isMicro ? 4 : 10,
      runSpacing: 6,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: <Widget>[
        Text(
          isMicro ? 'Plugins' : '.vskill WASM Plugin Manager',
          key: const Key('wasm_plugin_manager_title'),
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: TextStyle(
            fontSize: isMicro ? 12 : 20,
            fontWeight: FontWeight.w700,
          ),
        ),
        _MetricPill(
          label: 'Verified ${_controller.verifiedCount}/${_controller.plugins.length}',
          color: scheme.primary,
          isMicro: isMicro,
        ),
        _MetricPill(
          label: 'Active ${_controller.activeCount}',
          color: scheme.secondary,
          isMicro: isMicro,
        ),
        _MetricPill(
          key: const Key('wasm_plugin_ffi_badge'),
          label: _controller.isNativeWasmLive ? 'Rust wasmi FFI' : 'Offline Sandbox',
          color: _controller.isNativeWasmLive ? Colors.green.shade600 : scheme.outline,
          isMicro: isMicro,
        ),
        if (!isMicro)
          _MetricPill(
            label: '64 MiB Cap · Zero-Network',
            color: scheme.tertiary,
            isMicro: isMicro,
          ),
      ],
    );
  }

  Widget _buildFilterBar(ColorScheme scheme, bool isMicro) {
    return Wrap(
      spacing: 8,
      runSpacing: 6,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: <Widget>[
        SizedBox(
          width: isMicro ? 108 : 260,
          child: TextField(
            key: const Key('wasm_plugin_search_field'),
            onChanged: _controller.setSearchQuery,
            style: TextStyle(fontSize: isMicro ? 10 : 13),
            decoration: InputDecoration(
              isDense: true,
              hintText: isMicro ? 'Search' : 'Search plugin or SHA-256...',
              border: const OutlineInputBorder(),
              contentPadding: EdgeInsets.symmetric(
                horizontal: isMicro ? 6 : 10,
                vertical: isMicro ? 6 : 8,
              ),
            ),
          ),
        ),
        FilterChip(
          key: const Key('wasm_plugin_verified_filter'),
          selected: _controller.onlyVerified,
          onSelected: _controller.setOnlyVerified,
          label: Text(
            isMicro ? 'Verified' : 'SHA-256 Verified Only',
            style: TextStyle(fontSize: isMicro ? 9 : 12),
          ),
          visualDensity: VisualDensity.compact,
        ),
      ],
    );
  }

  Widget _buildStatusBanner(ColorScheme scheme, bool isMicro) {
    return Container(
      padding: EdgeInsets.all(isMicro ? 6 : 10),
      decoration: BoxDecoration(
        color: scheme.surfaceContainerHighest.withValues(alpha: 0.6),
        borderRadius: BorderRadius.circular(10),
        border: Border.all(color: scheme.outlineVariant),
      ),
      child: Text(
        _controller.statusMessage,
        key: const Key('wasm_plugin_status_banner'),
        maxLines: 3,
        overflow: TextOverflow.ellipsis,
        style: TextStyle(fontSize: isMicro ? 9 : 12),
      ),
    );
  }
}

class _WasmPluginCard extends StatelessWidget {
  const _WasmPluginCard({
    required this.entry,
    required this.isMicro,
    required this.onToggle,
    required this.onRunDryRun,
  });

  final WasmPluginEntry entry;
  final bool isMicro;
  final ValueChanged<bool> onToggle;
  final VoidCallback onRunDryRun;

  @override
  Widget build(BuildContext context) {
    final ColorScheme scheme = Theme.of(context).colorScheme;
    final bool isVerified =
        entry.verificationStatus == WasmVerificationStatus.verified;
    final Color statusColor = isVerified ? Colors.green.shade600 : scheme.error;

    return Card(
      elevation: 0,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(12),
        side: BorderSide(
          color: isVerified ? scheme.outlineVariant : scheme.error,
        ),
      ),
      child: Padding(
        padding: EdgeInsets.all(isMicro ? 6 : 12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Wrap(
              spacing: 6,
              runSpacing: 4,
              alignment: WrapAlignment.spaceBetween,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: <Widget>[
                Text(
                  entry.name,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: TextStyle(
                    fontSize: isMicro ? 10 : 15,
                    fontWeight: FontWeight.w700,
                  ),
                ),
                _MetricPill(
                  label: entry.verificationStatus.label,
                  color: statusColor,
                  isMicro: isMicro,
                ),
              ],
            ),
            SizedBox(height: isMicro ? 3 : 6),
            Text(
              'v${entry.version} · ABI v${entry.abiVersion} · SHA-256 ${entry.shortSha256}',
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                fontSize: isMicro ? 8 : 11,
                color: scheme.onSurfaceVariant,
              ),
            ),
            SizedBox(height: isMicro ? 4 : 8),
            Wrap(
              spacing: 4,
              runSpacing: 4,
              children: <Widget>[
                for (final WasmCapabilityBadge badge in entry.capabilities)
                  _MetricPill(
                    label: badge.label,
                    color: badge.isAllowed ? scheme.primary : scheme.error,
                    isMicro: isMicro,
                  ),
              ],
            ),
            SizedBox(height: isMicro ? 6 : 10),
            _TelemetryMeter(
              label:
                  'Fuel: ${entry.telemetry.fuelConsumed} / ${entry.telemetry.fuelBudget}',
              ratio: entry.telemetry.fuelUsageRatio,
              color: scheme.primary,
              isMicro: isMicro,
            ),
            SizedBox(height: isMicro ? 4 : 6),
            _TelemetryMeter(
              label:
                  'Memory: ${entry.telemetry.memorySummaryLabel} · Metrics: ${entry.telemetry.metricsLogged}',
              ratio: entry.telemetry.memoryUsageRatio,
              color: scheme.secondary,
              isMicro: isMicro,
            ),
            SizedBox(height: isMicro ? 6 : 10),
            Wrap(
              spacing: 8,
              runSpacing: 4,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: <Widget>[
                Switch(
                  key: Key('wasm_plugin_switch_${entry.id}'),
                  value: entry.enabled,
                  onChanged: onToggle,
                ),
                FilledButton.tonal(
                  key: Key('wasm_plugin_run_${entry.id}'),
                  onPressed: onRunDryRun,
                  child: Text(
                    isMicro ? 'Run' : 'Run Sandbox',
                    style: TextStyle(fontSize: isMicro ? 9 : 12),
                  ),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}

class _TelemetryMeter extends StatelessWidget {
  const _TelemetryMeter({
    required this.label,
    required this.ratio,
    required this.color,
    required this.isMicro,
  });

  final String label;
  final double ratio;
  final Color color;
  final bool isMicro;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Text(
          label,
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: TextStyle(fontSize: isMicro ? 8 : 11),
        ),
        const SizedBox(height: 2),
        LinearProgressIndicator(
          value: ratio,
          minHeight: isMicro ? 4 : 6,
          color: color,
          borderRadius: BorderRadius.circular(4),
        ),
      ],
    );
  }
}

class _MetricPill extends StatelessWidget {
  const _MetricPill({
    super.key,
    required this.label,
    required this.color,
    required this.isMicro,
  });

  final String label;
  final Color color;
  final bool isMicro;

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: EdgeInsets.symmetric(
        horizontal: isMicro ? 4 : 8,
        vertical: isMicro ? 1 : 3,
      ),
      decoration: BoxDecoration(
        color: color.withValues(alpha: 0.14),
        borderRadius: BorderRadius.circular(999),
        border: Border.all(color: color.withValues(alpha: 0.5)),
      ),
      child: Text(
        label,
        maxLines: 1,
        overflow: TextOverflow.ellipsis,
        style: TextStyle(
          fontSize: isMicro ? 8 : 11,
          fontWeight: FontWeight.w600,
          color: color,
        ),
      ),
    );
  }
}
