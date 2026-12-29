// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'package:flutter/foundation.dart';

/// Maximum entries permitted per collection in persistence payloads.
const int kMaxStoreItemsPerCollection = 100;

/// Maximum serialized JSON payload size accepted on import (256 KiB).
const int kMaxImportPayloadLength = 262144;

final RegExp _hexColorPattern = RegExp(r'^#?[0-9a-fA-F]{6}([0-9a-fA-F]{2})?$');

String _safeString(Object? value, String fallback, {int maxLen = 120}) {
  if (value is! String) return fallback;
  final String trimmed = value.trim();
  if (trimmed.isEmpty) return fallback;
  return trimmed.length > maxLen ? trimmed.substring(0, maxLen) : trimmed;
}

String _safeHexColor(Object? value, String fallback) {
  if (value is! String) return fallback;
  final String trimmed = value.trim();
  if (!_hexColorPattern.hasMatch(trimmed)) return fallback;
  return trimmed.startsWith('#') ? trimmed.toUpperCase() : '#${trimmed.toUpperCase()}';
}

double _safeDouble(Object? value, double fallback, double min, double max) {
  final double? parsed = value is num ? value.toDouble() : double.tryParse('$value');
  if (parsed == null || parsed.isNaN || parsed.isInfinite) return fallback;
  return parsed.clamp(min, max).toDouble();
}

int _safeInt(Object? value, int fallback, int min, int max) {
  final int? parsed = value is int ? value : (value is num ? value.toInt() : int.tryParse('$value'));
  return parsed == null ? fallback : parsed.clamp(min, max).toInt();
}

bool _safeBool(Object? value, bool fallback) => value is bool ? value : fallback;

/// Reusable creator brand kit definition persisted locally or exported as JSON.
@immutable
class StudioBrandKit {
  const StudioBrandKit({
    required this.id, required this.name, required this.primaryColorHex,
    required this.accentColorHex, required this.fontFamily, required this.watermarkText,
  });

  factory StudioBrandKit.fromJson(Map<String, dynamic> json) => StudioBrandKit(
        id: _safeString(json['id'], 'kit_default', maxLen: 64),
        name: _safeString(json['name'], 'Untitled Brand Kit', maxLen: 80),
        primaryColorHex: _safeHexColor(json['primaryColorHex'], '#0F172A'),
        accentColorHex: _safeHexColor(json['accentColorHex'], '#F59E0B'),
        fontFamily: _safeString(json['fontFamily'], 'Inter', maxLen: 64),
        watermarkText: _safeString(json['watermarkText'], '', maxLen: 64),
      );

  final String id, name, primaryColorHex, accentColorHex, fontFamily, watermarkText;

  Map<String, Object?> toJson() => <String, Object?>{
        'id': id, 'name': name, 'primaryColorHex': primaryColorHex,
        'accentColorHex': accentColorHex, 'fontFamily': fontFamily, 'watermarkText': watermarkText,
      };
}

/// Serializable custom caption preset aligned with studio style attributes.
@immutable
class SavedCustomCaptionStyle {
  const SavedCustomCaptionStyle({
    required this.id, required this.name, required this.fontFamily,
    required this.fontWeightIndex, required this.fontScale, required this.strokeWidth,
    required this.positionY, required this.uppercase, required this.backgroundPill,
    required this.shadowMode, required this.highlightColorHex, required this.hasSfx,
  });

  factory SavedCustomCaptionStyle.fromJson(Map<String, dynamic> json) => SavedCustomCaptionStyle(
        id: _safeString(json['id'], 'style_default', maxLen: 64),
        name: _safeString(json['name'], 'Custom Caption', maxLen: 80),
        fontFamily: _safeString(json['fontFamily'], 'Inter', maxLen: 64),
        fontWeightIndex: _safeInt(json['fontWeightIndex'], 7, 0, 8),
        fontScale: _safeDouble(json['fontScale'], 1.0, 0.5, 3.0),
        strokeWidth: _safeDouble(json['strokeWidth'], 2.5, 0.0, 12.0),
        positionY: _safeDouble(json['positionY'], 0.8, 0.0, 1.0),
        uppercase: _safeBool(json['uppercase'], true),
        backgroundPill: _safeBool(json['backgroundPill'], false),
        shadowMode: _safeString(json['shadowMode'], 'soft', maxLen: 32),
        highlightColorHex: _safeHexColor(json['highlightColorHex'], '#FACC15'),
        hasSfx: _safeBool(json['hasSfx'], false),
      );

  final String id, name, fontFamily, shadowMode, highlightColorHex;
  final int fontWeightIndex;
  final double fontScale, strokeWidth, positionY;
  final bool uppercase, backgroundPill, hasSfx;

  Map<String, Object?> toJson() => <String, Object?>{
        'id': id, 'name': name, 'fontFamily': fontFamily,
        'fontWeightIndex': fontWeightIndex, 'fontScale': fontScale,
        'strokeWidth': strokeWidth, 'positionY': positionY,
        'uppercase': uppercase, 'backgroundPill': backgroundPill,
        'shadowMode': shadowMode, 'highlightColorHex': highlightColorHex, 'hasSfx': hasSfx,
      };
}

/// Web/Wasm-safe in-memory store for creator brand kits and caption styles.
class CaptionBrandKitStore extends ChangeNotifier {
  CaptionBrandKitStore()
      : _brandKits = List<StudioBrandKit>.of(_defaultBrandKits),
        _customStyles = <SavedCustomCaptionStyle>[];

  static const int _schemaVersion = 1;
  static const List<StudioBrandKit> _defaultBrandKits = <StudioBrandKit>[
    StudioBrandKit(
      id: 'obsidian_creator', name: 'Obsidian Creator', primaryColorHex: '#0D1117',
      accentColorHex: '#FACC15', fontFamily: 'Inter', watermarkText: '@creator',
    ),
    StudioBrandKit(
      id: 'midnight_podcast', name: 'Midnight Podcast', primaryColorHex: '#0F172A',
      accentColorHex: '#38BDF8', fontFamily: 'DM Sans', watermarkText: 'Midnight Podcast',
    ),
  ];

  List<StudioBrandKit> _brandKits;
  List<SavedCustomCaptionStyle> _customStyles;

  List<StudioBrandKit> get brandKits => List<StudioBrandKit>.unmodifiable(_brandKits);
  List<SavedCustomCaptionStyle> get customStyles => List<SavedCustomCaptionStyle>.unmodifiable(_customStyles);

  bool saveBrandKit(StudioBrandKit kit) {
    final int idx = _brandKits.indexWhere((StudioBrandKit e) => e.id == kit.id);
    if (idx >= 0) {
      _brandKits[idx] = kit;
    } else if (_brandKits.length >= kMaxStoreItemsPerCollection) {
      return false;
    } else {
      _brandKits.add(kit);
    }
    notifyListeners();
    return true;
  }

  bool deleteBrandKit(String id) {
    final int before = _brandKits.length;
    _brandKits.removeWhere((StudioBrandKit e) => e.id == id);
    if (_brandKits.length == before) return false;
    notifyListeners();
    return true;
  }

  bool saveCustomStyle(SavedCustomCaptionStyle style) {
    final int idx = _customStyles.indexWhere((SavedCustomCaptionStyle e) => e.id == style.id);
    if (idx >= 0) {
      _customStyles[idx] = style;
    } else if (_customStyles.length >= kMaxStoreItemsPerCollection) {
      return false;
    } else {
      _customStyles.add(style);
    }
    notifyListeners();
    return true;
  }

  bool deleteCustomStyle(String id) {
    final int before = _customStyles.length;
    _customStyles.removeWhere((SavedCustomCaptionStyle e) => e.id == id);
    if (_customStyles.length == before) return false;
    notifyListeners();
    return true;
  }

  String exportJson() => jsonEncode(<String, Object?>{
        'schemaVersion': _schemaVersion,
        'brandKits': _brandKits.map((StudioBrandKit e) => e.toJson()).toList(),
        'customStyles': _customStyles.map((SavedCustomCaptionStyle e) => e.toJson()).toList(),
      });

  /// Strictly bounded, fail-closed import. Leaves existing state untouched on error.
  bool importJson(String raw) {
    if (raw.isEmpty || raw.length > kMaxImportPayloadLength) return false;
    final Object? decoded;
    try {
      decoded = jsonDecode(raw);
    } on FormatException {
      return false;
    }
    if (decoded is! Map<String, dynamic>) return false;
    final Object? rawKits = decoded['brandKits'];
    final Object? rawStyles = decoded['customStyles'];
    if (rawKits is! List<dynamic> || rawStyles is! List<dynamic>) return false;
    if (rawKits.length > kMaxStoreItemsPerCollection || rawStyles.length > kMaxStoreItemsPerCollection) return false;
    final List<StudioBrandKit> parsedKits = <StudioBrandKit>[];
    for (final Object? entry in rawKits) {
      if (entry is! Map<String, dynamic>) return false;
      parsedKits.add(StudioBrandKit.fromJson(entry));
    }
    final List<SavedCustomCaptionStyle> parsedStyles = <SavedCustomCaptionStyle>[];
    for (final Object? entry in rawStyles) {
      if (entry is! Map<String, dynamic>) return false;
      parsedStyles.add(SavedCustomCaptionStyle.fromJson(entry));
    }
    _brandKits = parsedKits;
    _customStyles = parsedStyles;
    notifyListeners();
    return true;
  }
}
