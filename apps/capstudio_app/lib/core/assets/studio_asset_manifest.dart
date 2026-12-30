// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

import 'dart:convert';
import '../platform/platform_fs.dart';
import 'dart:typed_data';

import 'package:capstudio_app/core/assets/sha256_util.dart';

/// Single asset entry tracked in `assets/asset_manifest.json`.
class AssetManifestEntry {
  const AssetManifestEntry({
    required this.path,
    required this.category,
    required this.spdxLicense,
    required this.bytes,
    required this.sha256,
  });

  final String path;
  final String category;
  final String spdxLicense;
  final int bytes;
  final String sha256;

  factory AssetManifestEntry.fromJson(Map<String, dynamic> json) {
    return AssetManifestEntry(
      path: json['path'] as String? ?? '',
      category: json['category'] as String? ?? 'other',
      spdxLicense: json['spdx_license'] as String? ?? '',
      bytes: (json['bytes'] as num?)?.toInt() ?? 0,
      sha256: json['sha256'] as String? ?? '',
    );
  }
}

/// Root Zero-GPL asset manifest for CapStudio offline bundled assets.
class StudioAssetManifest {
  const StudioAssetManifest({
    required this.schemaVersion,
    required this.appVersion,
    required this.spdxPolicy,
    required this.cldrLanguages,
    required this.sfxAudioFiles,
    required this.fontCatalogCount,
    required this.entries,
  });

  final int schemaVersion;
  final String appVersion;
  final String spdxPolicy;
  final int cldrLanguages;
  final int sfxAudioFiles;
  final int fontCatalogCount;
  final List<AssetManifestEntry> entries;

  int get totalBytes => entries.fold(0, (sum, e) => sum + e.bytes);

  List<AssetManifestEntry> entriesInCategory(String category) =>
      entries.where((e) => e.category == category).toList(growable: false);

  factory StudioAssetManifest.fromJsonString(String rawJson) {
    final decoded = jsonDecode(rawJson) as Map<String, dynamic>;
    final rawEntries = decoded['entries'] as List<dynamic>? ?? const [];
    return StudioAssetManifest(
      schemaVersion: (decoded['schema_version'] as num?)?.toInt() ?? 0,
      appVersion: decoded['app_version'] as String? ?? '',
      spdxPolicy: decoded['spdx_policy'] as String? ?? '',
      cldrLanguages: (decoded['cldr_languages'] as num?)?.toInt() ?? 0,
      sfxAudioFiles: (decoded['sfx_audio_files'] as num?)?.toInt() ?? 0,
      fontCatalogCount: (decoded['font_catalog_count'] as num?)?.toInt() ?? 0,
      entries: rawEntries
          .whereType<Map<String, dynamic>>()
          .map(AssetManifestEntry.fromJson)
          .toList(growable: false),
    );
  }
}

/// Classification of an integrity or policy defect detected by [AssetManifestHealer].
enum AssetIssueKind {
  unsafePath,
  disallowedLicense,
  missingFile,
  sizeMismatch,
  sha256Mismatch,
}

/// Detailed record of a single asset defect and its remediation action.
class AssetIntegrityIssue {
  const AssetIntegrityIssue({
    required this.assetPath,
    required this.kind,
    required this.detail,
    required this.healAction,
  });

  final String assetPath;
  final AssetIssueKind kind;
  final String detail;
  final String healAction;
}

/// Summary of an asset manifest verification and healing pass.
class AssetIntegrityReport {
  const AssetIntegrityReport({
    required this.checkedCount,
    required this.healthyCount,
    required this.issues,
  });

  final int checkedCount;
  final int healthyCount;
  final List<AssetIntegrityIssue> issues;

  bool get isHealthy => issues.isEmpty && checkedCount > 0;
}

/// Fail-closed Zero-GPL asset verifier and manifest healer.
class AssetManifestHealer {
  const AssetManifestHealer();

  /// Strict Zero-GPL SPDX allowlist matching CapStudio's license policy.
  static const Set<String> allowedZeroGplLicenses = <String>{
    'Apache-2.0',
    'MIT',
    'OFL-1.1',
    'CC0-1.0',
    'Unicode-3.0',
    'BSD-2-Clause',
    'BSD-3-Clause',
  };

  /// Validates that an asset path is strictly relative inside `assets/` without traversal.
  static bool isSafeAssetPath(String path) {
    if (path.isEmpty || !path.startsWith('assets/')) return false;
    if (path.contains('\\') || path.contains(':') || path.contains('%')) {
      return false;
    }
    for (final unit in path.codeUnits) {
      if (unit <= 0x1F || unit == 0x7F) return false;
    }
    final segments = path.split('/');
    for (final seg in segments) {
      if (seg.isEmpty || seg == '.' || seg == '..') return false;
      if (seg.endsWith(' ') || seg.endsWith('.')) return false;
    }
    return true;
  }

  /// Validates that an SPDX license identifier is permitted under Zero-GPL policy.
  static bool isZeroGplLicense(String spdx) {
    final upper = spdx.toUpperCase();
    if (upper.contains('GPL') || upper.contains('AGPL') || upper.contains('LGPL')) {
      return false;
    }
    return allowedZeroGplLicenses.contains(spdx);
  }

  /// Verifies every entry in [manifest] using an abstract byte [loader].
  Future<AssetIntegrityReport> verifyWithLoader(
    StudioAssetManifest manifest,
    Future<Uint8List?> Function(String assetPath) loader,
  ) async {
    final issues = <AssetIntegrityIssue>[];
    var healthy = 0;

    for (final entry in manifest.entries) {
      if (!isSafeAssetPath(entry.path)) {
        issues.add(AssetIntegrityIssue(
          assetPath: entry.path,
          kind: AssetIssueKind.unsafePath,
          detail: 'Asset path escapes assets/ sandbox',
          healAction: 'Remove unsafe entry and regenerate asset_manifest.json',
        ));
        continue;
      }

      if (!isZeroGplLicense(entry.spdxLicense)) {
        issues.add(AssetIntegrityIssue(
          assetPath: entry.path,
          kind: AssetIssueKind.disallowedLicense,
          detail: 'Disallowed SPDX license: ${entry.spdxLicense}',
          healAction: 'Quarantine asset and replace with Zero-GPL alternative',
        ));
        continue;
      }

      final bytes = await loader(entry.path);
      if (bytes == null) {
        issues.add(AssetIntegrityIssue(
          assetPath: entry.path,
          kind: AssetIssueKind.missingFile,
          detail: 'Asset file missing from bundle/disk',
          healAction: 'Re-download or restore ${entry.category} pack via Pack Manager',
        ));
        continue;
      }

      if (bytes.length != entry.bytes) {
        issues.add(AssetIntegrityIssue(
          assetPath: entry.path,
          kind: AssetIssueKind.sizeMismatch,
          detail: 'Expected ${entry.bytes} bytes, found ${bytes.length}',
          healAction: 'Re-sync corrupted file from verified release archive',
        ));
        continue;
      }

      final actualSha = computeSha256Hex(bytes);
      if (actualSha != entry.sha256.toLowerCase()) {
        issues.add(AssetIntegrityIssue(
          assetPath: entry.path,
          kind: AssetIssueKind.sha256Mismatch,
          detail: 'SHA-256 mismatch (expected ${entry.sha256}, actual $actualSha)',
          healAction: 'Discard tampered file and restore verified ${entry.category} asset',
        ));
        continue;
      }

      healthy += 1;
    }

    return AssetIntegrityReport(
      checkedCount: manifest.entries.length,
      healthyCount: healthy,
      issues: List.unmodifiable(issues),
    );
  }

  /// Verifies every entry in [manifest] directly against files under [appRoot].
  Future<AssetIntegrityReport> verifyDirectory(
    StudioAssetManifest manifest,
    Object appRoot,
  ) {
    final String rootPath = platformDirPath(appRoot);
    return verifyWithLoader(
      manifest,
      (assetPath) => platformReadFileBytes('$rootPath/$assetPath'),
    );
  }
}
