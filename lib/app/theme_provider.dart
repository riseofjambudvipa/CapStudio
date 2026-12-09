import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'theme.dart';
import '../core/logger/logger_service.dart';
import '../core/settings/settings_service.dart';

class ThemeNotifier extends StateNotifier<AppThemeData> {
  ThemeNotifier() : super(AppThemeData.getTheme(ThemeType.obsidianAmber)) {
    String storedPalette = 'obsidianAmber';
    bool storedIsDark = true;
    try {
      storedIsDark = SettingsService.instance.isDarkMode;
      storedPalette = SettingsService.instance.appThemePalette;
    } catch (e) {
      LoggerService.instance.debug('ThemeNotifier: SettingsService not yet ready during early boot: $e');
    }

    final palette = ThemePalette.values.firstWhere(
      (e) => e.name == storedPalette,
      orElse: () => ThemePalette.obsidianAmber,
    );
    final themeData = AppThemeData.getThemeFor(
      palette: palette,
      isDark: storedIsDark,
    );
    state = themeData;
    AppTheme.update(themeData);
  }

  void setTheme(ThemeType type) {
    if (type == ThemeType.cleanLight) {
      setDualTheme(palette: ThemePalette.obsidianAmber, isDark: false);
      return;
    }
    setDualTheme(palette: type.palette, isDark: true);
  }

  void setPalette(ThemePalette palette) {
    setDualTheme(palette: palette, isDark: state.isDark);
  }

  void setDarkMode(bool isDark) {
    setDualTheme(palette: state.activePalette, isDark: isDark);
  }

  void toggleBrightness() {
    setDualTheme(palette: state.activePalette, isDark: !state.isDark);
  }

  void setDualTheme({required ThemePalette palette, required bool isDark}) {
    final themeData = AppThemeData.getThemeFor(palette: palette, isDark: isDark);
    state = themeData;
    AppTheme.update(themeData);

    if (SettingsService.instance.isInitialized) {
      try {
        SettingsService.instance.setDarkMode(isDark).catchError((Object e) {
          LoggerService.instance.debug('ThemeNotifier: Could not persist darkMode: $e');
        });
        SettingsService.instance.setAppThemePalette(palette.name).catchError((Object e) {
          LoggerService.instance.debug('ThemeNotifier: Could not persist palette: $e');
        });
        SettingsService.instance.setAppTheme(
          isDark ? palette.name : 'cleanLight',
        ).catchError((Object e) {
          LoggerService.instance.debug('ThemeNotifier: Could not persist appTheme: $e');
        });
      } catch (e) {
        LoggerService.instance.debug('ThemeNotifier: Could not persist theme setting: $e');
      }
    }
  }
}

final themeProvider = StateNotifierProvider<ThemeNotifier, AppThemeData>((ref) {
  return ThemeNotifier();
});
