// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:math';

import 'package:flutter/foundation.dart';

import '../../core/ffi/capstudio_engine_service.dart';
import '../../core/ffi/capstudio_native_bridge.dart';
import '../../core/l10n/capstudio_l10n.dart';
import '../../core/theme/studio_palettes.dart';

/// Supported local MCP client integration targets.
enum McpClientTarget {
  claudeDesktop('Claude Desktop'),
  cursor('Cursor'),
  windsurf('Windsurf');

  const McpClientTarget(this.label);
  final String label;
}

/// Manages unified CapStudio settings with deterministic JSON roundtrip,
/// SQLite WAL persistence via Rust FFI, fail-closed bounds, loopback-only
/// MCP/Ollama validation, and redacted BYOK previews.
class StudioSettingsController extends ChangeNotifier {
  StudioSettingsController({
    String localeCode = 'en',
    StudioPaletteId paletteId = StudioPaletteId.obsidianPro,
    bool reduceTransparency = false,
    bool onboardingCompleted = false,
    String whisperModel = 'base',
    int whisperThreads = 4,
    bool useVad = true,
    String defaultExportFolder = kDefaultExportFolder,
    bool alwaysAskExportPath = false,
    bool autoSaveEnabled = true,
    bool enableDebugConsole = false,
    this.debugModeOverride,
    String emojiSearchLanguage = 'auto',
    int exportThreads = 0,
    String aiProvider = 'ollama',
    String ollamaBaseUrl = kDefaultOllamaUrl,
    String byokRedactedPreview = '',
    bool mcpEnabled = false,
    int mcpPort = kDefaultMcpPort,
    int mcpTokenGeneration = 1,
    this.engineService,
    this.dbPath,
    bool autoHydrate = true,
  }) : _localeCode = CapStudioL10n.normalizeLocale(localeCode),
       _paletteId = StudioPalettes.byId(paletteId).id,
       _reduceTransparency = reduceTransparency == true,
       _onboardingCompleted = onboardingCompleted == true,
       _whisperModel = validateWhisperModel(whisperModel),
       _whisperThreads = clampWhisperThreads(whisperThreads),
       _useVad = useVad == true,
       _defaultExportFolder = sanitizeExportFolder(defaultExportFolder),
       _alwaysAskExportPath = alwaysAskExportPath == true,
       _autoSaveEnabled = autoSaveEnabled == true,
       _enableDebugConsole = enableDebugConsole == true,
       _emojiSearchLanguage = normalizeEmojiSearchLanguage(emojiSearchLanguage),
       _exportThreads = clampExportThreads(exportThreads),
       _aiProvider = validateAiProvider(aiProvider),
       _ollamaBaseUrl = validateLoopbackUrl(ollamaBaseUrl),
       _byokRedactedPreview = normalizeRedactedPreview(byokRedactedPreview),
       _mcpEnabled = mcpEnabled == true,
       _mcpPort = validateMcpPort(mcpPort),
       _mcpTokenGeneration = mcpTokenGeneration < 1 ? 1 : mcpTokenGeneration {
    if (autoHydrate && engineService != null && dbPath != null) {
      hydrateFromSqlite(notify: false);
    }
  }

  factory StudioSettingsController.fromJson(Map<String, Object?> json) =>
      StudioSettingsController()..applyJson(json, notify: false);

  static const String kAppVersion = '0.1.0';
  static const String kAppLicense = 'Apache-2.0';
  static const String kSettingsStorageKey = 'studio.settings.v1';
  static const String kMcpLoopbackHost = '127.0.0.1';
  static const int kDefaultMcpPort = 47821;
  static const String kDefaultOllamaUrl = 'http://127.0.0.1:11434';
  static const String kDefaultExportFolder = 'CapStudioExports';
  static const List<String> whisperModelTiers = <String>[
    'tiny',
    'base',
    'small',
    'hinglish-tiny',
  ];
  static const List<String> aiProviders = <String>['ollama', 'openrouter'];

  final CapStudioEngineService? engineService;
  final String? dbPath;
  String? _lastPersistenceError;

  String _localeCode;
  StudioPaletteId _paletteId;
  bool _reduceTransparency;
  bool _onboardingCompleted;
  String _whisperModel;
  int _whisperThreads;
  bool _useVad;
  String _defaultExportFolder;
  bool _alwaysAskExportPath;
  bool _autoSaveEnabled;
  bool _enableDebugConsole;
  final bool? debugModeOverride;
  String _emojiSearchLanguage;
  int _exportThreads;
  String _aiProvider;
  String _ollamaBaseUrl;
  String _byokRedactedPreview;
  bool _mcpEnabled;
  int _mcpPort;
  int _mcpTokenGeneration;

  bool get isSqliteBacked =>
      engineService != null &&
      engineService!.isNativeLoaded &&
      isSafeDbPath(dbPath);
  String? get lastPersistenceError => _lastPersistenceError;

  String get localeCode => _localeCode;
  StudioPaletteId get paletteId => _paletteId;
  bool get reduceTransparency => _reduceTransparency;
  bool get onboardingCompleted => _onboardingCompleted;
  String get whisperModel => _whisperModel;
  int get whisperThreads => _whisperThreads;
  bool get useVad => _useVad;
  String get defaultExportFolder => _defaultExportFolder;
  bool get alwaysAskExportPath => _alwaysAskExportPath;
  bool get autoSaveEnabled => _autoSaveEnabled;
  bool get isDebugConsoleLocked => debugModeOverride ?? kDebugMode;
  bool get enableDebugConsole => _enableDebugConsole;
  bool get debugConsoleVisible => isDebugConsoleLocked || _enableDebugConsole;
  String get emojiSearchLanguage => _emojiSearchLanguage;
  int get exportThreads => _exportThreads;
  String get aiProvider => _aiProvider;
  String get ollamaBaseUrl => _ollamaBaseUrl;
  String get byokRedactedPreview => _byokRedactedPreview;
  bool get hasByokKey => _byokRedactedPreview.isNotEmpty;
  bool get mcpEnabled => _mcpEnabled;
  String get mcpHost => kMcpLoopbackHost;
  int get mcpPort => _mcpPort;
  int get mcpTokenGeneration => _mcpTokenGeneration;
  CapStudioL10n get l10n => CapStudioL10n(_localeCode);
  StudioPalette get palette => StudioPalettes.byId(_paletteId);
  String get mcpEndpointUrl => 'http://$kMcpLoopbackHost:$_mcpPort/mcp';
  String get mcpRedactedToken => redactSecret(mcpToken);

  String? _cachedMcpToken;

  static String _generateSecureMcpToken(int generation) {
    final Random rng = Random.secure();
    final StringBuffer hex = StringBuffer();
    for (int i = 0; i < 32; i++) {
      hex.write(rng.nextInt(256).toRadixString(16).padLeft(2, '0'));
    }
    return 'cap_mcp_g${generation}_${hex.toString()}';
  }

  String get mcpToken => _cachedMcpToken ??= _generateSecureMcpToken(_mcpTokenGeneration);

  static bool isSafeDbPath(String? rawPath) {
    if (rawPath == null) return false;
    final String p = rawPath.trim();
    if (p.isEmpty || p == ':memory:') return false;
    if (p.toLowerCase().startsWith('file:')) return false;
    if (p.contains('..') || p.toLowerCase().contains('%2e') || p.contains('\x00')) return false;
    return true;
  }

  static int clampWhisperThreads(int threads) => threads.clamp(1, 16);
  static int clampExportThreads(int threads) => threads.clamp(0, 32);
  static String normalizeEmojiSearchLanguage(String raw) {
    final String c = raw.trim().toLowerCase();
    return c.isEmpty ? 'auto' : c;
  }

  static String validateWhisperModel(String model) {
    final String c = model.trim().toLowerCase();
    return whisperModelTiers.contains(c) ? c : 'base';
  }

  static String validateAiProvider(String provider) {
    final String c = provider.trim().toLowerCase();
    return aiProviders.contains(c) ? c : 'ollama';
  }

  static int validateMcpPort(int port) =>
      (port >= 1024 && port <= 65535) ? port : kDefaultMcpPort;

  static bool isLoopbackHost(String host) {
    final String c = host.trim().toLowerCase();
    return c == '127.0.0.1' || c == 'localhost';
  }

  static String validateLoopbackUrl(String rawUrl) {
    final Uri? u = Uri.tryParse(rawUrl.trim());
    if (u == null || (u.scheme != 'http' && u.scheme != 'https') || !isLoopbackHost(u.host)) {
      return kDefaultOllamaUrl;
    }
    final int port = u.hasPort ? u.port : 11434;
    if (port < 1 || port > 65535) return kDefaultOllamaUrl;
    return '${u.scheme}://$kMcpLoopbackHost:$port';
  }

  static String sanitizeExportFolder(String rawFolder) {
    final String c = rawFolder.replaceAll(RegExp(r'[\x00-\x1F\x7F]'), '').trim();
    final String lower = c.toLowerCase();
    if (c.isEmpty ||
        c.contains('..') ||
        lower.contains('%2e') ||
        c.startsWith('/') ||
        c.startsWith(r'\') ||
        RegExp(r'^[a-zA-Z]:').hasMatch(c) ||
        c.contains('://')) {
      return kDefaultExportFolder;
    }
    return c;
  }

  static String redactSecret(String rawSecret) {
    final String c = rawSecret.trim();
    if (c.isEmpty) return '';
    if (c.length < 16) return '****';
    return '****${c.substring(c.length - 4)}';
  }

  static String normalizeRedactedPreview(String raw) {
    final String c = raw.trim();
    if (c.isEmpty) return '';
    return (c.startsWith('****') && c.length <= 8) ? c : redactSecret(c);
  }

  /// Hydrates settings from the Rust SQLite WAL `app_settings` table.
  /// Returns `true` when a persisted record was found and applied.
  bool hydrateFromSqlite({bool notify = true}) {
    final CapStudioEngineService? service = engineService;
    if (service == null || !service.isNativeLoaded) {
      _lastPersistenceError = 'SQLite engine service is not initialized.';
      return false;
    }
    if (!isSafeDbPath(dbPath)) {
      _lastPersistenceError = 'Rejected unsafe SQLite database path.';
      return false;
    }
    final StorageGetSettingResult res = service.getSetting(
      dbPath: dbPath!.trim(),
      key: kSettingsStorageKey,
    );
    if (!res.ok) {
      _lastPersistenceError =
          res.error ?? 'Failed to read settings from SQLite WAL.';
      return false;
    }
    if (!res.found || res.valueJson == null || res.valueJson!.trim().isEmpty) {
      _lastPersistenceError = null;
      return false;
    }
    try {
      final Object? decoded = jsonDecode(res.valueJson!);
      if (decoded is! Map<Object?, Object?>) {
        _lastPersistenceError = 'Corrupt settings JSON payload in SQLite WAL.';
        return false;
      }
      final Map<String, Object?> normalized = <String, Object?>{};
      for (final MapEntry<Object?, Object?> entry in decoded.entries) {
        if (entry.key is String) {
          normalized[entry.key! as String] = entry.value;
        }
      }
      applyJson(normalized, notify: notify, persist: false);
      _lastPersistenceError = null;
      return true;
    } catch (_) {
      _lastPersistenceError = 'Malformed settings JSON payload in SQLite WAL.';
      return false;
    }
  }

  /// Persists the current sanitized settings snapshot into Rust SQLite WAL.
  bool persistToSqlite() {
    final CapStudioEngineService? service = engineService;
    if (service == null || !service.isNativeLoaded) {
      _lastPersistenceError = 'SQLite engine service is not initialized.';
      return false;
    }
    if (!isSafeDbPath(dbPath)) {
      _lastPersistenceError = 'Rejected unsafe SQLite database path.';
      return false;
    }
    final StorageSetSettingResult res = service.setSetting(
      dbPath: dbPath!.trim(),
      key: kSettingsStorageKey,
      valueJson: jsonEncode(toJson()),
    );
    if (!res.ok) {
      _lastPersistenceError =
          res.error ?? 'Failed to persist settings to SQLite WAL.';
      return false;
    }
    _lastPersistenceError = null;
    return true;
  }

  void _update<T>(T current, T next, void Function(T) assign) {
    if (current == next) return;
    assign(next);
    if (isSqliteBacked) {
      persistToSqlite();
    }
    notifyListeners();
  }

  void setLocaleCode(String code) => _update(_localeCode, CapStudioL10n.normalizeLocale(code), (String v) => _localeCode = v);
  void setPaletteId(StudioPaletteId id) => _update(_paletteId, id, (StudioPaletteId v) => _paletteId = v);
  void setReduceTransparency(bool value) => _update(_reduceTransparency, value, (bool v) => _reduceTransparency = v);
  void setOnboardingCompleted(bool value) => _update(_onboardingCompleted, value, (bool v) => _onboardingCompleted = v);
  void setWhisperModel(String model) => _update(_whisperModel, validateWhisperModel(model), (String v) => _whisperModel = v);
  void setWhisperThreads(int threads) => _update(_whisperThreads, clampWhisperThreads(threads), (int v) => _whisperThreads = v);
  void setUseVad(bool value) => _update(_useVad, value, (bool v) => _useVad = v);
  void setDefaultExportFolder(String folder) => _update(_defaultExportFolder, sanitizeExportFolder(folder), (String v) => _defaultExportFolder = v);
  void setAlwaysAskExportPath(bool value) => _update(_alwaysAskExportPath, value, (bool v) => _alwaysAskExportPath = v);
  void setAutoSaveEnabled(bool value) => _update(_autoSaveEnabled, value, (bool v) => _autoSaveEnabled = v);
  void setEnableDebugConsole(bool value) {
    if (isDebugConsoleLocked) return;
    _update(_enableDebugConsole, value, (bool v) => _enableDebugConsole = v);
  }
  void setEmojiSearchLanguage(String code) => _update(_emojiSearchLanguage, normalizeEmojiSearchLanguage(code), (String v) => _emojiSearchLanguage = v);
  void setExportThreads(int threads) => _update(_exportThreads, clampExportThreads(threads), (int v) => _exportThreads = v);
  void setAiProvider(String provider) => _update(_aiProvider, validateAiProvider(provider), (String v) => _aiProvider = v);
  void setOllamaBaseUrl(String rawUrl) => _update(_ollamaBaseUrl, validateLoopbackUrl(rawUrl), (String v) => _ollamaBaseUrl = v);
  void setByokSecret(String rawSecret) => _update(_byokRedactedPreview, redactSecret(rawSecret), (String v) => _byokRedactedPreview = v);
  void clearKeys() => _update(_byokRedactedPreview, '', (String v) => _byokRedactedPreview = v);
  void setMcpEnabled(bool value) => _update(_mcpEnabled, value, (bool v) => _mcpEnabled = v);
  void setMcpPort(int port) => _update(_mcpPort, validateMcpPort(port), (int v) => _mcpPort = v);

  void rotateMcpToken() {
    _mcpTokenGeneration += 1;
    _cachedMcpToken = _generateSecureMcpToken(_mcpTokenGeneration);
    if (isSqliteBacked) {
      persistToSqlite();
    }
    notifyListeners();
  }

  String mcpClientSnippet(McpClientTarget target, {bool redacted = false}) {
    final String tokenValue = redacted ? mcpRedactedToken : mcpToken;
    final Map<String, String> headers = <String, String>{'Authorization': 'Bearer $tokenValue'};
    final Map<String, Object?> entry = target == McpClientTarget.windsurf
        ? <String, Object?>{'serverUrl': mcpEndpointUrl, 'headers': headers}
        : <String, Object?>{'transport': 'streamable-http', 'url': mcpEndpointUrl, 'headers': headers};
    return const JsonEncoder.withIndent('  ').convert(<String, Object?>{
      'mcpServers': <String, Object?>{'capstudio-local': entry},
    });
  }

  Map<String, Object?> toJson() => <String, Object?>{
    'localeCode': _localeCode,
    'paletteId': _paletteId.name,
    'reduceTransparency': _reduceTransparency,
    'onboardingCompleted': _onboardingCompleted,
    'whisperModel': _whisperModel,
    'whisperThreads': _whisperThreads,
    'useVad': _useVad,
    'defaultExportFolder': _defaultExportFolder,
    'alwaysAskExportPath': _alwaysAskExportPath,
    'autoSaveEnabled': _autoSaveEnabled,
    'enableDebugConsole': _enableDebugConsole,
    'emojiSearchLanguage': _emojiSearchLanguage,
    'exportThreads': _exportThreads,
    'aiProvider': _aiProvider,
    'ollamaBaseUrl': _ollamaBaseUrl,
    'byokRedactedPreview': _byokRedactedPreview,
    'mcpEnabled': _mcpEnabled,
    'mcpHost': kMcpLoopbackHost,
    'mcpPort': _mcpPort,
    'mcpTokenGeneration': _mcpTokenGeneration,
  };

  void applyJson(
    Map<String, Object?> json, {
    bool notify = true,
    bool persist = false,
  }) {
    _localeCode = CapStudioL10n.normalizeLocale(json['localeCode'] is String ? json['localeCode']! as String : 'en');
    _paletteId = _parsePaletteId(json['paletteId']);
    _reduceTransparency = json['reduceTransparency'] is bool ? json['reduceTransparency']! as bool : false;
    _onboardingCompleted = json['onboardingCompleted'] is bool ? json['onboardingCompleted']! as bool : false;
    _whisperModel = validateWhisperModel(json['whisperModel'] is String ? json['whisperModel']! as String : 'base');
    _whisperThreads = json['whisperThreads'] is int ? clampWhisperThreads(json['whisperThreads']! as int) : 4;
    _useVad = json['useVad'] is bool ? json['useVad']! as bool : true;
    _defaultExportFolder = sanitizeExportFolder(json['defaultExportFolder'] is String ? json['defaultExportFolder']! as String : kDefaultExportFolder);
    _alwaysAskExportPath = json['alwaysAskExportPath'] is bool ? json['alwaysAskExportPath']! as bool : false;
    _autoSaveEnabled = json['autoSaveEnabled'] is bool ? json['autoSaveEnabled']! as bool : true;
    _enableDebugConsole = json['enableDebugConsole'] is bool ? json['enableDebugConsole']! as bool : false;
    _emojiSearchLanguage = normalizeEmojiSearchLanguage(json['emojiSearchLanguage'] is String ? json['emojiSearchLanguage']! as String : 'auto');
    _exportThreads = json['exportThreads'] is int ? clampExportThreads(json['exportThreads']! as int) : 0;
    _aiProvider = validateAiProvider(json['aiProvider'] is String ? json['aiProvider']! as String : 'ollama');
    _ollamaBaseUrl = validateLoopbackUrl(json['ollamaBaseUrl'] is String ? json['ollamaBaseUrl']! as String : kDefaultOllamaUrl);
    _byokRedactedPreview = normalizeRedactedPreview(json['byokRedactedPreview'] is String ? json['byokRedactedPreview']! as String : '');
    final Object? rawHost = json['mcpHost'];
    final bool hostValid = rawHost == null || (rawHost is String && isLoopbackHost(rawHost));
    _mcpEnabled = hostValid && (json['mcpEnabled'] is bool ? json['mcpEnabled']! as bool : false);
    _mcpPort = json['mcpPort'] is int ? validateMcpPort(json['mcpPort']! as int) : kDefaultMcpPort;
    final Object? rawGen = json['mcpTokenGeneration'];
    final int nextGen = rawGen is int && rawGen >= 1 ? rawGen : 1;
    if (nextGen != _mcpTokenGeneration) {
      _mcpTokenGeneration = nextGen;
      _cachedMcpToken = null;
    }
    if (persist && isSqliteBacked) {
      persistToSqlite();
    }
    if (notify) notifyListeners();
  }

  static StudioPaletteId _parsePaletteId(Object? raw) {
    if (raw is String) {
      for (final StudioPaletteId id in StudioPaletteId.values) {
        if (id.name == raw) return id;
      }
    }
    return StudioPaletteId.obsidianPro;
  }

  @override
  String toString() =>
      'StudioSettingsController(locale=$_localeCode, palette=${_paletteId.name}, '
      'whisper=$_whisperModel@$_whisperThreads, mcp=$_mcpEnabled@$kMcpLoopbackHost:$_mcpPort, '
      'sqlite=$isSqliteBacked)';
}
