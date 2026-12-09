import 'dart:io';
import 'package:flutter/foundation.dart' show kIsWeb;
import 'package:flutter/services.dart';
import 'package:meta/meta.dart';
import 'package:path/path.dart' as p;
import '../logger/logger_service.dart';
import '../utils/app_dirs.dart';

class FontService {
  FontService._internal();
  static final FontService instance = FontService._internal();

  final Map<String, String> _loadedFonts = {}; // name → path
  String? _fontsDirectory;
  List<String>? _cachedAvailableFonts;

  @visibleForTesting
  void resetForTesting() {
    _loadedFonts.clear();
    _cachedAvailableFonts = null;
  }

  bool _isInitialized = false;
  bool get isInitialized => _isInitialized;

  Future<void> init() async {
    final isTesting = !kIsWeb && Platform.environment.containsKey('FLUTTER_TEST');
    if (_isInitialized && !isTesting) return;
    _isInitialized = true;
    try {
      if (kIsWeb) {
        LoggerService.instance.log(LogLevel.info, 'FontService', 'Custom Font Service successfully initialized (Web).');
        return;
      }
      // Use AppDirs.fonts → AppData\Roaming\CapStudio\fonts\
      _fontsDirectory = AppDirs.fonts;
      await Directory(_fontsDirectory!).create(recursive: true);
      await _loadExistingFonts();
      LoggerService.instance.log(LogLevel.info, 'FontService', 'Custom Font Service successfully initialized.');
    } catch (e) {
      _isInitialized = false;
      LoggerService.instance.log(LogLevel.error, 'FontService', 'Failed to initialize Custom Font Service: $e');
    }
  }

  String get fontsDirectory => _fontsDirectory ?? '';

  Future<void> _loadExistingFonts() async {
    final customDir = Directory(p.join(_fontsDirectory!, 'Custom'));
    if (!customDir.existsSync()) {
      await customDir.create(recursive: true);
    }

    final dirsToScan = [customDir, Directory(_fontsDirectory!)];
    for (final dir in dirsToScan) {
      if (!dir.existsSync()) continue;
      await for (final entity in dir.list()) {
        if (entity is File) {
          final ext = p.extension(entity.path).toLowerCase();
          if (ext == '.ttf' || ext == '.otf') {
            try {
              await _registerFont(entity.path);
            } catch (e, stackTrace) {
              LoggerService.instance.log(
                LogLevel.warning,
                'FontService',
                'Failed to load custom font file: ${entity.path}. Error: $e',
                stackTrace: stackTrace,
              );
            }
          }
        }
      }
    }
  }

  Future<String?> importFont(String sourcePath) async {
    try {
      final file = File(sourcePath);
      if (!file.existsSync()) return null;

      final extension = p.extension(sourcePath);
      final baseName = p.basenameWithoutExtension(sourcePath);
      var fileName = p.basename(sourcePath);
      
      final customDir = p.join(_fontsDirectory!, 'Custom');
      await Directory(customDir).create(recursive: true);
      var destPath = p.join(customDir, fileName);
      
      int suffix = 1;
      while (File(destPath).existsSync()) {
        fileName = '${baseName}_$suffix$extension';
        destPath = p.join(customDir, fileName);
        suffix++;
      }
      
      await file.copy(destPath);
      
      final fontName = await _registerFont(destPath);
      LoggerService.instance.log(LogLevel.action, 'FontService', 'Successfully imported and registered custom font: "$fontName".');
      return fontName;
    } catch (e) {
      LoggerService.instance.log(LogLevel.error, 'FontService', 'Failed to import custom font from path: $sourcePath, error: $e');
      return null;
    }
  }

  Future<String?> importFontBytes(Uint8List bytes, String fontName, {String? fileExtension}) async {
    try {
      if (bytes.isEmpty) return null;
      if (bytes.length > 50 * 1024 * 1024) {
        throw Exception('Font file is too large (max 50MB): ${bytes.length} bytes');
      }
      
      final safeFontName = p.basenameWithoutExtension(fontName).replaceAll(RegExp(r'[^a-zA-Z0-9_\-\s]'), '_');
      final normalizedName = normalizeFontName(safeFontName);
      
      final fontLoader = FontLoader(normalizedName);
      fontLoader.addFont(Future.value(ByteData.view(bytes.buffer, bytes.offsetInBytes, bytes.lengthInBytes)));
      await fontLoader.load();
      
      String fontPath = 'memory';
      if (!kIsWeb && _fontsDirectory != null) {
        final safeExt = (fileExtension ?? 'ttf').replaceAll(RegExp(r'[^a-zA-Z0-9]'), '');
        final fileName = '$normalizedName.$safeExt';
        final customDir = p.canonicalize(p.join(_fontsDirectory!, 'Custom'));
        await Directory(customDir).create(recursive: true);
        final destPath = p.canonicalize(p.join(customDir, fileName));
        if (!p.isWithin(customDir, destPath) && destPath != customDir) {
          throw FileSystemException('Invalid font destination path: traversal detected', destPath);
        }
        await File(destPath).writeAsBytes(bytes);
        fontPath = destPath;
      }
      
      _loadedFonts[normalizedName] = fontPath;
      _cachedAvailableFonts = null;
      
      LoggerService.instance.log(LogLevel.action, 'FontService', 'Successfully registered custom font from bytes: "$normalizedName" (Saved to: $fontPath).');
      return normalizedName;
    } catch (e) {
      LoggerService.instance.log(LogLevel.error, 'FontService', 'Failed to import custom font from bytes, error: $e');
      return null;
    }
  }

  String normalizeFontName(String filename) {
    var name = filename.replaceAll(
      RegExp(r'-(Regular|Bold|Black|Medium|ExtraBold|SemiBold|Light|Thin|Italic|BoldItalic|Condensed)', caseSensitive: false),
      '',
    );
    if (name.startsWith('NotoSans')) {
      name = name.replaceFirst('NotoSans', 'Noto Sans ');
    }
    return name;
  }

  Future<void> registerDownloadedFont(String fontPath) async {
    await _registerFont(fontPath);
  }

  void unregisterFont(String fontName) {
    _loadedFonts.remove(fontName);
    _cachedAvailableFonts = null;
  }

  /// Canonical registry of pre-bundled application and localized language typography.
  /// Serves as the single source of truth for collision prevention and font enumeration.
  static const List<String> _bundledFontNames = [
    // Built-in style templates & creative fonts
    'Montserrat', 'Anton', 'Bebas Neue', 'Poppins', 'Outfit',
    'Raleway', 'Orbitron', 'Urbanist', 'DM Serif Display',
    'Comic Neue', 'Fraunces', 'Gabarito', 'Rubik Glitch',
    'Bangers', 'Pacifico', 'Oswald', 'Righteous',
    'Caveat', 'Exo 2', 'Nunito', 'Space Grotesk',
    'Black Han Sans', 'Playfair Display', 'Dancing Script',
    'Lobster', 'Press Start 2P',
    // Bundled Language Fonts (Noto)
    'Noto Sans', 'Noto Sans Devanagari', 'Noto Sans Arabic',
    'Noto Sans Thai', 'Noto Sans Hebrew', 'Noto Sans Tamil',
    'Noto Sans Telugu', 'Noto Sans Bengali', 'Noto Sans Gujarati',
    'Noto Sans Kannada', 'Noto Sans Malayalam', 'Noto Sans Gurmukhi',
    'Noto Sans Oriya', 'Noto Sans Sinhala', 'Noto Sans Myanmar',
    'Noto Sans Khmer', 'Noto Sans Lao', 'Noto Sans Georgian',
    'Noto Sans Armenian', 'Noto Sans Ethiopic', 'Noto Nastaliq Urdu',
    // Bundled CJK translation fonts
    'Noto Sans SC', 'Noto Sans JP', 'Noto Sans KR', 'Noto Sans TC',
    // Bundled Emoji Font
    'Noto Color Emoji',
    // CapStudio Multilingual & Studio Font Families (assets/fonts/studio/)
    'MontserratBold', 'MontserratExtraBold', 'MontserratBlack900', 'IranSans',
    'Peyda', 'Pinar', 'Federa', 'Sarbaz', 'Moraba',
    'Lalezar', 'Titraj', 'Titr', 'Aviny', 'Nastaliq',
    'Yekan', 'Liana', 'Ahang', 'Anjoman', 'Colak',
    'Dana', 'Farhang', 'Gofteh', 'Hasti', 'Javan',
    'Kahroba', 'Modern', 'Pelak', 'Darya', 'Bonyad',
    'Doran', 'Almas', 'Dastnevis', 'Farkhonde', 'Gramoph',
    'Hamrah', 'Dark', 'Maha', 'Miremad', 'Pouran',
    'Maneli', 'Neirizi', 'Rokh', 'sf-arabic', 'Vazirmatn',
    'Kalameh', 'Paykan', 'Roboto', 'AguafinaScript',
    'RoughBattle', 'BrannbollFS', 'Baumans', 'IndieFlower', 'DenkOne',
    'Chewy', 'BerkshireSwash', 'Teko', 'Cinzel', 'Damion',
    'FrederickatheGreat', 'LuckiestGuy', 'OpenSans',
    'Playball', 'Sacramento', 'Ubuntu', 'Yanone-Kaffeesatz', 'Aliquam-REG',
    'Minecraftia', 'ATOMIC', 'Alice-and-the-Wicked-Monster', 'Cartoonist-Hand', 'UNICORN',
    '11S0BLTI', 'Aerovias-Brasil', 'Wolf-in-the-City-Light', 'Unrealised',
    'Upheavtt', 'Willamette', 'ABEAKRG', 'WELTRON2', 'Spacefr',
    'Yonder', 'Add-Jazz', 'Iron-Gothic-Bold-Oblique', 'Zephyreg', 'Yukari',
    'Snowstorm-Kraft', 'Backpack-Personal-Use', 'Anke-Hand', 'Black', 'CherryCreamSoda-Regular',
    'JacquesFrancois-Regular', 'AtomicAge-Regular', 'LeagueScript', 'JustMeAgainDownHere', 'BlackOpsOne-Regular',
    'Carme-Regular', 'KumarOne-Regular', 'PressStart2P-Regular', 'PoiretOne-Regular', 'Gothess-aY7rE',
    'SedgwickAveDisplay-Regular', 'Quattrocento-Bold', 'SuperGreatly-3lgKM', 'AnandaBlackPersonalUseRegular-rg9Rx', 'BalooPaaji-Regular',
    'HindGuntur-Bold', 'Trochut-Bold', 'FugazOne-Regular', 'JakartaDisplay-woJAP', 'Knewave-Regular',
    'GermaniaOne-Regular', 'TextMeOne-Regular', 'PlayfairDisplay', 'Inter', 'SpaceGrotesk',
    'CormorantGaramond', 'RobotoCondensed', 'Sora', 'Quicksand',
    'BebasNeue', 'Syne', 'BricolageGrotesque', 'BodoniModa', 'Lato',
    'DMSans', 'AbrilFatface', 'Courgette', 'ArchivoBlack',
    'Unbounded', 'WorkSans', 'LittleRickey', 'Merienda',
    'Ptolemy', 'Sevillana', 'TradingPost', 'Yulong', 'SfUiDisplay',
    'Amiri', 'BalooBhaijaan', 'DroidKufi', 'DroidNaskh', 'Elmessiri',
    'Jomhuria', 'Lateef', 'Mothanna', 'Scheherazade', 'Thabit',
    'Zekra', 'AbdolRazi', 'Adoody', 'Argo', 'Asomy',
    'Basim-Marah-Beh', 'Basim-Marah-Swash', 'Deghat', 'Enjaz', 'Foxo',
    'Galaxy', 'Gharib', 'Hazal', 'Heaven', 'Iwan',
    'Jenin', 'Khorshid', 'Kufam', 'Kufi', 'Luxury',
    'Maghrebi', 'Maharat', 'Makaron', 'Max', 'Maze',
    'Momken', 'Morabba', 'Noon', 'Pen-Kufi', 'Rownaq',
    'Soleyman', 'Tarhaal', 'Tasnim', 'Tebian', 'Trike',
    'Vlax', 'Yadavi',
  ];

  Future<String> _registerFont(String fontPath) async {
    final rawName = p.basenameWithoutExtension(fontPath);
    var fontName = normalizeFontName(rawName);
    final isBuiltIn = _bundledFontNames.contains(fontName);

    if (isBuiltIn || _loadedFonts.containsKey(fontName)) {
      fontName = rawName; // Fallback to filename with weight
      if (_loadedFonts.containsKey(fontName)) {
        int suffix = 1;
        while (_loadedFonts.containsKey('${fontName}_$suffix')) {
          suffix++;
        }
        fontName = '${fontName}_$suffix';
      }
    }
    
    final file = File(fontPath);
    if (file.existsSync()) {
      final size = await file.length();
      if (size > 50 * 1024 * 1024) {
        throw Exception('Font file is too large (max 50MB): $size bytes');
      }
    }
    
    final fontLoader = FontLoader(fontName);
    final data = await file.readAsBytes();
    fontLoader.addFont(Future.value(ByteData.view(data.buffer, data.offsetInBytes, data.lengthInBytes)));
    await fontLoader.load();
    _loadedFonts[fontName] = fontPath;
    _cachedAvailableFonts = null;
    return fontName;
  }

  /// Suggests the optimal bundled native typography for any given ISO language code.
  /// Prevents tofu / broken glyph rendering by automatically mapping Asian, Middle Eastern,
  /// and Indic scripts to their dedicated bundled Google Noto font families.
  String suggestFontForLanguage(String? languageCode) {
    if (languageCode == null || languageCode.isEmpty) return 'Montserrat';
    final code = languageCode.trim().toLowerCase().split(RegExp(r'[-_]')).first;
    final full = languageCode.trim().toLowerCase().replaceAll('_', '-');

    // Traditional vs Simplified Chinese
    if (full == 'zh-tw' || full == 'zh-hant' || full == 'zh-hk') {
      return 'Noto Sans TC';
    }
    if (code == 'zh') {
      return 'Noto Sans SC';
    }

    switch (code) {
      case 'hi': // Hindi
      case 'mr': // Marathi
      case 'ne': // Nepali
      case 'sa': // Sanskrit
        return 'Noto Sans Devanagari';
      case 'ar': // Arabic
      case 'fa': // Persian / Farsi
      case 'ps': // Pashto
        return 'Noto Sans Arabic';
      case 'ur': // Urdu
        return 'Noto Nastaliq Urdu';
      case 'ja': // Japanese
        return 'Noto Sans JP';
      case 'ko': // Korean
        return 'Noto Sans KR';
      case 'th': // Thai
        return 'Noto Sans Thai';
      case 'he': // Hebrew
      case 'iw':
        return 'Noto Sans Hebrew';
      case 'ta': // Tamil
        return 'Noto Sans Tamil';
      case 'te': // Telugu
        return 'Noto Sans Telugu';
      case 'bn': // Bengali
        return 'Noto Sans Bengali';
      case 'gu': // Gujarati
        return 'Noto Sans Gujarati';
      case 'kn': // Kannada
        return 'Noto Sans Kannada';
      case 'ml': // Malayalam
        return 'Noto Sans Malayalam';
      case 'pa': // Punjabi (Gurmukhi)
        return 'Noto Sans Gurmukhi';
      case 'or': // Odia
        return 'Noto Sans Oriya';
      case 'si': // Sinhala
        return 'Noto Sans Sinhala';
      case 'my': // Burmese / Myanmar
        return 'Noto Sans Myanmar';
      case 'km': // Khmer
        return 'Noto Sans Khmer';
      case 'lo': // Lao
        return 'Noto Sans Lao';
      case 'ka': // Georgian
        return 'Noto Sans Georgian';
      case 'hy': // Armenian
        return 'Noto Sans Armenian';
      case 'am': // Amharic / Ethiopic
      case 'ti': // Tigrinya
        return 'Noto Sans Ethiopic';
      default:
        return 'Montserrat';
    }
  }


  /// Loads a bundled CJK language font on demand (prevents 68MB WASM heap OOM on Web).
  Future<void> ensureLanguageFontLoaded(String familyName) async {
    if (_loadedFonts.containsKey(familyName)) return;
    final assetMap = const {
      'Noto Sans SC': 'assets/fonts/languages/NotoSansSC-Bold.ttf',
      'Noto Sans JP': 'assets/fonts/languages/NotoSansJP-Bold.ttf',
      'Noto Sans KR': 'assets/fonts/languages/NotoSansKR-Bold.ttf',
      'Noto Sans TC': 'assets/fonts/languages/NotoSansTC-Bold.ttf',
    };
    final assetPath = assetMap[familyName];
    if (assetPath == null) return;
    try {
      final data = await rootBundle.load(assetPath);
      final loader = FontLoader(familyName);
      loader.addFont(Future.value(data));
      await loader.load();
      _loadedFonts[familyName] = assetPath;
    } catch (e) {
      LoggerService.instance.debug('On-demand CJK font load skipped for $familyName: $e');
    }
  }

  List<String> get availableFonts {
    _cachedAvailableFonts ??= {
        ..._bundledFontNames,
        // User-loaded custom fonts & downloaded CJK fonts (legacy dynamic fallback)
        ..._loadedFonts.keys,
      }.toList();
    return _cachedAvailableFonts!;
  }
}
