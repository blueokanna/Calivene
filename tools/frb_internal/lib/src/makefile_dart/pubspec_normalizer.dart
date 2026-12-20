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
    _normalizeFile(path.join(packageRoot, 'pubspec.yaml'), normalizePubspecYamlText);
  }
  _normalizeFile(path.join(packageRoot, 'pubspec.lock'), normalizePubspecLockText);
}

String normalizePubspecYamlText(String text) => _replaceAll(text, {
  for (final version in _kTemplateDartVersions)
    '  sdk: ^$version': '  sdk: ^${_appSdkFloor(text)}',
});

// Flutter 3.50 templates depend on standalone design packages, which require
// Dart 3.13 / Flutter 3.47. Legacy apps and plugin packages retain Dart 3.11.
String _appSdkFloor(String text) =>
    RegExp(r'^  (material_ui|cupertino_ui):', multiLine: true).hasMatch(text)
    ? '3.13.0'
    : '3.11.0';

// Pub derives the locked SDK constraints from the entire dependency graph.
String normalizePubspecLockText(String text) =>
    text.replaceAll(_kPubHostMirror, _kPubHostCanonical);

String _replaceAll(String text, Map<String, String> replacements) {
  var output = text;
  for (final entry in replacements.entries) {
    output = output.replaceAll(entry.key, entry.value);
  }
  return output;
}

void _normalizeFile(String filePath, String Function(String) normalize) {
  final file = File(filePath);
  if (!file.existsSync()) return;

  final original = file.readAsStringSync();
  final modified = normalize(original);
  if (modified == original) return;

  file.writeAsStringSync(modified);
}
