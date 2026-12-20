import 'dart:io';

import 'package:path/path.dart' as path;

const _kPubHostMirror = 'pub.flutter-io.cn';
const _kPubHostCanonical = 'pub.dev';
const _kPackagesUsingPrimarySdkFloor = {'tools/frb_internal'};

// Keep Flutter templates from raising checked-in app SDK floors.
const _kTemplateDartVersions = ['3.12.0', '3.13.0', '3.14.0'];

void normalizePubspecs({
  required String repoRootPath,
  required Iterable<String> packages,
}) {
  for (final package in packages) {
    normalizePubspecFiles(
      packageRoot: path.join(repoRootPath, package),
      normalizeSdkFloor: !_kPackagesUsingPrimarySdkFloor.contains(package),
    );
  }
}

void normalizePubspecFiles({
  required String packageRoot,
  bool normalizeSdkFloor = true,
}) {
  if (normalizeSdkFloor) {
    _normalizeFile(
      path.join(packageRoot, 'pubspec.yaml'),
      normalizePubspecYamlText,
    );
  }
  _normalizeFile(
    path.join(packageRoot, 'pubspec.lock'),
    normalizePubspecLockText,
  );
}

String normalizePubspecYamlText(String text) {
  final floor = _appSdkFloor(text);
  final versions = {
    for (final version in _kTemplateDartVersions)
      'sdk: ^$version': 'sdk: ^$floor',
    if (floor == '3.11.0' && text.contains('    sdk: flutter')) ...{
      'cupertino_icons: ^1.0.8': 'cupertino_icons: ^1.0.9',
      'cupertino_icons: ^2.0.0': 'cupertino_icons: ^1.0.9',
      'plugin_platform_interface: ^2.0.2': 'plugin_platform_interface: ^2.1.8',
      'ffi: ^2.1.3': 'ffi: ^2.2.0',
      'ffigen: ^20.1.1': 'ffigen: ^21.0.0',
    },
  };
  return text.replaceAllMapped(
    RegExp(r'^  (\w+: \^[\d.]+)(?=[ \t]*(?:#|\r?$))', multiLine: true),
    (match) => '  ${versions[match[1]] ?? match[1]}',
  );
}

// Flutter 3.50 templates depend on standalone design packages, which require
// Dart 3.13 / Flutter 3.47. Legacy apps and plugin packages retain Dart 3.11.
String _appSdkFloor(String text) =>
    RegExp(r'^  (material_ui|cupertino_ui):', multiLine: true).hasMatch(text)
    ? '3.13.0'
    : '3.11.0';

// Pub derives the locked SDK constraints from the entire dependency graph.
String normalizePubspecLockText(String text) =>
    text.replaceAll(_kPubHostMirror, _kPubHostCanonical);

void _normalizeFile(String filePath, String Function(String) normalize) {
  final file = File(filePath);
  if (!file.existsSync()) return;

  final original = file.readAsStringSync();
  final modified = normalize(original);
  if (modified == original) return;

  file.writeAsStringSync(modified);
}
