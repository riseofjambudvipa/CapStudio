// GNU General Public License v3.0 (GPL-3.0-only)
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'package:flutter/material.dart';
import 'package:shared_preferences/shared_preferences.dart';
import '../logger/logger_service.dart';

/// Preset theme styling definition for Hook Title banners.
class HookTitleTheme {
  final String id;
  final String name;
  final Color textColor;
  final Color backgroundColor;
  final Color? accentColor;
  final bool hasGlow;
  final bool hasBorder;
  final String fontFamily;

  const HookTitleTheme({
    required this.id,
    required this.name,
    required this.textColor,
    required this.backgroundColor,
    this.accentColor,
    this.hasGlow = false,
    this.hasBorder = false,
    this.fontFamily = 'Outfit',
  });
}

/// Catalog of viral creator Hook Title themes matching high-converting short-form styles.
const List<HookTitleTheme> kHookTitleThemes = [
  HookTitleTheme(id: 'tiktok', name: 'Tiktok', textColor: Colors.black, backgroundColor: Colors.white, fontFamily: 'Outfit'),
  HookTitleTheme(id: 'pierre', name: 'Pierre', textColor: Colors.white, backgroundColor: Color(0xFF1E293B), fontFamily: 'Montserrat'),
  HookTitleTheme(id: 'neo', name: 'NEO', textColor: Color(0xFFFDE047), backgroundColor: Color(0xFF0F172A), hasGlow: true, fontFamily: 'Outfit'),
  HookTitleTheme(id: 'sam', name: 'Sam', textColor: Colors.white, backgroundColor: Colors.black, accentColor: Color(0xFF22C55E), hasBorder: true, fontFamily: 'Outfit'),
  HookTitleTheme(id: 'molly', name: 'MOLLY', textColor: Colors.black, backgroundColor: Color(0xFF4ADE80), fontFamily: 'Bebas Neue'),
  HookTitleTheme(id: 'tina', name: 'TINA', textColor: Colors.white, backgroundColor: Color(0xFF334155), fontFamily: 'Outfit'),
  HookTitleTheme(id: 'steph', name: 'STEPH', textColor: Colors.white, backgroundColor: Color(0xFF15803D), fontFamily: 'Montserrat'),
  HookTitleTheme(id: 'kevin', name: 'KEVIN', textColor: Colors.black, backgroundColor: Color(0xFFFACC15), fontFamily: 'Bebas Neue'),
  HookTitleTheme(id: 'kelly', name: 'Kelly', textColor: Colors.white, backgroundColor: Color(0xFF475569), fontFamily: 'Outfit'),
  HookTitleTheme(id: 'mark', name: 'Mark', textColor: Colors.white, backgroundColor: Color(0xFF18181B), fontFamily: 'Montserrat'),
  HookTitleTheme(id: 'logan', name: 'LOGAN', textColor: Colors.white, backgroundColor: Color(0xFF27272A), fontFamily: 'Bebas Neue'),
  HookTitleTheme(id: 'enrico', name: 'ENRICO', textColor: Colors.white, backgroundColor: Color(0xFF3F3F46), fontFamily: 'Outfit'),
  HookTitleTheme(id: 'mike', name: 'MIKE', textColor: Colors.white, backgroundColor: Color(0xFF1C1917), fontFamily: 'Bebas Neue'),
  HookTitleTheme(id: 'devin', name: 'DEVIN', textColor: Colors.white, backgroundColor: Color(0xFF292524), fontFamily: 'Montserrat'),
  HookTitleTheme(id: 'bold_impact', name: 'BOLD IMPACT', textColor: Color(0xFFFACC15), backgroundColor: Colors.black, hasBorder: true, fontFamily: 'Bebas Neue'),
  HookTitleTheme(id: 'masi', name: 'Masi', textColor: Colors.white, backgroundColor: Color(0xFF166534), fontFamily: 'Outfit'),
  HookTitleTheme(id: 'ali', name: 'Ali', textColor: Colors.black, backgroundColor: Colors.white, fontFamily: 'Montserrat'),
];

/// Configuration state for the video's opening Hook Title banner.
@immutable
class HookTitleConfig {
  final String text;
  final String themeId;
  final String fontFamily;
  final String fontWeight;
  final String fontColorHex;
  final String backgroundColorHex;
  final double sizePct; // 10% to 100%, default 30%
  final double positionYPct; // 0% to 100%, default 13%
  final double durationSeconds; // e.g. 2.0s
  final bool showForFullVideo;
  final bool enableAnimation;
  final bool isVisible;

  const HookTitleConfig({
    this.text = '',
    this.themeId = 'tiktok',
    this.fontFamily = 'Outfit',
    this.fontWeight = 'bold',
    this.fontColorHex = '#000000',
    this.backgroundColorHex = '#ffffff',
    this.sizePct = 30.0,
    this.positionYPct = 13.0,
    this.durationSeconds = 2.5,
    this.showForFullVideo = false,
    this.enableAnimation = true,
    this.isVisible = false,
  });

  bool get hasText => isVisible && text.trim().isNotEmpty;

  HookTitleConfig copyWith({
    String? text,
    String? themeId,
    String? fontFamily,
    String? fontWeight,
    String? fontColorHex,
    String? backgroundColorHex,
    double? sizePct,
    double? positionYPct,
    double? durationSeconds,
    bool? showForFullVideo,
    bool? enableAnimation,
    bool? isVisible,
  }) {
    return HookTitleConfig(
      text: text ?? this.text,
      themeId: themeId ?? this.themeId,
      fontFamily: fontFamily ?? this.fontFamily,
      fontWeight: fontWeight ?? this.fontWeight,
      fontColorHex: fontColorHex ?? this.fontColorHex,
      backgroundColorHex: backgroundColorHex ?? this.backgroundColorHex,
      sizePct: sizePct ?? this.sizePct,
      positionYPct: positionYPct ?? this.positionYPct,
      durationSeconds: durationSeconds ?? this.durationSeconds,
      showForFullVideo: showForFullVideo ?? this.showForFullVideo,
      enableAnimation: enableAnimation ?? this.enableAnimation,
      isVisible: isVisible ?? this.isVisible,
    );
  }

  Map<String, dynamic> toJson() => {
    'text': text,
    'themeId': themeId,
    'fontFamily': fontFamily,
    'fontWeight': fontWeight,
    'fontColorHex': fontColorHex,
    'backgroundColorHex': backgroundColorHex,
    'sizePct': sizePct,
    'positionYPct': positionYPct,
    'durationSeconds': durationSeconds,
    'showForFullVideo': showForFullVideo,
    'enableAnimation': enableAnimation,
    'isVisible': isVisible,
  };

  factory HookTitleConfig.fromJson(Map<String, dynamic> json) {
    final text = (json['text'] as String? ?? '').trim();
    final isVisible = (json['isVisible'] as bool? ?? false) && text.isNotEmpty;

    return HookTitleConfig(
      text: text,
      themeId: json['themeId'] as String? ?? 'tiktok',
      fontFamily: json['fontFamily'] as String? ?? 'Outfit',
      fontWeight: json['fontWeight'] as String? ?? 'bold',
      fontColorHex: json['fontColorHex'] as String? ?? '#000000',
      backgroundColorHex: json['backgroundColorHex'] as String? ?? '#ffffff',
      sizePct: (json['sizePct'] as num?)?.toDouble() ?? 30.0,
      positionYPct: (json['positionYPct'] as num?)?.toDouble() ?? 13.0,
      durationSeconds: (json['durationSeconds'] as num?)?.toDouble() ?? 2.5,
      showForFullVideo: json['showForFullVideo'] as bool? ?? false,
      enableAnimation: json['enableAnimation'] as bool? ?? true,
      isVisible: isVisible,
    );
  }
}

/// Service managing persistent preferences and presets for Hook Title banners.
class HookTitleService {
  HookTitleService._();
  static final HookTitleService instance = HookTitleService._();

  static const String _prefPrefix = 'capstudio_hook_title_';
  final Map<String, HookTitleConfig> _cache = {};

  HookTitleConfig getConfig(String projectId) {
    if (projectId.isEmpty) return const HookTitleConfig();
    return _cache[projectId] ?? const HookTitleConfig();
  }

  Future<HookTitleConfig> loadConfig(String projectId) async {
    if (projectId.isEmpty) return const HookTitleConfig();

    try {
      final prefs = await SharedPreferences.getInstance();
      final key = '$_prefPrefix$projectId';
      final raw = prefs.getString(key);
      if (raw != null && raw.isNotEmpty) {
        final dynamic decoded = jsonDecode(raw);
        if (decoded is Map) {
          final config = HookTitleConfig.fromJson(Map<String, dynamic>.from(decoded));
          _cache[projectId] = config;
          return config;
        }
      }
    } catch (e) {
      LoggerService.instance.log(
        LogLevel.warning,
        'HookTitleService',
        'Failed to load hook title config for $projectId: $e',
      );
    }

    const fallback = HookTitleConfig();
    _cache[projectId] = fallback;
    return fallback;
  }

  Future<void> saveConfig(String projectId, HookTitleConfig config) async {
    if (projectId.isEmpty) return;
    _cache[projectId] = config;

    try {
      final prefs = await SharedPreferences.getInstance();
      final key = '$_prefPrefix$projectId';
      await prefs.setString(key, jsonEncode(config.toJson()));
    } catch (e) {
      LoggerService.instance.log(
        LogLevel.warning,
        'HookTitleService',
        'Failed to save hook title config for $projectId: $e',
      );
    }
  }
}
