// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';

import 'package:capstudio_app/core/assets/cldr_emoji_repository.dart';
import 'package:capstudio_app/core/assets/sha256_util.dart';
import 'package:capstudio_app/core/assets/studio_asset_manifest.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('Zero-GPL Asset Port & SHA-256 Manifest Healer', () {
    test('pure-Dart SHA-256 matches FIPS 180-4 reference vectors', () {
      expect(
        computeSha256Hex(const <int>[]),
        'e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855',
      );
      expect(
        computeSha256Hex(utf8.encode('abc')),
        'ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad',
      );
    });

    test('real assets/asset_manifest.json verifies all 229 Zero-GPL files on disk',
        () async {
      final appRoot = Directory.current;
      final manifestFile = File('${appRoot.path}/assets/asset_manifest.json');
      expect(manifestFile.existsSync(), isTrue);

      final manifest =
          StudioAssetManifest.fromJsonString(await manifestFile.readAsString());
      expect(manifest.schemaVersion, 1);
      expect(manifest.appVersion, '0.1.0');
      expect(manifest.cldrLanguages, 153);
      expect(manifest.sfxAudioFiles, 53);
      expect(manifest.fontCatalogCount, 255);
      expect(manifest.entries.length, greaterThanOrEqualTo(229));

      // Verify category coverage.
      expect(manifest.entriesInCategory('sfx').length, 54);
      expect(manifest.entriesInCategory('custom_stickers').length, 8);
      expect(manifest.entriesInCategory('studio_styles').length, 2);
      expect(manifest.entriesInCategory('emojis').length, 155);
      expect(manifest.entriesInCategory('fonts').length, 9);
      expect(manifest.entriesInCategory('logo').length, 1);

      const healer = AssetManifestHealer();
      final report = await healer.verifyDirectory(manifest, appRoot);
      expect(report.issues, isEmpty);
      expect(report.isHealthy, isTrue);
      expect(report.healthyCount, manifest.entries.length);
    });

    test('153-language CLDR emoji repository searches English and Hindi offline',
        () async {
      final repo = CldrEmojiRepository.fromDirectory(Directory.current);
      final locales = await repo.loadLocales();
      expect(locales.length, 153);
      expect(locales.any((l) => l.code == 'en'), isTrue);
      expect(locales.any((l) => l.code == 'hi'), isTrue);
      expect(locales.any((l) => l.code == 'ar'), isTrue);

      final fireHits = await repo.search('fire', localeCode: 'en');
      expect(fireHits, isNotEmpty);
      expect(fireHits.first.glyph, '🔥');

      final hindiHits = await repo.search('आग', localeCode: 'hi');
      expect(hindiHits, isNotEmpty);
      expect(hindiHits.any((m) => m.glyph == '🔥'), isTrue);

      // Unknown locale or empty query fails safely with empty results.
      expect(await repo.search('', localeCode: 'en'), isEmpty);
      expect(await repo.search('fire', localeCode: 'zz_missing'), isEmpty);
    });

    test('manifest healer rejects GPL licenses, unsafe paths, missing and tampered bytes',
        () async {
      final payload = Uint8List.fromList(utf8.encode('capstudio-verified-sfx'));
      final goodHash = computeSha256Hex(payload);

      final manifest = StudioAssetManifest(
        schemaVersion: 1,
        appVersion: '0.1.0',
        spdxPolicy: 'Zero-GPL',
        cldrLanguages: 1,
        sfxAudioFiles: 1,
        fontCatalogCount: 1,
        entries: <AssetManifestEntry>[
          AssetManifestEntry(
            path: 'assets/sfx/ok.wav',
            category: 'sfx',
            spdxLicense: 'CC0-1.0',
            bytes: payload.length,
            sha256: goodHash,
          ),
          AssetManifestEntry(
            path: 'assets/sfx/tampered.wav',
            category: 'sfx',
            spdxLicense: 'CC0-1.0',
            bytes: payload.length,
            sha256: goodHash,
          ),
          const AssetManifestEntry(
            path: 'assets/sfx/missing.wav',
            category: 'sfx',
            spdxLicense: 'CC0-1.0',
            bytes: 10,
            sha256: 'deadbeef',
          ),
          const AssetManifestEntry(
            path: 'assets/fonts/gpl_font.ttf',
            category: 'fonts',
            spdxLicense: 'GPL-3.0-only',
            bytes: 10,
            sha256: 'deadbeef',
          ),
          const AssetManifestEntry(
            path: '../secrets/leak.json',
            category: 'other',
            spdxLicense: 'Apache-2.0',
            bytes: 10,
            sha256: 'deadbeef',
          ),
        ],
      );

      final tampered = Uint8List.fromList(payload);
      tampered[0] ^= 0xff;

      const healer = AssetManifestHealer();
      final report = await healer.verifyWithLoader(manifest, (path) async {
        if (path == 'assets/sfx/ok.wav') return payload;
        if (path == 'assets/sfx/tampered.wav') return tampered;
        return null;
      });

      expect(report.isHealthy, isFalse);
      expect(report.healthyCount, 1);
      expect(report.issues.length, 4);
      expect(
        report.issues.map((i) => i.kind).toSet(),
        containsAll(<AssetIssueKind>{
          AssetIssueKind.sha256Mismatch,
          AssetIssueKind.missingFile,
          AssetIssueKind.disallowedLicense,
          AssetIssueKind.unsafePath,
        }),
      );
    });
  });
}
