// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/widgets.dart';

import 'capstudio_l10n_m21_strings.dart';
import 'capstudio_l10n_m22_strings.dart';
import 'capstudio_l10n_m23_strings.dart';
import 'capstudio_l10n_m24_strings.dart';
import 'capstudio_l10n_m25_strings.dart';
import 'capstudio_l10n_m26_strings.dart';
import 'capstudio_l10n_m27_strings.dart';
import 'capstudio_l10n_m28_strings.dart';
import 'capstudio_l10n_m29_strings.dart';
import 'capstudio_l10n_m30_strings.dart';
import 'capstudio_l10n_m31_strings.dart';
import 'capstudio_l10n_m34_m37_strings.dart';
import 'capstudio_l10n_m38_strings.dart';
import 'capstudio_l10n_m39_strings.dart';
import 'capstudio_l10n_m40_strings.dart';
import 'capstudio_l10n_strings.dart';

/// Metadata for a supported CapStudio UI locale.
class CapStudioLocaleInfo {
  const CapStudioLocaleInfo({
    required this.code,
    required this.nativeName,
    required this.englishName,
    required this.isRtl,
  });

  final String code;
  final String nativeName;
  final String englishName;
  final bool isRtl;

  TextDirection get textDirection =>
      isRtl ? TextDirection.rtl : TextDirection.ltr;
}

/// Complete 12-language UI localization registry for CapStudio.
///
/// Enforces 100% key parity across all 12 locales (`en`, `hi`, `ar`, `de`,
/// `es`, `fr`, `ja`, `ko`, `pt`, `ru`, `tr`, `zh`), automatic RTL detection
/// for Arabic (`ar`), and deterministic fallback to English (`en`).
class CapStudioL10n {
  CapStudioL10n(String localeCode) : localeCode = normalizeLocale(localeCode);

  /// Normalized ISO 639-1 language code active on this instance.
  final String localeCode;

  /// Canonical ordered list of all 12 supported UI locales.
  static const List<String> supportedLocales = <String>[
    'en',
    'hi',
    'ar',
    'de',
    'es',
    'fr',
    'ja',
    'ko',
    'pt',
    'ru',
    'tr',
    'zh',
  ];
  /// Metadata for each supported locale.
  static const List<CapStudioLocaleInfo> localeInfos = <CapStudioLocaleInfo>[
    CapStudioLocaleInfo(
      code: 'en',
      nativeName: 'English',
      englishName: 'English',
      isRtl: false,
    ),
    CapStudioLocaleInfo(
      code: 'hi',
      nativeName: 'हिन्दी',
      englishName: 'Hindi',
      isRtl: false,
    ),
    CapStudioLocaleInfo(
      code: 'ar',
      nativeName: 'العربية',
      englishName: 'Arabic',
      isRtl: true,
    ),
    CapStudioLocaleInfo(
      code: 'de',
      nativeName: 'Deutsch',
      englishName: 'German',
      isRtl: false,
    ),
    CapStudioLocaleInfo(
      code: 'es',
      nativeName: 'Español',
      englishName: 'Spanish',
      isRtl: false,
    ),
    CapStudioLocaleInfo(
      code: 'fr',
      nativeName: 'Français',
      englishName: 'French',
      isRtl: false,
    ),
    CapStudioLocaleInfo(
      code: 'ja',
      nativeName: '日本語',
      englishName: 'Japanese',
      isRtl: false,
    ),
    CapStudioLocaleInfo(
      code: 'ko',
      nativeName: '한국어',
      englishName: 'Korean',
      isRtl: false,
    ),
    CapStudioLocaleInfo(
      code: 'pt',
      nativeName: 'Português',
      englishName: 'Portuguese',
      isRtl: false,
    ),
    CapStudioLocaleInfo(
      code: 'ru',
      nativeName: 'Русский',
      englishName: 'Russian',
      isRtl: false,
    ),
    CapStudioLocaleInfo(
      code: 'tr',
      nativeName: 'Türkçe',
      englishName: 'Turkish',
      isRtl: false,
    ),
    CapStudioLocaleInfo(
      code: 'zh',
      nativeName: '中文',
      englishName: 'Chinese',
      isRtl: false,
    ),
  ];

  static const Set<String> _rtlLanguages = <String>{'ar'};

  /// Normalizes any BCP-47 tag (e.g. `ar-SA`, `hi_IN`) to a supported locale
  /// code, falling back to `'en'` when unsupported.
  static String normalizeLocale(String rawCode) {
    final String cleaned = rawCode.trim().toLowerCase();
    if (cleaned.isEmpty) {
      return 'en';
    }
    final String base = cleaned.split(RegExp(r'[-_]')).first;
    return translations.containsKey(base) ? base : 'en';
  }

  /// Returns `true` when [code] resolves to an RTL language (`ar`).
  static bool isLocaleRtl(String code) {
    final String base = code.trim().toLowerCase().split(RegExp(r'[-_]')).first;
    return _rtlLanguages.contains(base);
  }

  /// Returns metadata for [code], falling back to English metadata.
  static CapStudioLocaleInfo infoFor(String code) {
    final String normalized = normalizeLocale(code);
    return localeInfos.firstWhere(
      (CapStudioLocaleInfo info) => info.code == normalized,
      orElse: () => localeInfos.first,
    );
  }

  /// Whether the active locale renders right-to-left (`true` for `ar`).
  bool get isRtl => isLocaleRtl(localeCode);

  /// Active [TextDirection] for wrapping UI subtrees.
  TextDirection get textDirection =>
      isRtl ? TextDirection.rtl : TextDirection.ltr;

  /// Metadata for the active locale.
  CapStudioLocaleInfo get info => infoFor(localeCode);

  /// Translates [key] in [localeCode], falling back to `'en'` and then [key].
  String t(String key) {
    final Map<String, String>? activeMap = translations[localeCode];
    final String? localized = activeMap?[key];
    if (localized != null && localized.isNotEmpty) {
      return localized;
    }
    return translations['en']?[key] ?? key;
  }

  /// Verifies 100% key parity across all 12 locale tables against `'en'`.
  static bool verifyFullKeyParity() {
    final Set<String> baseKeys = translations['en']!.keys.toSet();
    if (translations.length != supportedLocales.length) {
      return false;
    }
    for (final String code in supportedLocales) {
      final Map<String, String>? table = translations[code];
      if (table == null) {
        return false;
      }
      final Set<String> keys = table.keys.toSet();
      if (keys.length != baseKeys.length || !keys.containsAll(baseKeys)) {
        return false;
      }
      for (final String value in table.values) {
        if (value.trim().isEmpty) {
          return false;
        }
      }
    }
    return true;
  }

  /// Complete 12-language translation tables with strict 100% key parity.
  static final Map<String, Map<String, String>> translations =
      <String, Map<String, String>>{
        for (final MapEntry<String, Map<String, String>> entry
            in _baseTranslations.entries)
          entry.key: <String, String>{
            ...entry.value,
            ...?kCapStudioL10nM21Strings[entry.key],
            ...?kCapStudioL10nM22Strings[entry.key],
            ...?kCapStudioL10nM23Strings[entry.key],
          ...?kCapStudioL10nM24Strings[entry.key],
          ...?kCapStudioL10nM25Strings[entry.key],
          ...?kCapStudioL10nM26Strings[entry.key],
          ...?kCapStudioL10nM27Strings[entry.key],
          ...?kCapStudioL10nM28Strings[entry.key],
          ...?kCapStudioL10nM29Strings[entry.key],
          ...?kCapStudioL10nM30Strings[entry.key],
          ...?kCapStudioL10nM31Strings[entry.key], ...?kCapStudioL10nM34M37Strings[entry.key], ...?kCapStudioL10nM38Strings[entry.key], ...?kCapStudioL10nM39Strings[entry.key], ...?kCapStudioL10nM40Strings[entry.key],
          },
      };

  static const Map<String, Map<String, String>> _baseTranslations =
      <String, Map<String, String>>{
        'en': <String, String>{
          'app_title': 'CapStudio',
          'tools_title': 'Creator Content Tools',
          'tools_subtitle': '83 viral production utilities with offline dry-run',
          'search_hint': 'Search 83 creator tools...',
          'category_all': 'All',
          'category_creation': 'Creation',
          'category_editing': 'Editing',
          'category_growth': 'Growth',
          'category_distribution': 'Distribution',
          'offline_badge': 'Offline',
          'hybrid_badge': 'Hybrid',
          'run_dry_run': 'Run Dry-Run',
          'input_hint': 'Enter topic, clip path, or script...',
          'dry_run_ready': 'Dry-Run Plan Ready',
          'dry_run_steps': 'Execution Steps',
          'no_tools_found': 'No tools match your filter.',
          'locale_label': 'Language',
          'palette_label': 'Palette',
          'rtl_active': 'RTL Layout',
          'tools_count': 'Tools',
          'nav_studio': 'Studio',
          'nav_words': 'Words',
          'nav_export': 'Export',
          'nav_shortcuts': 'Shortcuts',
          'nav_settings': 'Settings',
          'settings_title': 'Studio Settings',
          'settings_tab_general': 'General',
          'settings_tab_transcription': 'Transcription',
          'settings_tab_ai': 'AI & Keys',
          'settings_tab_mcp': 'Local MCP',
          'settings_tab_about': 'About',
          'settings_reduce_transparency': 'Reduce Transparency',
          'settings_autosave': 'Auto-Save Projects',
          'whisper_model_label': 'Whisper Model',
          'whisper_threads_label': 'CPU Threads',
          'whisper_vad_label': 'Voice Activity Detection (VAD)',
          'export_folder_label': 'Default Export Folder',
          'export_always_ask': 'Always Ask Export Path',
          'words_search_hint': 'Filter transcript words...',
          'shortcuts_title': 'Keyboard Shortcuts',
          'ai_provider_label': 'AI Provider',
          'ai_ollama_loopback': 'Local Ollama (127.0.0.1)',
          'ai_key_masked_label': 'Saved Key Preview',
          'ai_clear_keys': 'Clear Keys',
          'mcp_enable_label': 'Enable Local MCP Server',
          'mcp_loopback_note': 'Loopback 127.0.0.1 only',
          'mcp_rotate_token': 'Rotate Token',
          'mcp_copy_snippet': 'Copy JSON',
          'about_license_badge': 'Apache-2.0',
          'about_zero_gpl_note': 'Zero-GPL clean-room compliance verified.',
        },
        'hi': <String, String>{
          'app_title': 'कैपस्टूडियो',
          'tools_title': 'क्रिएटर कंटेंट टूल्स',
          'tools_subtitle': 'ऑफ़लाइन ड्राई-रन के साथ 83 वायरल क्रिएटर टूल',
          'search_hint': '83 क्रिएटर टूल खोजें...',
          'category_all': 'सभी',
          'category_creation': 'निर्माण',
          'category_editing': 'संपादन',
          'category_growth': 'विकास',
          'category_distribution': 'वितरण',
          'offline_badge': 'ऑफ़लाइन',
          'hybrid_badge': 'हाइब्रिड',
          'run_dry_run': 'ड्राई-रन चलाएं',
          'input_hint': 'विषय, क्लिप पथ या स्क्रिप्ट दर्ज करें...',
          'dry_run_ready': 'ड्राई-रन योजना तैयार',
          'dry_run_steps': 'निष्पादन चरण',
          'no_tools_found': 'कोई टूल नहीं मिला।',
          'locale_label': 'भाषा',
          'palette_label': 'पैलेट',
          'rtl_active': 'दाएं से बाएं',
          'tools_count': 'टूल',
          'nav_studio': 'स्टूडियो',
          'nav_words': 'शब्द',
          'nav_export': 'एक्सपोर्ट',
          'nav_shortcuts': 'शॉर्टकट',
          'nav_settings': 'सेटिंग्स',
          'settings_title': 'स्टूडियो सेटिंग्स',
          'settings_tab_general': 'सामान्य',
          'settings_tab_transcription': 'ट्रांसक्रिप्शन',
          'settings_tab_ai': 'एआई और कुंजी',
          'settings_tab_mcp': 'लोकल MCP',
          'settings_tab_about': 'परिचय',
          'settings_reduce_transparency': 'पारदर्शिता कम करें',
          'settings_autosave': 'ऑटो-सेव प्रोजेक्ट',
          'whisper_model_label': 'व्हिस्पर मॉडल',
          'whisper_threads_label': 'सीपीयू थ्रेड्स',
          'whisper_vad_label': 'वॉइस डिटेक्शन (VAD)',
          'export_folder_label': 'डिफ़ॉल्ट एक्सपोर्ट फ़ोल्डर',
          'export_always_ask': 'हमेशा एक्सपोर्ट पथ पूछें',
          'words_search_hint': 'ट्रांसक्रिप्ट शब्द खोजें...',
          'shortcuts_title': 'कीबोर्ड शॉर्टकट',
          'ai_provider_label': 'एआई प्रदाता',
          'ai_ollama_loopback': 'लोकल ओलामा (127.0.0.1)',
          'ai_key_masked_label': 'मास्क की गई कुंजी',
          'ai_clear_keys': 'कुंजियाँ साफ़ करें',
          'mcp_enable_label': 'लोकल MCP सर्वर चालू करें',
          'mcp_loopback_note': 'केवल 127.0.0.1 लूपबैक',
          'mcp_rotate_token': 'टोकन बदलें',
          'mcp_copy_snippet': 'JSON कॉपी करें',
          'about_license_badge': 'Apache-2.0',
          'about_zero_gpl_note': 'Zero-GPL क्लीन-रूम अनुपालन सत्यापित।',
        },
        'ar': <String, String>{
          'app_title': 'كاب ستوديو',
          'tools_title': 'أدوات صناعة المحتوى',
          'tools_subtitle': '83 أداة إنتاج احترافية مع تشغيل تجريبي محلي',
          'search_hint': 'ابحث في 83 أداة محتوى...',
          'category_all': 'الكل',
          'category_creation': 'إنشاء',
          'category_editing': 'تحرير',
          'category_growth': 'نمو',
          'category_distribution': 'توزيع',
          'offline_badge': 'دون إنترنت',
          'hybrid_badge': 'هجين',
          'run_dry_run': 'تشغيل تجريبي',
          'input_hint': 'أدخل الموضوع أو المسار أو النص...',
          'dry_run_ready': 'خطة التشغيل جاهزة',
          'dry_run_steps': 'خطوات التنفيذ',
          'no_tools_found': 'لا توجد أدوات مطابقة.',
          'locale_label': 'اللغة',
          'palette_label': 'الألوان',
          'rtl_active': 'تخطيط RTL',
          'tools_count': 'أدوات',
          'nav_studio': 'الاستوديو',
          'nav_words': 'الكلمات',
          'nav_export': 'تصدير',
          'nav_shortcuts': 'الاختصارات',
          'nav_settings': 'الإعدادات',
          'settings_title': 'إعدادات الاستوديو',
          'settings_tab_general': 'عام',
          'settings_tab_transcription': 'التفريغ الصوتي',
          'settings_tab_ai': 'الذكاء والمفاتيح',
          'settings_tab_mcp': 'خادم MCP المحلي',
          'settings_tab_about': 'حول',
          'settings_reduce_transparency': 'تقليل الشفافية',
          'settings_autosave': 'الحفظ التلقائي',
          'whisper_model_label': 'نموذج Whisper',
          'whisper_threads_label': 'خيوط المعالج',
          'whisper_vad_label': 'كشف الصوت (VAD)',
          'export_folder_label': 'مجلد التصدير الافتراضي',
          'export_always_ask': 'اسأل دائماً عن المسار',
          'words_search_hint': 'تصفية كلمات النص...',
          'shortcuts_title': 'اختصارات لوحة المفاتيح',
          'ai_provider_label': 'مزود الذكاء الاصطناعي',
          'ai_ollama_loopback': 'أولاما محلي (127.0.0.1)',
          'ai_key_masked_label': 'معاينة المفتاح المخفي',
          'ai_clear_keys': 'مسح المفاتيح',
          'mcp_enable_label': 'تفعيل خادم MCP المحلي',
          'mcp_loopback_note': 'محلي فقط 127.0.0.1',
          'mcp_rotate_token': 'تدوير الرمز',
          'mcp_copy_snippet': 'نسخ JSON',
          'about_license_badge': 'Apache-2.0',
          'about_zero_gpl_note': 'تم التحقق من التوافق الكامل الخالي من GPL.',
        },
        'de': <String, String>{
          'app_title': 'CapStudio',
          'tools_title': 'Creator-Content-Tools',
          'tools_subtitle': '83 virale Studio-Werkzeuge mit Offline-Testlauf',
          'search_hint': '83 Creator-Tools durchsuchen...',
          'category_all': 'Alle',
          'category_creation': 'Erstellung',
          'category_editing': 'Schnitt',
          'category_growth': 'Wachstum',
          'category_distribution': 'Vertrieb',
          'offline_badge': 'Offline',
          'hybrid_badge': 'Hybrid',
          'run_dry_run': 'Testlauf starten',
          'input_hint': 'Thema, Dateipfad oder Skript eingeben...',
          'dry_run_ready': 'Testlauf-Plan bereit',
          'dry_run_steps': 'Ausführungsschritte',
          'no_tools_found': 'Keine passenden Tools gefunden.',
          'locale_label': 'Sprache',
          'palette_label': 'Palette',
          'rtl_active': 'RTL-Layout',
          'tools_count': 'Tools',
          'nav_studio': 'Studio',
          'nav_words': 'Wörter',
          'nav_export': 'Export',
          'nav_shortcuts': 'Kurzbefehle',
          'nav_settings': 'Einstellungen',
          'settings_title': 'Studio-Einstellungen',
          'settings_tab_general': 'Allgemein',
          'settings_tab_transcription': 'Transkription',
          'settings_tab_ai': 'KI & Schlüssel',
          'settings_tab_mcp': 'Lokales MCP',
          'settings_tab_about': 'Über',
          'settings_reduce_transparency': 'Transparenz reduzieren',
          'settings_autosave': 'Automatisch speichern',
          'whisper_model_label': 'Whisper-Modell',
          'whisper_threads_label': 'CPU-Threads',
          'whisper_vad_label': 'Spracherkennung (VAD)',
          'export_folder_label': 'Standard-Exportordner',
          'export_always_ask': 'Exportpfad immer fragen',
          'words_search_hint': 'Transkript-Wörter filtern...',
          'shortcuts_title': 'Tastaturkurzbefehle',
          'ai_provider_label': 'KI-Anbieter',
          'ai_ollama_loopback': 'Lokales Ollama (127.0.0.1)',
          'ai_key_masked_label': 'Maskierte Schlüsselvorschau',
          'ai_clear_keys': 'Schlüssel löschen',
          'mcp_enable_label': 'Lokalen MCP-Server aktivieren',
          'mcp_loopback_note': 'Nur Loopback 127.0.0.1',
          'mcp_rotate_token': 'Token rotieren',
          'mcp_copy_snippet': 'JSON kopieren',
          'about_license_badge': 'Apache-2.0',
          'about_zero_gpl_note': 'Zero-GPL Clean-Room-Konformität bestätigt.',
        },
        ...kCapStudioL10nExtendedStrings,
      };
}
