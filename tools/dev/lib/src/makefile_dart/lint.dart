// ignore_for_file: avoid_print

import 'dart:io' show File, Platform;

import 'package:args/command_runner.dart';
import 'package:build_cli_annotations/build_cli_annotations.dart';
// ignore: implementation_imports
import 'package:calivene/src/cli/run_command.dart';
import 'package:calivene_internal/src/makefile_dart/consts.dart';
import 'package:calivene_internal/src/makefile_dart/misc.dart';
import 'package:calivene_internal/src/makefile_dart/release.dart';
import 'package:calivene_internal/src/utils/execute_process.dart';
import 'package:calivene_internal/src/utils/makefile_dart_infra.dart';
import 'package:calivene_internal/src/utils/misc_utils.dart';
import 'package:calivene_config/calivene_config.dart';
import 'package:collection/collection.dart';
import 'package:path/path.dart' as path;

part 'lint.g.dart';

List<Command<void>> createCommands() {
  return [
    SimpleConfigCommand(
      'lint',
      lint,
      _$populateLintConfigParser,
      _$parseLintConfigResult,
    ),
    SimpleConfigCommand(
      'lint-rust',
      lintRust,
      _$populateLintConfigParser,
      _$parseLintConfigResult,
    ),
    SimpleConfigCommand(
      'lint-dart',
      lintDart,
      _$populateLintConfigParser,
      _$parseLintConfigResult,
    ),
    SimpleCommand('lint-rust-feature-flag', lintRustFeatureFlag),
    SimpleCommand('lint-dart-ffigen', lintDartFfigen),
  ];
}

@CliOptions()
class LintConfig {
  @CliOption(defaultsTo: false)
  final bool fix;

  const LintConfig({required this.fix});
}

Future<void> lint(LintConfig config) async {
  await lintRust(config);
  await lintDart(config);
}

Future<void> lintRust(LintConfig config) async {
  await lintRustFormat(config);
  await lintRustClippy(config);
}

Future<void> lintRustFormat(LintConfig config) async {
  for (final package in kRustPackages) {
    await exec(
      'cargo +$kPinnedRustfmtNightly fmt ${config.fix ? "" : "--check"}',
      relativePwd: package,
    );
  }
}

Future<void> lintRustClippy(LintConfig config) async {
  for (final package in kRustPackages) {
    final feature = getRustFeaturesOfPackage(package);
    final featureArgs = package == kRustRootPackage
        ? '--all-features'
        : feature != null
        ? '--features $feature'
        : '';
    if (config.fix) {
      await exec(
        'cargo fix $featureArgs --allow-dirty --allow-staged',
        relativePwd: package,
      );
    }
    await exec(
      'cargo clippy $featureArgs ${config.fix ? "--fix --allow-dirty --allow-staged" : ""} -- -D warnings',
      relativePwd: package,
    );
  }

  for (final package in kRustPackagesAllowWeb) {
    final feature = getRustFeaturesOfPackage(package);
    await exec(
      'cargo clippy ${feature != null ? "--features $feature" : ""} --target wasm32-unknown-unknown ${config.fix ? "--fix --allow-dirty --allow-staged" : ""} -- -D warnings',
      relativePwd: package,
    );
  }
}

Future<void> lintDart(LintConfig config) async {
  await lintDartFfigen();
  await lintDartVersion();
  await lintDartFormat(config);
  await lintDartAnalyze(config);
  await lintDartPana(config);
}

/// pure_dart_pde does *NOT* run ffigen, but use our codegen to directly generate.
/// this lint ensures what we generate is *EQUAL* to what ffigen generates.
Future<void> lintDartFfigen() async {
  String readInterestText(String name) {
    final path =
        '${exec.pwd}examples/$name/lib/src/rust/calivene_generated.io.dart';
    final text = File(path).readAsStringSync().replaceAll('\r\n', '\n');

    const startPattern = 'class RustLibWire implements BaseWire {';
    final start = text.indexOf(startPattern) + startPattern.length - 1;
    return text.substring(start + 1, findMatchingBracket(text, start));
  }

  final textMatcherChunks = readInterestText('pure_dart')
      .split('\n\n')
      .where((chunk) => chunk.trim().isNotEmpty)
      .map(normalizeFfigenLintText)
      .toSet();
  final textActual = readInterestText('pure_dart_pde');

  final actualChunks = textActual.split('\n\n');
  for (final actualChunk in actualChunks) {
    if (actualChunk.trim().isEmpty) continue;
    final modifiedActualChunk = normalizeFfigenLintText(
      actualChunk.replaceAll(
        'calivene_gen_calivene_example_pure_dart_pde',
        'calivene_gen_calivene_example_pure_dart',
      ),
    );
    if (!textMatcherChunks.contains(modifiedActualChunk)) {
      throw Exception('Fail to find chunk (`$modifiedActualChunk`)');
    }
  }

  print('lintDartFfigen find all chunks and succeed');
}

String normalizeFfigenLintText(String text) {
  final withoutTrailingCommas = text.replaceAllMapped(
    RegExp(r',\s*([)\]\}])'),
    (match) => match.group(1)!,
  );
  final normalizedFunctionTypes = withoutTrailingCommas.replaceAll(
    RegExp(r'\s+Function(?=\()'),
    'Function',
  );
  return normalizedFunctionTypes.replaceAll(RegExp(r'\s+'), '');
}

Future<void> lintDartVersion() async {
  final path = CaliveneDartCodeVersionInfo.kPath;
  final actualText = File(path).readAsStringSync();
  final version =
      decodeYaml(
            File('${exec.pwd}dart/pubspec.yaml').readAsStringSync(),
          )['version']!
          as String;
  final matcher = CaliveneDartCodeVersionInfo.createCode(version);
  if (!actualText.contains(matcher)) {
    throw Exception('$path should contain $matcher');
  }
}

Future<void> lintDartFormat(LintConfig config) async {
  for (final package in kDartPackages) {
    await runPubGetIfNotRunYet(package);
    final directory = path.join(exec.pwd!, package);
    final sources = await runCommand(
      'git',
      [
        'ls-files',
        '-z',
        '--cached',
        '--others',
        '--exclude-standard',
        '--',
        '*.dart',
      ],
      pwd: directory,
      shell: false,
      silent: true,
    );
    final files = sources.stdout
        .split('\x00')
        .where(
          (file) =>
              file.isNotEmpty && File(path.join(directory, file)).existsSync(),
        );
    for (final batch in files.slices(64)) {
      await runCommand(
        Platform.resolvedExecutable,
        [
          'format',
          if (!config.fix) ...['--output=none', '--set-exit-if-changed'],
          '--',
          ...batch,
        ],
        pwd: directory,
        shell: false,
      );
    }
  }
}

Future<void> lintDartAnalyze(LintConfig config) async {
  for (final package in kDartPackages) {
    await runPubGetIfNotRunYet(package);
    await exec(
      'dart ${config.fix ? "fix --apply" : "analyze --fatal-infos"}',
      relativePwd: package,
    );
  }
}

Future<void> lintDartPana(LintConfig config) async {
  await exec('flutter pub global activate pana');
  for (final package in kDartPublishedPackages) {
    final exitCodeThreshold = kDartPanaExitCodeThresholdByPackage[package]!;
    await exec(
      'dart pub global run pana '
      '--no-warning '
      '--dartdoc-version sdk '
      '--exit-code-threshold $exitCodeThreshold',
      relativePwd: package,
    );
  }
}

Future<void> lintRustFeatureFlag() async {
  const command = 'cargo hack check --each-feature --no-dev-deps';
  await exec(command);
  await exec(
    '$command --target wasm32-unknown-unknown --exclude-features codegen',
  );
}
