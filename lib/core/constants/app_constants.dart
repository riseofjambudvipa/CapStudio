/// Central application metadata and canonical version configuration.
///
/// Keeps app version, build numbers, naming, and store-compliant URLs
/// synchronized across all platforms and views without drift.
class AppConstants {
  const AppConstants._();

  /// Canonical human-readable application name.
  static const String appName = 'CapStudio';

  /// Semantic version string aligned with pubspec.yaml and platform manifests.
  static const String appVersion = '1.1.0';

  /// Monotonically increasing build number for app stores.
  static const int appBuildNumber = 2;

  /// Full version string including build number.
  static const String appVersionWithBuild = '$appVersion+$appBuildNumber';

  /// One-line application tagline.
  static const String appSummary =
      '100% Offline AI Caption Studio & Video Subtitle Editor';

  /// Application description.
  static const String appDescription =
      'Professional 100% on-device, offline-first AI video caption editor '
      'and shorts clipping studio powered by local Whisper speech recognition.';

  /// Software license descriptor.
  static const String appLicense = 'GPL-3.0-only';

  /// Official source repository URL.
  static const String githubUrl = 'https://github.com/riseofjambudvipa/CapStudio';

  /// Issue tracker URL.
  static const String issuesUrl = 'https://github.com/riseofjambudvipa/CapStudio/issues';
}
