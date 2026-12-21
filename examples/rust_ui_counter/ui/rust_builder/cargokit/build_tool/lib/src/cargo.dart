// This is copied from Cargokit (which is the official way to use it currently)
// Details: https://github.com/blueokanna/Calivene/blob/main/website/docs/manual/integrate/02-builtin.md

import 'dart:io';

import 'package:calivene_config/calivene_config.dart';
import 'package:path/path.dart' as path;

class ManifestException {
  ManifestException(this.message, {required this.fileName});

  final String? fileName;
  final String message;

  @override
  String toString() {
    if (fileName != null) {
      return 'Failed to parse package manifest at $fileName: $message';
    } else {
      return 'Failed to parse package manifest: $message';
    }
  }
}

class CrateInfo {
  CrateInfo({required this.packageName});

  final String packageName;

  static CrateInfo parseManifest(String manifest, {final String? fileName}) {
    final package = decodeToml(manifest, path: fileName)['package'];
    if (package is! Map) {
      throw ManifestException('Missing package section', fileName: fileName);
    }
    final name = package['name'];
    if (name is! String || name.isEmpty) {
      throw ManifestException('Missing package name', fileName: fileName);
    }
    return CrateInfo(packageName: name);
  }

  static CrateInfo load(String manifestDir) {
    final manifestFile = File(path.join(manifestDir, 'Cargo.toml'));
    final manifest = manifestFile.readAsStringSync();
    return parseManifest(manifest, fileName: manifestFile.path);
  }
}
