// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'package:flutter/widgets.dart';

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
  static const Map<String, Map<String, String>> translations =
      <String, Map<String, String>>{
        'en': <String, String>{
          'app_title': 'CapStudio',
          'tools_title': 'Creator Content Tools',
          'tools_subtitle': '16 viral production utilities with offline dry-run',
          'search_hint': 'Search 16 creator tools...',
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
        },
        'hi': <String, String>{
          'app_title': 'कैपस्टूडियो',
          'tools_title': 'क्रिएटर कंटेंट टूल्स',
          'tools_subtitle': 'ऑफ़लाइन ड्राई-रन के साथ 16 वायरल क्रिएटर टूल',
          'search_hint': '16 क्रिएटर टूल खोजें...',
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
        },
        'ar': <String, String>{
          'app_title': 'كاب ستوديو',
          'tools_title': 'أدوات صناعة المحتوى',
          'tools_subtitle': '16 أداة إنتاج احترافية مع تشغيل تجريبي محلي',
          'search_hint': 'ابحث في 16 أداة محتوى...',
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
        },
        'de': <String, String>{
          'app_title': 'CapStudio',
          'tools_title': 'Creator-Content-Tools',
          'tools_subtitle': '16 virale Studio-Werkzeuge mit Offline-Testlauf',
          'search_hint': '16 Creator-Tools durchsuchen...',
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
        },
        'es': <String, String>{
          'app_title': 'CapStudio',
          'tools_title': 'Herramientas de Contenido',
          'tools_subtitle': '16 utilidades virales con simulación sin conexión',
          'search_hint': 'Buscar en 16 herramientas...',
          'category_all': 'Todas',
          'category_creation': 'Creación',
          'category_editing': 'Edición',
          'category_growth': 'Crecimiento',
          'category_distribution': 'Distribución',
          'offline_badge': 'Sin conexión',
          'hybrid_badge': 'Híbrido',
          'run_dry_run': 'Ejecutar prueba',
          'input_hint': 'Ingresa tema, ruta o guion...',
          'dry_run_ready': 'Plan de prueba listo',
          'dry_run_steps': 'Pasos de ejecución',
          'no_tools_found': 'No se encontraron herramientas.',
          'locale_label': 'Idioma',
          'palette_label': 'Paleta',
          'rtl_active': 'Diseño RTL',
          'tools_count': 'Herramientas',
        },
        'fr': <String, String>{
          'app_title': 'CapStudio',
          'tools_title': 'Outils Créateurs',
          'tools_subtitle': '16 outils viraux avec simulation hors ligne',
          'search_hint': 'Rechercher parmi 16 outils...',
          'category_all': 'Tous',
          'category_creation': 'Création',
          'category_editing': 'Montage',
          'category_growth': 'Croissance',
          'category_distribution': 'Diffusion',
          'offline_badge': 'Hors ligne',
          'hybrid_badge': 'Hybride',
          'run_dry_run': 'Lancer simulation',
          'input_hint': 'Saisissez un sujet, fichier ou script...',
          'dry_run_ready': 'Plan de simulation prêt',
          'dry_run_steps': 'Étapes d’exécution',
          'no_tools_found': 'Aucun outil trouvé.',
          'locale_label': 'Langue',
          'palette_label': 'Palette',
          'rtl_active': 'Disposition RTL',
          'tools_count': 'Outils',
        },
        'ja': <String, String>{
          'app_title': 'CapStudio',
          'tools_title': 'クリエイターツール',
          'tools_subtitle': 'オフライン検証対応の16種バイラル制作ツール',
          'search_hint': '16個のツールを検索...',
          'category_all': 'すべて',
          'category_creation': '制作',
          'category_editing': '編集',
          'category_growth': '成長',
          'category_distribution': '配信',
          'offline_badge': 'オフライン',
          'hybrid_badge': 'ハイブリッド',
          'run_dry_run': 'ドライラン実行',
          'input_hint': 'トピック、パス、台本を入力...',
          'dry_run_ready': 'ドライラン計画完了',
          'dry_run_steps': '実行ステップ',
          'no_tools_found': '一致するツールがありません。',
          'locale_label': '言語',
          'palette_label': 'パレット',
          'rtl_active': 'RTLレイアウト',
          'tools_count': 'ツール',
        },
        'ko': <String, String>{
          'app_title': 'CapStudio',
          'tools_title': '크리에이터 콘텐츠 도구',
          'tools_subtitle': '오프라인 드라이런을 지원하는 16개 바이럴 도구',
          'search_hint': '16개 크리에이터 도구 검색...',
          'category_all': '전체',
          'category_creation': '제작',
          'category_editing': '편집',
          'category_growth': '성장',
          'category_distribution': '배포',
          'offline_badge': '오프라인',
          'hybrid_badge': '하이브리드',
          'run_dry_run': '드라이런 실행',
          'input_hint': '주제, 클립 경로 또는 대본 입력...',
          'dry_run_ready': '드라이런 계획 준비됨',
          'dry_run_steps': '실행 단계',
          'no_tools_found': '일치하는 도구가 없습니다.',
          'locale_label': '언어',
          'palette_label': '팔레트',
          'rtl_active': 'RTL 레이아웃',
          'tools_count': '도구',
        },
        'pt': <String, String>{
          'app_title': 'CapStudio',
          'tools_title': 'Ferramentas de Criador',
          'tools_subtitle': '16 utilitários virais com simulação offline',
          'search_hint': 'Pesquisar 16 ferramentas...',
          'category_all': 'Todas',
          'category_creation': 'Criação',
          'category_editing': 'Edição',
          'category_growth': 'Crescimento',
          'category_distribution': 'Distribuição',
          'offline_badge': 'Offline',
          'hybrid_badge': 'Híbrido',
          'run_dry_run': 'Executar simulação',
          'input_hint': 'Digite tema, caminho ou roteiro...',
          'dry_run_ready': 'Plano de simulação pronto',
          'dry_run_steps': 'Etapas de execução',
          'no_tools_found': 'Nenhuma ferramenta encontrada.',
          'locale_label': 'Idioma',
          'palette_label': 'Paleta',
          'rtl_active': 'Layout RTL',
          'tools_count': 'Ferramentas',
        },
        'ru': <String, String>{
          'app_title': 'CapStudio',
          'tools_title': 'Инструменты автора',
          'tools_subtitle': '16 инструментов с офлайн-симуляцией запуска',
          'search_hint': 'Поиск среди 16 инструментов...',
          'category_all': 'Все',
          'category_creation': 'Создание',
          'category_editing': 'Монтаж',
          'category_growth': 'Рост',
          'category_distribution': 'Публикация',
          'offline_badge': 'Офлайн',
          'hybrid_badge': 'Гибрид',
          'run_dry_run': 'Запустить тест',
          'input_hint': 'Введите тему, путь или сценарий...',
          'dry_run_ready': 'План теста готов',
          'dry_run_steps': 'Шаги выполнения',
          'no_tools_found': 'Инструменты не найдены.',
          'locale_label': 'Язык',
          'palette_label': 'Палитра',
          'rtl_active': 'Макет RTL',
          'tools_count': 'Инструменты',
        },
        'tr': <String, String>{
          'app_title': 'CapStudio',
          'tools_title': 'İçerik Üretici Araçları',
          'tools_subtitle': 'Çevrimdışı ön izlemeli 16 viral üretim aracı',
          'search_hint': '16 araç içinde ara...',
          'category_all': 'Tümü',
          'category_creation': 'Üretim',
          'category_editing': 'Kurgu',
          'category_growth': 'Büyüme',
          'category_distribution': 'Dağıtım',
          'offline_badge': 'Çevrimdışı',
          'hybrid_badge': 'Hibrit',
          'run_dry_run': 'Ön İzleme Çalıştır',
          'input_hint': 'Konu, dosya yolu veya senaryo girin...',
          'dry_run_ready': 'Ön İzleme Planı Hazır',
          'dry_run_steps': 'Yürütme Adımları',
          'no_tools_found': 'Eşleşen araç bulunamadı.',
          'locale_label': 'Dil',
          'palette_label': 'Palet',
          'rtl_active': 'RTL Düzeni',
          'tools_count': 'Araçlar',
        },
        'zh': <String, String>{
          'app_title': 'CapStudio',
          'tools_title': '创作者内容工具箱',
          'tools_subtitle': '支持离线预演的16款爆款视频创作工具',
          'search_hint': '搜索16款创作者工具...',
          'category_all': '全部',
          'category_creation': '创作',
          'category_editing': '剪辑',
          'category_growth': '增长',
          'category_distribution': '分发',
          'offline_badge': '离线可用',
          'hybrid_badge': '混合模式',
          'run_dry_run': '运行离线预演',
          'input_hint': '输入主题、素材路径或脚本...',
          'dry_run_ready': '预演计划已就绪',
          'dry_run_steps': '执行步骤',
          'no_tools_found': '未找到匹配的工具。',
          'locale_label': '语言',
          'palette_label': '配色方案',
          'rtl_active': 'RTL 布局',
          'tools_count': '工具',
        },
      };
}
