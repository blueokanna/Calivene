// ignore_for_file: avoid_print

import 'dart:io';

import 'package:args/command_runner.dart';
import 'package:collection/collection.dart';
import 'package:calivene_internal/src/makefile_dart/consts.dart';
import 'package:calivene_internal/src/makefile_dart/misc.dart';
import 'package:calivene_internal/src/makefile_dart/pubspec_normalizer.dart';
import 'package:calivene_internal/src/utils/makefile_dart_infra.dart';
import 'package:meta/meta.dart';
import 'package:path/path.dart' as path;
import 'package:calivene_config/calivene_config.dart';

List<Command<void>> createCommands() {
  return [
    SimpleCommand('release', release),
    SimpleCommand('release-update-version', releaseUpdateVersion),
    SimpleCommand('release-update-code', releaseUpdateCode),
    SimpleCommand('release-update-generated-versions', _updateVersionInText),
    SimpleCommand('release-update-scoop', releaseUpdateScoop),
    SimpleCommand('release-update-git', releaseUpdateGit),
    SimpleCommand('release-update-github', releaseUpdateGithub),
    SimpleCommand('release-publish-all', releasePublishAll),
  ];
}

class VersionInfo {
  final String oldVersion;
  final String newVersion;

  const VersionInfo({required this.oldVersion, required this.newVersion});

  @override
  String toString() =>
      '_VersionInfo{oldVersion: $oldVersion, newVersion: $newVersion}';
}

Future<void> release() async {
  print('Version info: ${computeVersionInfo()}');
  verifyReleaseSubmodules();
  await releaseUpdateVersion();
  await releaseUpdateCode();
  // Run release-update-scoop separately once the Windows artifacts are published.
  await releaseUpdateGit();
  await releaseUpdateGithub();
  await releasePublishAll();
}

Future<void> releaseUpdateVersion() async {
  final versionInfo = computeVersionInfo();

  _updateVersionMarker(
    '${exec.pwd}Cargo.toml',
    '\nversion = "${versionInfo.oldVersion}"\n',
    '\nversion = "${versionInfo.newVersion}"\n',
  );
  for (final package in kDartPublishedPackages) {
    _updateVersionMarker(
      '${exec.pwd}$package/pubspec.yaml',
      '\nversion: ${versionInfo.oldVersion}\n',
      '\nversion: ${versionInfo.newVersion}\n',
    );
  }
  for (final relative in await _trackedFiles()) {
    if (!_workspaceManifest.hasMatch(relative)) continue;
    simpleActFile(
      path.join(exec.pwd!, relative),
      (text) => updateWorkspaceVersion(relative, text, versionInfo),
    );
  }
}

// Avoid traversing build products, local applications and Flutter's recursive
// plugin symlinks when synchronizing repository-owned files.
Future<Iterable<String>> _trackedFiles() async {
  final tracked = await exec('git ls-files -z', silent: true);
  return tracked.stdout.split('\x00').where((name) => name.isNotEmpty);
}

final _workspaceManifest = RegExp(
  r'^(?:pubspec\.yaml|Cargo\.lock|website/package\.json|'
  r'(?:examples|tools/dev|tools/calivene_config|codegen/assets/integration_template)/'
  r'(?:.*/)?(?:pubspec\.(?:yaml|lock)|Cargo\.(?:toml|lock)(?:\.template)?|'
  r'[^/]+\.podspec|Runner\.rc|app\.json5|oh-package\.json5))$',
);

/// Updates repository-owned versions while preserving registry packages and
/// dependency constraints. Flutter application manifests retain their build ID.
String updateWorkspaceVersion(String relative, String text, VersionInfo info) {
  if (!_workspaceManifest.hasMatch(relative)) return text;
  final old = info.oldVersion;
  final next = info.newVersion;
  final escaped = RegExp.escape(old);
  switch (path.posix.basename(relative)) {
    case 'pubspec.yaml':
      return text.replaceFirst(
        RegExp('^version: $escaped(?=\\+|\\r?\$)', multiLine: true),
        'version: $next',
      );
    case 'pubspec.lock':
      return text.replaceAllMapped(
        RegExp('(    source: path\\r?\\n    version: )"$escaped"'),
        (match) => '${match[1]}"$next"',
      );
    case 'Cargo.toml':
    case 'Cargo.toml.template':
      return text.replaceFirst(
        RegExp('^version = "$escaped"', multiLine: true),
        'version = "$next"',
      );
    case 'Cargo.lock':
    case 'Cargo.lock.template':
      const section = '[[package]]';
      return text
          .split(section)
          .map((entry) {
            if (entry.contains('\nsource = ')) return entry;
            return entry.replaceFirst('version = "$old"', 'version = "$next"');
          })
          .join(section);
    case 'Runner.rc':
      return text
          .replaceFirst(
            'VERSION_AS_NUMBER ${windowsVersionNumbers(old)}',
            'VERSION_AS_NUMBER ${windowsVersionNumbers(next)}',
          )
          .replaceFirst(
            'VERSION_AS_STRING "$old+1"',
            'VERSION_AS_STRING "$next+1"',
          );
    case 'app.json5':
      return text.replaceFirst(
        '"versionName": "$old"',
        '"versionName": "$next"',
      );
    case 'oh-package.json5':
    case 'package.json':
      return text.replaceFirst('"version": "$old"', '"version": "$next"');
    default:
      return text.replaceFirstMapped(
        RegExp("(s\\.version += )'$escaped'"),
        (match) => "${match[1]}'$next'",
      );
  }
}

Future<void> releaseUpdateCode() async {
  await _updateVersionInText();
  await pubGetAll();
  await miscNormalizePubspec();
  await cargoFetchAll();
}

class CaliveneDartCodeVersionInfo {
  static final kPath = '${exec.pwd}dart/lib/src/misc/version.dart';

  static String createCode(String version) =>
      "const kCaliveneRuntimeVersion = '$version';";
}

Future<void> _updateVersionInText() async {
  final versionInfo = computeVersionInfo();

  _updateVersionMarker(
    CaliveneDartCodeVersionInfo.kPath,
    CaliveneDartCodeVersionInfo.createCode(versionInfo.oldVersion),
    CaliveneDartCodeVersionInfo.createCode(versionInfo.newVersion),
  );

  for (final lockfile in [
    releaseCargoLockTemplatePathForTesting(),
    path.join(
      exec.pwd!,
      'tools/dev/integration_test/fixtures/no_std_time/Cargo.lock',
    ),
  ]) {
    _updateVersionMarker(
      lockfile,
      '[[package]]\nname = "$kRustPackageName"\nversion = "${versionInfo.oldVersion}"',
      '[[package]]\nname = "$kRustPackageName"\nversion = "${versionInfo.newVersion}"',
    );
  }

  for (final relative in await _trackedFiles()) {
    if (!relative.startsWith('codegen/assets/integration_template/') &&
        !relative.startsWith('examples/')) {
      continue;
    }
    if (!relative.endsWith('.dart') && !relative.endsWith('.rs')) continue;
    simpleActFile(
      path.join(exec.pwd!, relative),
      (text) => updateGeneratedVersion(text, versionInfo),
    );
  }
}

/// Update only bindings generated by this release, with a single file write.
String updateGeneratedVersion(String text, VersionInfo info) {
  const marker = '// @generated by `calivene`@ ';
  final old = info.oldVersion;
  final next = info.newVersion;
  final header = '$marker$old.';
  if (!text.contains(header)) return text;
  final line = RegExp('^([ \\t]*)${RegExp.escape(header)}\$', multiLine: true);
  if (!line.hasMatch(text)) return text;
  return text
      .replaceAllMapped(line, (match) => '${match[1]}$marker$next.')
      .replaceAll("codegenVersion => '$old'", "codegenVersion => '$next'")
      .replaceAll(
        'CALIVENE_CODEGEN_VERSION: &str = "$old";',
        'CALIVENE_CODEGEN_VERSION: &str = "$next";',
      );
}

void _updateVersionMarker(String path, String previous, String current) {
  simpleActFile(path, (text) {
    RegExp marker(String value) =>
        RegExp(value.split('\n').map(RegExp.escape).join(r'\r?\n'));
    final old = marker(previous);
    if (!old.hasMatch(text) && marker(current).hasMatch(text)) return text;
    final lineEnding = RegExp(r'\r?\n').firstMatch(text)?[0] ?? '\n';
    return simpleReplaceString(text, old, current.replaceAll('\n', lineEnding));
  });
}

Future<void> releaseUpdateScoop() async {
  final manifest = await exec('sh codegen/contrib/scoop.json.sh');
  await File('${exec.pwd}codegen/contrib/calivene_codegen.json')
      .writeAsString(manifest.stdout);
}

Future<void> releaseUpdateGit() async {
  final versionInfo = computeVersionInfo();
  await exec('git add --all');
  await exec('git status && git diff --staged | grep ""');
  await exec(
    'git commit -m "bump from ${versionInfo.oldVersion} to ${versionInfo.newVersion}"',
  );
  await exec('git push');
}

Future<void> releaseUpdateGithub() async {
  final versionInfo = computeVersionInfo();

  File('${exec.pwd}temp.txt').writeAsStringSync(_extractChangelog().$2);

  await exec(
    githubReleaseCreateCommand(
      version: versionInfo.newVersion,
      notesFile: 'temp.txt',
    ),
  );
  print(
    'A GitHub release has been created. Please go to the webpage and check if you find it correct.',
  );
  await exec('open https://github.com/blueokanna/Calivene/releases');
}

@visibleForTesting
String githubReleaseCreateCommand({
  required String version,
  required String notesFile,
}) {
  return [
    'gh release create v$version',
    '--notes-file $notesFile',
    '--title v$version',
  ].join(' ');
}

@visibleForTesting
String releaseCargoLockTemplatePathForTesting() =>
    '${exec.pwd}codegen/assets/integration_template/shared/shared/REPLACE_ME_RUST_CRATE_DIR/Cargo.lock.template';

Future<void> releasePublishAll() async {
  verifyReleaseSubmodules();
  await exec('cargo publish');
  for (final package in kDartPublishedPackages) {
    await exec(dartPublishCommand(package));
  }
}

@visibleForTesting
String dartPublishCommand(String package) => switch (package) {
  'dart' =>
    'cd dart && dart pub publish --force --server=https://pub.dartlang.org',
  _ => throw ArgumentError.value(package, 'package'),
};

void verifyReleaseSubmodules({String? repoRoot, String? submoduleStatus}) {
  final status =
      submoduleStatus ?? _gitSubmoduleStatus(repoRoot ?? '${exec.pwd}');
  final uninitializedPaths = _uninitializedSubmodulePaths(status);

  if (uninitializedPaths.isNotEmpty) {
    throw Exception(
      [
        'Release submodules are uninitialized. Run `git submodule update --init --recursive` before publishing.',
        ...uninitializedPaths.map((path) => '- $path'),
      ].join('\n'),
    );
  }
}

String _gitSubmoduleStatus(String repoRoot) {
  final result = Process.runSync('git', [
    'submodule',
    'status',
    '--recursive',
  ], workingDirectory: repoRoot);
  if (result.exitCode != 0) {
    throw Exception('Failed to check git submodule status: ${result.stderr}');
  }
  return result.stdout as String;
}

@visibleForTesting
List<String> uninitializedSubmodulePathsForTesting(String status) =>
    _uninitializedSubmodulePaths(status);

List<String> _uninitializedSubmodulePaths(String status) => status
    .split('\n')
    .where((line) => line.startsWith('-'))
    .map((line) => line.trim().split(RegExp(r'\s+'))[1])
    .toList();

String getCaliveneDartVersion() => decodeYaml(
  File('${exec.pwd}dart/pubspec.yaml').readAsStringSync(),
)['version'];

VersionInfo computeVersionInfo() => _extractChangelog().$1;

(VersionInfo, String) _extractChangelog() {
  final lines = File('${exec.pwd}CHANGELOG.md')
      .readAsStringSync()
      .split(RegExp(r'\r?\n'));
  final versions = lines
      .mapIndexed((index, line) {
        final version = RegExp(r'^## (\d.+)$').firstMatch(line)?.group(1);
        return version == null ? null : (index, version);
      })
      .nonNulls
      .toList();

  if (versions.length < 2) {
    throw FormatException('The changelog requires two release headings.');
  }
  final newVersion = versions[0];
  final oldVersion = versions[1];
  if (oldVersion.$2 == newVersion.$2) {
    throw FormatException('Duplicate release heading ${newVersion.$2}.');
  }

  return (
    VersionInfo(newVersion: newVersion.$2, oldVersion: oldVersion.$2),
    lines.sublist(newVersion.$1 + 1, oldVersion.$1).join("\n").trim(),
  );
}

String simpleReplaceSection(
  String raw, {
  required String prelude,
  required String postlude,
  required String inside,
}) {
  return raw.replaceAll(
    RegExp('$prelude(.|\n)*?$postlude', multiLine: true),
    '$prelude\n$inside\n$postlude',
  );
}

void simpleReplaceFile(
  String path,
  Pattern from,
  String replace, {
  int? expectReplaceCount = 1,
}) {
  simpleActFile(
    path,
    (x) => simpleReplaceString(
      x,
      from,
      replace,
      expectReplaceCount: expectReplaceCount,
    ),
  );
}

String simpleReplaceString(
  String text,
  Pattern from,
  String replace, {
  int? expectReplaceCount = 1,
}) {
  var actualReplaceCount = 0;
  final ans = text.replaceAllMapped(from, (match) {
    ++actualReplaceCount;
    return replace;
  });
  if (expectReplaceCount != null && expectReplaceCount != actualReplaceCount) {
    throw Exception(
      'expectReplaceCount=$expectReplaceCount '
      'actualReplaceCount=$actualReplaceCount '
      'from=$from replace=$replace',
    );
  }
  return ans;
}

void simpleActFile(String path, String Function(String) replacer) {
  final file = File(path);
  final original = file.readAsStringSync();
  final updated = replacer(original);
  if (updated != original) file.writeAsStringSync(updated);
}
