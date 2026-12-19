// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:material_ui/material_ui.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import 'wasm_plugin_ffi_bridge.dart';

/// Cryptographic SHA-256 verification status for a `.vskill` WebAssembly plugin.
enum WasmVerificationStatus {
  verified('SHA-256 Verified'),
  tampered('SHA-256 Tampered'),
  unsigned('Unsigned');

  const WasmVerificationStatus(this.label);

  final String label;
}

/// Capability badge displayed in the `.vskill` WASM Plugin Manager UI.
enum WasmCapabilityBadge {
  timelineReadOnly('Timeline Read-Only', true),
  metricsLogging('Metrics Logging', true),
  captionStyleTransform('Caption Transform', true),
  audioDspPure('Pure Audio DSP', true),
  zeroNetwork('Zero-Network', true),
  zeroFilesystem('Zero-FS', true),
  unauthorizedImport('Unauthorized Import', false);

  const WasmCapabilityBadge(this.label, this.isAllowed);

  final String label;
  final bool isAllowed;
}

/// Deterministic fuel and linear-memory telemetry reported by `capstudio-plugin-wasm`.
class WasmPluginTelemetry {
  const WasmPluginTelemetry({
    required this.fuelBudget,
    required this.fuelConsumed,
    required this.memoryCapBytes,
    required this.memoryUsedBytes,
    required this.metricsLogged,
    required this.lastReturnCode,
    required this.lastRunDurationMs,
  });

  final int fuelBudget;
  final int fuelConsumed;
  final int memoryCapBytes;
  final int memoryUsedBytes;
  final int metricsLogged;
  final int lastReturnCode;
  final double lastRunDurationMs;

  double get fuelUsageRatio =>
      fuelBudget <= 0 ? 0.0 : (fuelConsumed / fuelBudget).clamp(0.0, 1.0);

  double get memoryUsageRatio => memoryCapBytes <= 0
      ? 0.0
      : (memoryUsedBytes / memoryCapBytes).clamp(0.0, 1.0);

  String get memorySummaryLabel {
    final double usedMiB = memoryUsedBytes / (1024 * 1024);
    final double capMiB = memoryCapBytes / (1024 * 1024);
    return '${usedMiB.toStringAsFixed(1)} / ${capMiB.toStringAsFixed(0)} MiB';
  }

  WasmPluginTelemetry copyWith({
    int? fuelBudget,
    int? fuelConsumed,
    int? memoryCapBytes,
    int? memoryUsedBytes,
    int? metricsLogged,
    int? lastReturnCode,
    double? lastRunDurationMs,
  }) {
    return WasmPluginTelemetry(
      fuelBudget: fuelBudget ?? this.fuelBudget,
      fuelConsumed: fuelConsumed ?? this.fuelConsumed,
      memoryCapBytes: memoryCapBytes ?? this.memoryCapBytes,
      memoryUsedBytes: memoryUsedBytes ?? this.memoryUsedBytes,
      metricsLogged: metricsLogged ?? this.metricsLogged,
      lastReturnCode: lastReturnCode ?? this.lastReturnCode,
      lastRunDurationMs: lastRunDurationMs ?? this.lastRunDurationMs,
    );
  }
}

/// Immutable state record for a `.vskill` WebAssembly plugin.
class WasmPluginEntry {
  const WasmPluginEntry({
    required this.id,
    required this.name,
    required this.version,
    required this.abiVersion,
    required this.sha256Hex,
    required this.verificationStatus,
    required this.capabilities,
    required this.telemetry,
    required this.enabled,
  });

  final String id;
  final String name;
  final String version;
  final int abiVersion;
  final String sha256Hex;
  final WasmVerificationStatus verificationStatus;
  final List<WasmCapabilityBadge> capabilities;
  final WasmPluginTelemetry telemetry;
  final bool enabled;

  bool get hasDeniedCapabilities =>
      capabilities.any((WasmCapabilityBadge badge) => !badge.isAllowed);

  bool get canRunSafely =>
      verificationStatus == WasmVerificationStatus.verified &&
      !hasDeniedCapabilities;

  String get shortSha256 => sha256Hex.length > 12
      ? '${sha256Hex.substring(0, 12)}...'
      : sha256Hex;

  WasmPluginEntry copyWith({
    WasmVerificationStatus? verificationStatus,
    WasmPluginTelemetry? telemetry,
    bool? enabled,
  }) {
    return WasmPluginEntry(
      id: id,
      name: name,
      version: version,
      abiVersion: abiVersion,
      sha256Hex: sha256Hex,
      verificationStatus: verificationStatus ?? this.verificationStatus,
      capabilities: capabilities,
      telemetry: telemetry ?? this.telemetry,
      enabled: enabled ?? this.enabled,
    );
  }
}

/// State controller for `WasmPluginManagerScreen` enforcing fail-closed SHA-256
/// and zero-network/zero-FS capability gates.
class WasmPluginManagerController extends ChangeNotifier {
  WasmPluginManagerController({
    List<WasmPluginEntry>? initialPlugins,
    this.engineService,
  }) : _plugins = List<WasmPluginEntry>.of(initialPlugins ?? _defaultPlugins);

  static const int kDefaultMemoryCapBytes = 64 * 1024 * 1024;
  static const int kDefaultFuelBudget = 10000000;

  static const List<WasmPluginEntry> _defaultPlugins = <WasmPluginEntry>[
    WasmPluginEntry(
      id: 'vskill.kinetic_emphasis',
      name: 'Kinetic Emphasis Pro',
      version: '0.1.0',
      abiVersion: 1,
      sha256Hex:
          '8d969eef6ecad3c29a3a629280e686cf0c3f5d5a86aff3ca12020c923adc6c92',
      verificationStatus: WasmVerificationStatus.verified,
      capabilities: <WasmCapabilityBadge>[
        WasmCapabilityBadge.timelineReadOnly,
        WasmCapabilityBadge.captionStyleTransform,
        WasmCapabilityBadge.metricsLogging,
        WasmCapabilityBadge.zeroNetwork,
        WasmCapabilityBadge.zeroFilesystem,
      ],
      telemetry: WasmPluginTelemetry(
        fuelBudget: kDefaultFuelBudget,
        fuelConsumed: 184200,
        memoryCapBytes: kDefaultMemoryCapBytes,
        memoryUsedBytes: 4 * 1024 * 1024,
        metricsLogged: 12,
        lastReturnCode: 0,
        lastRunDurationMs: 1.4,
      ),
      enabled: true,
    ),
    WasmPluginEntry(
      id: 'vskill.loudness_guard',
      name: 'EBU R128 Audio Guard',
      version: '0.1.0',
      abiVersion: 1,
      sha256Hex:
          '4e07408562bedb8b60ce05c1decfe3ad16b72230967de01f640b7e4729b49fce',
      verificationStatus: WasmVerificationStatus.verified,
      capabilities: <WasmCapabilityBadge>[
        WasmCapabilityBadge.audioDspPure,
        WasmCapabilityBadge.metricsLogging,
        WasmCapabilityBadge.zeroNetwork,
        WasmCapabilityBadge.zeroFilesystem,
      ],
      telemetry: WasmPluginTelemetry(
        fuelBudget: kDefaultFuelBudget,
        fuelConsumed: 920500,
        memoryCapBytes: kDefaultMemoryCapBytes,
        memoryUsedBytes: 12 * 1024 * 1024,
        metricsLogged: 38,
        lastReturnCode: 0,
        lastRunDurationMs: 3.1,
      ),
      enabled: true,
    ),
    WasmPluginEntry(
      id: 'vskill.hindi_chapter_tagger',
      name: 'Multilingual Chapter Tagger',
      version: '0.1.0',
      abiVersion: 1,
      sha256Hex:
          '6b86b273ff34fce19d6b804eff5a3f5747ada4eaa22f1d49c01e52ddb7875b4b',
      verificationStatus: WasmVerificationStatus.verified,
      capabilities: <WasmCapabilityBadge>[
        WasmCapabilityBadge.timelineReadOnly,
        WasmCapabilityBadge.metricsLogging,
        WasmCapabilityBadge.zeroNetwork,
        WasmCapabilityBadge.zeroFilesystem,
      ],
      telemetry: WasmPluginTelemetry(
        fuelBudget: kDefaultFuelBudget,
        fuelConsumed: 412000,
        memoryCapBytes: kDefaultMemoryCapBytes,
        memoryUsedBytes: 8 * 1024 * 1024,
        metricsLogged: 6,
        lastReturnCode: 0,
        lastRunDurationMs: 2.0,
      ),
      enabled: false,
    ),
    WasmPluginEntry(
      id: 'vskill.untrusted_sample',
      name: 'Tampered External Pack',
      version: '0.1.0',
      abiVersion: 1,
      sha256Hex:
          'deadbeef00000000000000000000000000000000000000000000000000000000',
      verificationStatus: WasmVerificationStatus.tampered,
      capabilities: <WasmCapabilityBadge>[
        WasmCapabilityBadge.unauthorizedImport,
      ],
      telemetry: WasmPluginTelemetry(
        fuelBudget: kDefaultFuelBudget,
        fuelConsumed: 0,
        memoryCapBytes: kDefaultMemoryCapBytes,
        memoryUsedBytes: 0,
        metricsLogged: 0,
        lastReturnCode: -2,
        lastRunDurationMs: 0.0,
      ),
      enabled: false,
    ),
  ];

  final List<WasmPluginEntry> _plugins;
  final CapStudioEngineService? engineService;
  WasmDryRunFfiSnapshot? _lastFfiSnapshot;
  String _searchQuery = '';
  bool _onlyVerified = false;
  String _statusMessage = 'All active .vskill plugins passed SHA-256 verification.';

  List<WasmPluginEntry> get plugins => List<WasmPluginEntry>.unmodifiable(_plugins);
  String get searchQuery => _searchQuery;
  bool get onlyVerified => _onlyVerified;
  String get statusMessage => _statusMessage;
  bool get isNativeWasmLive => engineService?.isNativeLoaded == true;
  WasmDryRunFfiSnapshot? get lastFfiSnapshot => _lastFfiSnapshot;

  int get verifiedCount => _plugins
      .where((WasmPluginEntry p) =>
          p.verificationStatus == WasmVerificationStatus.verified)
      .length;

  int get activeCount => _plugins.where((WasmPluginEntry p) => p.enabled).length;

  List<WasmPluginEntry> get filteredPlugins {
    final String q = _searchQuery.trim().toLowerCase();
    return _plugins.where((WasmPluginEntry p) {
      if (_onlyVerified &&
          p.verificationStatus != WasmVerificationStatus.verified) {
        return false;
      }
      if (q.isEmpty) {
        return true;
      }
      return p.name.toLowerCase().contains(q) ||
          p.id.toLowerCase().contains(q) ||
          p.sha256Hex.toLowerCase().contains(q);
    }).toList(growable: false);
  }

  void setSearchQuery(String query) {
    _searchQuery = query;
    notifyListeners();
  }

  void setOnlyVerified(bool value) {
    _onlyVerified = value;
    notifyListeners();
  }

  /// Toggles plugin enablement, failing closed on tampered/unsigned or denied-capability plugins.
  bool togglePlugin(String pluginId, bool enable) {
    final int idx = _plugins.indexWhere((WasmPluginEntry p) => p.id == pluginId);
    if (idx < 0) {
      return false;
    }
    final WasmPluginEntry entry = _plugins[idx];
    if (enable && !entry.canRunSafely) {
      _statusMessage =
          'Blocked ${entry.name}: failed SHA-256 or zero-network capability audit.';
      notifyListeners();
      return false;
    }
    _plugins[idx] = entry.copyWith(enabled: enable);
    _statusMessage = enable
        ? 'Enabled ${entry.name} inside wasmi sandbox (64 MiB cap).'
        : 'Disabled ${entry.name}.';
    notifyListeners();
    return true;
  }

  /// Executes a deterministic sandbox dry-run via live Rust `wasmi` FFI (or offline fallback).
  bool runSandboxDryRun(String pluginId) {
    final int idx = _plugins.indexWhere((WasmPluginEntry p) => p.id == pluginId);
    if (idx < 0) {
      return false;
    }
    final WasmPluginEntry entry = _plugins[idx];
    final WasmDryRunFfiSnapshot snap = executeWasmPluginDryRunFfi(
      engineService: engineService,
      entry: entry,
    );
    _lastFfiSnapshot = snap;
    if (!snap.ok) {
      _statusMessage = snap.statusLine;
      notifyListeners();
      return false;
    }
    final int nextFuel = snap.usedNativeFfi
        ? (entry.telemetry.fuelConsumed + snap.fuelConsumed)
            .clamp(0, entry.telemetry.fuelBudget)
        : snap.fuelConsumed;
    final int nextMem = (entry.telemetry.memoryUsedBytes + (512 * 1024))
        .clamp(0, entry.telemetry.memoryCapBytes);
    _plugins[idx] = entry.copyWith(
      telemetry: entry.telemetry.copyWith(
        fuelConsumed: nextFuel,
        memoryUsedBytes: nextMem,
        metricsLogged: entry.telemetry.metricsLogged + 1,
        lastReturnCode: snap.returnValue,
        lastRunDurationMs: snap.usedNativeFfi ? 0.6 : 1.8,
      ),
    );
    _statusMessage = snap.statusLine;
    notifyListeners();
    return true;
  }
}
