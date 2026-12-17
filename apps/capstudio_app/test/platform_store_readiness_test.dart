// SPDX-License-Identifier: Apache-2.0
import 'dart:convert';
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';

String _readAppFile(String relativePath) {
  final file = File(relativePath);
  expect(
    file.existsSync(),
    isTrue,
    reason: 'Missing 6-platform runner/store asset: $relativePath',
  );
  return file.readAsStringSync();
}

void main() {
  group('6-Platform Native Runners & Store Readiness', () {
    test('Android manifest & Gradle enforce Scoped Storage, API 36, and 16 KB ELF alignment', () {
      final manifest = _readAppFile('android/app/src/main/AndroidManifest.xml');
      expect(manifest, contains('android:label="CapStudio"'));
      expect(manifest, contains('android:enableOnBackInvokedCallback="true"'));
      expect(manifest, contains('android:requestLegacyExternalStorage="false"'));
      expect(manifest, contains('android.permission.READ_MEDIA_VIDEO'));
      expect(manifest, contains('android.permission.READ_MEDIA_IMAGES'));
      expect(manifest, contains('android.permission.READ_MEDIA_AUDIO'));
      expect(manifest, contains('android.permission.READ_MEDIA_VISUAL_USER_SELECTED'));

      final gradle = _readAppFile('android/app/build.gradle.kts');
      expect(gradle, contains('compileSdk = 36'));
      expect(gradle, contains('targetSdk = 36'));
      expect(gradle, contains('minSdk = 26'));
      expect(gradle, contains('useLegacyPackaging = false'));
      expect(gradle, contains('"arm64-v8a"'));
      expect(gradle, contains('create("release")'));
      expect(gradle, contains('CAPSTUDIO_KEYSTORE_PATH'));
      expect(gradle, contains('CAPSTUDIO_KEYSTORE_PASSWORD'));
      expect(gradle, contains('CAPSTUDIO_KEY_ALIAS'));
      expect(gradle, contains('CAPSTUDIO_KEY_PASSWORD'));
      expect(gradle, contains('signingConfigs.getByName("release")'));
      expect(gradle, isNot(contains('TODO')));
    });

    test('iOS Runner configures PhotoKit usage descriptions and PrivacyInfo.xcprivacy', () {
      final plist = _readAppFile('ios/Runner/Info.plist');
      expect(plist, contains('<string>CapStudio</string>'));
      expect(plist, contains('NSPhotoLibraryUsageDescription'));
      expect(plist, contains('NSPhotoLibraryAddUsageDescription'));
      expect(plist, contains('NSMicrophoneUsageDescription'));
      expect(plist, contains('ITSAppUsesNonExemptEncryption'));

      final privacy = _readAppFile('ios/Runner/PrivacyInfo.xcprivacy');
      expect(privacy, contains('<key>NSPrivacyTracking</key>'));
      expect(privacy, contains('<false/>'));
      expect(privacy, contains('NSPrivacyAccessedAPICategoryFileTimestamp'));
      expect(privacy, contains('C617.1'));
      expect(privacy, contains('E174.1'));
      expect(privacy, contains('CA92.1'));

      final pbx = _readAppFile('ios/Runner.xcodeproj/project.pbxproj');
      expect(pbx, contains('PrivacyInfo.xcprivacy in Resources'));
      expect(pbx, contains('PRODUCT_BUNDLE_IDENTIFIER = org.capstudio.capstudio;'));
      expect(pbx, isNot(contains('org.capstudio.capstudioApp')));
    });

    test('macOS Runner configures PhotoKit, PrivacyInfo, sandbox entitlements, and DMG config', () {
      final plist = _readAppFile('macos/Runner/Info.plist');
      expect(plist, contains('public.app-category.video'));
      expect(plist, contains('NSPhotoLibraryUsageDescription'));
      expect(plist, contains('NSPhotoLibraryAddUsageDescription'));

      final privacy = _readAppFile('macos/Runner/PrivacyInfo.xcprivacy');
      expect(privacy, contains('<key>NSPrivacyTracking</key>'));
      expect(privacy, contains('NSPrivacyAccessedAPICategoryDiskSpace'));

      final pbx = _readAppFile('macos/Runner.xcodeproj/project.pbxproj');
      expect(pbx, contains('PrivacyInfo.xcprivacy in Resources'));

      final entitlements = _readAppFile('macos/Runner/Release.entitlements');
      expect(entitlements, contains('com.apple.security.app-sandbox'));
      expect(entitlements, contains('com.apple.security.files.user-selected.read-write'));
      expect(entitlements, contains('com.apple.security.network.client'));

      expect(pbx, isNot(contains('org.capstudio.capstudioApp')));
      final xcconfig = _readAppFile('macos/Runner/Configs/AppInfo.xcconfig');
      expect(xcconfig, contains('PRODUCT_NAME = CapStudio'));

      final dmgJson = jsonDecode(_readAppFile('macos/packaging/dmg_config.json'))
          as Map<String, dynamic>;
      expect(dmgJson['version'], '0.1.0');
      expect(dmgJson['license'], 'Apache-2.0');
    });

    test('Web runner configures COOP/COEP headers, OPFS hook, and CapStudio PWA manifest', () {
      final html = _readAppFile('web/index.html');
      expect(html, contains('CapStudio'));
      expect(html, contains('viewport-fit=cover'));
      expect(html, contains('crossOriginIsolated'));
      expect(html, contains('SharedArrayBuffer'));
      expect(html, contains('coi-serviceworker.js'));

      final headers = _readAppFile('web/_headers');
      expect(headers, contains('Cross-Origin-Opener-Policy: same-origin'));
      expect(headers, contains('Cross-Origin-Embedder-Policy: require-corp'));
      expect(headers, contains('Cross-Origin-Resource-Policy: same-origin'));

      final manifest = jsonDecode(_readAppFile('web/manifest.json')) as Map<String, dynamic>;
      expect(manifest['name'], 'CapStudio');
      expect(manifest['background_color'], '#0B0D14');
    });

    test('Windows runner & MSIX/InnoSetup packaging are branded and version-locked at 0.1.0', () {
      final mainCpp = _readAppFile('windows/runner/main.cpp');
      expect(mainCpp, contains('L"CapStudio"'));

      final runnerRc = _readAppFile('windows/runner/Runner.rc');
      expect(runnerRc, contains('"ProductName", "CapStudio"'));
      expect(runnerRc, contains('Apache-2.0'));

      final msix = _readAppFile('windows/packaging/AppxManifest.xml');
      expect(msix, contains('Name="org.capstudio.CapStudio"'));
      expect(msix, contains('Version="0.1.0.0"'));
      expect(msix, contains('.capstudio'));
      expect(msix, contains(r'assets\logo\capstudio_logo.png'));
      final pubspec = _readAppFile('pubspec.yaml');
      expect(pubspec, contains('version: 0.1.0+1'));

      final iss = _readAppFile('windows/packaging/capstudio_setup.iss');
      expect(iss, contains('#define MyAppName "CapStudio"'));
      expect(iss, contains('#define MyAppVersion "0.1.0"'));
      expect(iss, contains('arm64'));
    });

    test('Linux GTK runner & .deb/AppImage/AppStream packaging are complete at 0.1.0', () {
      final appCc = _readAppFile('linux/runner/my_application.cc');
      expect(appCc, contains('"CapStudio"'));
      expect(appCc, contains('#0B0D14'));

      final desktop = _readAppFile('linux/packaging/org.capstudio.CapStudio.desktop');
      expect(desktop, contains('Name=CapStudio'));
      expect(desktop, contains('AudioVideoEditing'));

      final metainfo = _readAppFile('linux/packaging/org.capstudio.CapStudio.metainfo.xml');
      expect(metainfo, contains('<project_license>Apache-2.0</project_license>'));
      expect(metainfo, contains('version="0.1.0"'));

      final deb = _readAppFile('linux/packaging/deb_control.in');
      expect(deb, contains('Package: capstudio'));
      expect(deb, contains('Version: 0.1.0'));

      final appImage = _readAppFile('linux/packaging/AppImageBuilder.yml');
      expect(appImage, contains('CapStudio-0.1.0-x86_64.AppImage'));
    });
  });
}
