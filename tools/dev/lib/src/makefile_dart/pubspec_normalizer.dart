import 'dart:io';

import 'package:path/path.dart' as path;

const _kPubHostMirror = 'pub.flutter-io.cn';
const _kPubHostCanonical = 'pub.dev';
const _kPackagesUsingPrimarySdkFloor = {'tools/dev'};

// Patch releases of Flutter also update the generated Dart SDK constraint.
final _templateSdk = RegExp(r'^sdk: \^3\.(?:12|13|14)\.\d+$');

/// Keeps generated repository fixtures aligned across the platform generators.
void synchronizeExampleVersions({
  required String packageRoot,
  required bool isPlugin,
  required String version,
}) {
  final app = isPlugin ? path.join(packageRoot, 'example') : packageRoot;
  final manifestVersion = RegExp(r'^version: [^\r\n]+', multiLine: true);
  for (final entry in {
    if (isPlugin) packageRoot: version,
    app: '$version+1',
  }.entries) {
    _normalizeFile(
      path.join(entry.key, 'pubspec.yaml'),
      (text) => text.replaceFirst(manifestVersion, 'version: ${entry.value}'),
    );
  }
  _normalizeFile(
    path.join(app, 'windows', 'runner', 'Runner.rc'),
    (text) => text
        .replaceFirst(
          RegExp(r'#define VERSION_AS_NUMBER [\d,]+'),
          '#define VERSION_AS_NUMBER ${windowsVersionNumbers(version)}',
        )
        .replaceFirst(
          RegExp(r'#define VERSION_AS_STRING "[^"]+"'),
          '#define VERSION_AS_STRING "$version+1"',
        ),
  );
  _normalizeFile(
    path.join(app, 'ohos', 'AppScope', 'app.json5'),
    (text) => text.replaceFirst(
      RegExp(r'"versionName": "[^"]+"'),
      '"versionName": "$version"',
    ),
  );
  for (final directory in ['', 'entry']) {
    _normalizeFile(
      path.join(app, 'ohos', directory, 'oh-package.json5'),
      (text) => text.replaceFirst(
        RegExp(r'"version": "[^"]+"'),
        '"version": "$version"',
      ),
    );
  }
}

/// Windows resource tuples contain four numbers, even for prereleases.
String windowsVersionNumbers(String version) =>
    '${version.split(RegExp(r'[-+]')).first.replaceAll('.', ',')},1';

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
    (match) {
      final constraint = match[1]!;
      if (_templateSdk.hasMatch(constraint)) return '  sdk: ^$floor';
      return '  ${versions[constraint] ?? constraint}';
    },
  );
}

// Standalone design packages and the workspace tooling require Dart 3.13.
String _appSdkFloor(String text) =>
    RegExp(
      r'^  (material_ui|cupertino_ui|calivene_internal):',
      multiLine: true,
    ).hasMatch(text)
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
