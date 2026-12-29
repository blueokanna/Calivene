// ignore_for_file: avoid_print

import 'dart:io';

import 'package:args/command_runner.dart';
import 'package:build_cli_annotations/build_cli_annotations.dart';

// ignore: implementation_imports
import 'package:calivene/src/cli/run_command.dart';
// ignore: implementation_imports
import 'package:calivene/src/misc/version.dart';
import 'package:calivene_internal/src/calivene_example_pure_dart_generator/generator.dart'
    as calivene_example_pure_dart_generator;
import 'package:calivene_internal/src/makefile_dart/build_cli.dart';
import 'package:calivene_internal/src/makefile_dart/cargokit_sync.dart';
import 'package:calivene_internal/src/makefile_dart/consts.dart';
import 'package:calivene_internal/src/makefile_dart/generate_from_scratch.dart';
import 'package:calivene_internal/src/makefile_dart/integrate_apple_scaffold.dart';
import 'package:calivene_internal/src/makefile_dart/integrate_diff_exclusions.dart';
import 'package:calivene_internal/src/makefile_dart/integrate_ohos_scaffold.dart';
import 'package:calivene_internal/src/makefile_dart/integrate_pubspec_locks.dart';
import 'package:calivene_internal/src/makefile_dart/pubspec_normalizer.dart';
import 'package:calivene_internal/src/makefile_dart/misc.dart';
import 'package:calivene_internal/src/makefile_dart/test.dart';
import 'package:calivene_internal/src/utils/codecov_transformer.dart';
import 'package:calivene_internal/src/utils/execute_process.dart';
import 'package:calivene_internal/src/utils/makefile_dart_infra.dart';
import 'package:io/io.dart';
import 'package:path/path.dart' as path;

part 'generate.g.dart';

const _kRefreshCargoLockOrderingEnv = 'CALIVENE_REFRESH_CARGO_LOCK_ORDERING';

// `flutter create` does not include the OHOS platform when no `--platforms`
// argument is passed, even when the active Flutter fork supports OHOS. Keep
// the complete application platform set here so the integrate example gets a
// real OHOS application scaffold while retaining the other checked-in targets.
const _kFlutterCreatePlatformsWithOhos =
    'android,ios,linux,macos,ohos,web,windows';

List<Command<void>> createCommands() {
  return [
    SimpleConfigCommand(
      'generate-internal',
      generateInternal,
      _$populateGenerateConfigParser,
      _$parseGenerateConfigResult,
    ),
    SimpleConfigCommand(
      'generate-run-calivene-codegen-command-generate',
      generateRunCaliveneCodegenCommandGenerate,
      _$populateGeneratePackageConfigParser,
      _$parseGeneratePackageConfigResult,
    ),
    SimpleCommand(
      'generate-run-calivene-codegen-command-generate-from-scratch',
      generateRunCaliveneCodegenCommandGenerateFromScratch,
    ),
    SimpleConfigCommand(
      'generate-run-calivene-codegen-command-integrate',
      generateRunCaliveneCodegenCommandIntegrate,
      _$populateGenerateIntegratePackageConfigParser,
      _$parseGenerateIntegratePackageConfigResult,
    ),
    // more detailed command, can be used to execute just a portion of the main command
    SimpleConfigCommand(
      'generate-internal-calivene-example-pure-dart',
      generateInternalCaliveneExamplePureDart,
      _$populateGenerateConfigParser,
      _$parseGenerateConfigResult,
    ),
    SimpleConfigCommand(
      'generate-internal-rust',
      generateInternalRust,
      _$populateGenerateConfigParser,
      _$parseGenerateConfigResult,
    ),
    SimpleConfigCommand(
      'generate-internal-book-help',
      generateInternalBookHelp,
      _$populateGenerateConfigParser,
      _$parseGenerateConfigResult,
    ),
    SimpleConfigCommand(
      'generate-internal-readme',
      generateInternalReadme,
      _$populateGenerateConfigParser,
      _$parseGenerateConfigResult,
    ),
    SimpleConfigCommand(
      'generate-internal-dart-source',
      generateInternalDartSource,
      _$populateGenerateConfigParser,
      _$parseGenerateConfigResult,
    ),
    SimpleConfigCommand(
      'generate-website',
      generateWebsite,
      _$populateGenerateWebsiteConfigParser,
      _$parseGenerateWebsiteConfigResult,
    ),
    SimpleConfigCommand(
      'generate-website-build',
      generateWebsiteBuild,
      _$populateGenerateWebsiteConfigParser,
      _$parseGenerateWebsiteConfigResult,
    ),
    SimpleCommand('generate-website-merge', generateWebsiteMerge),
    SimpleCommand('generate-website-serve', generateWebsiteServe),
    SimpleCommand('generate-apple-scaffold', generateAppleScaffold),
  ];
}

@CliOptions()
class GenerateConfig implements _GenerateCommonConfig {
  @override
  @CliOption(defaultsTo: false)
  final bool setExitIfChanged;
  @override
  final bool coverage;

  const GenerateConfig({
    required this.setExitIfChanged,
    required this.coverage,
  });
}

@CliOptions()
class GeneratePackageConfig implements _GenerateCommonConfig {
  @override
  @CliOption(defaultsTo: false)
  final bool setExitIfChanged;
  @CliOption(convert: convertConfigPackage)
  final String package;
  @override
  final bool coverage;
  const GeneratePackageConfig({
    required this.setExitIfChanged,
    required this.package,
    required this.coverage,
  });
}

@CliOptions()
class GenerateIntegratePackageConfig implements _GenerateCommonConfig {
  @override
  @CliOption(defaultsTo: false)
  final bool setExitIfChanged;
  @CliOption(convert: convertConfigPackage)
  final String package;
  @override
  final bool coverage;
  @CliOption(defaultsTo: false)
  final bool includeOhos;
  @CliOption(defaultsTo: false)
  final bool skipCheckedInAppleScaffold;

  const GenerateIntegratePackageConfig({
    required this.setExitIfChanged,
    required this.package,
    required this.coverage,
    required this.includeOhos,
    required this.skipCheckedInAppleScaffold,
  });
}

@CliOptions()
class GenerateWebsiteConfig {
  final bool coverage;

  const GenerateWebsiteConfig({required this.coverage});
}

abstract interface class _GenerateCommonConfig {
  bool get setExitIfChanged;
  bool get coverage;
}

Future<void> generateInternal(GenerateConfig config) async {
  await generateInternalCaliveneExamplePureDart(config);
  await generateInternalRust(config);
  await generateInternalBookHelp(config);
  await generateInternalDartSource(config);
  await generateInternalBuildRunner(config);
  await generateInternalReadme(config);
  await generateInternalCargokitCopies(config);
}

Future<void> generateInternalCargokitCopies(GenerateConfig config) async {
  await _wrapMaybeSetExitIfChanged(config, syncCargokitCopies);
}

Future<void> generateInternalCaliveneExamplePureDart(
  GenerateConfig config,
) async {
  await _wrapMaybeSetExitIfChanged(config, () async {
    await calivene_example_pure_dart_generator.generate();
  });
}

Future<void> generateInternalDartSource(GenerateConfig config) async {
  await _wrapMaybeSetExitIfChanged(config, () async {
    final temporaryDirectory = await Directory.systemTemp.createTemp(
      'calivene_dart_sdk_',
    );
    try {
      final sdk = path.join(temporaryDirectory.path, 'sdk');
      final localGitEnvironment = await runCommand(
        'git',
        ['rev-parse', '--local-env-vars'],
        shell: false,
        silent: true,
      );
      final localGitKeys = localGitEnvironment.stdout.trim().split(
        RegExp(r'\s+'),
      );
      await runCommand(
        'git',
        [
          'clone',
          '--depth',
          '1',
          '--filter=blob:none',
          '--sparse',
          '--branch',
          '3.14.0',
          'https://github.com/dart-lang/sdk.git',
          sdk,
        ],
        shell: false,
        removedParentEnvKeys: localGitKeys,
      );
      await runCommand(
        'git',
        ['sparse-checkout', 'set', 'runtime/include'],
        pwd: sdk,
        shell: false,
        removedParentEnvKeys: localGitKeys,
      );
      await copyPath(
        path.join(sdk, 'runtime', 'include'),
        path.join(exec.pwd!, 'runtime', 'src', 'dart_api'),
      );
    } finally {
      await temporaryDirectory.delete(recursive: true);
    }
  });
}

Future<void> generateInternalRust(GenerateConfig config) async {
  await _wrapMaybeSetExitIfChanged(config, () async {
    for (final package in kDartPackages) {
      await runPubGetIfNotRunYet(package);
    }

    await executeCaliveneCodegen(
      'internal-generate',
      relativePwd: kRustRootPackage,
      coverage: config.coverage,
      coverageName: 'GenerateInternalRust',
      // cbindgen expands macros with rustc -Zunpretty=expanded.
      toolchain: kCodegenNightly,
    );
  });
}

Future<void> generateInternalBookHelp(GenerateConfig config) async {
  await _wrapMaybeSetExitIfChanged(config, () async {
    for (final (cmd, extraArgs) in [
      ('', ''),
      ('generate', ''),
      ('create', ''),
      ('integrate', ''),
      ('build-web', '--dart-root ${exec.pwd}examples/pure_dart'),
    ]) {
      final resp = await executeCaliveneCodegen(
        '$cmd $extraArgs --help',
        relativePwd: kRustRootPackage,
        coverage: config.coverage,
        coverageName: 'GenerateInternalBookHelp',
        extraEnv: {'RUST_LOG': 'error'},
      );
      File(
        '${exec.pwd}website/docs/generated/_calivene-codegen-command-${cmd.isEmpty ? "main" : cmd}.mdx',
      ).writeAsStringSync(
        '```\n${normalizeBookHelpForTesting(resp.stdout)}```\n',
      );
    }
  });
}

String normalizeBookHelpForTesting(String text) {
  final windowsUsage = RegExp(r'^Usage: calivene_codegen\.exe ');
  return text
      .split('\n')
      .map(
        (line) => line.trimRight().replaceFirst(
          windowsUsage,
          'Usage: calivene_codegen ',
        ),
      )
      .join('\n');
}

Future<void> generateInternalReadme(GenerateConfig config) async {
  await _wrapMaybeSetExitIfChanged(config, () async {
    final rootPath = exec.pwd;
    // The generated MDX prelude uses LF, including on CRLF checkouts.
    final readmeText = File('${rootPath}README.md')
        .readAsStringSync()
        .replaceAll('\r\n', '\n');

    final changelogText = File('${rootPath}CHANGELOG.md').readAsStringSync();
    for (final package in kDartPublishedPackages) {
      _writeGeneratedDocumentationFile(
        path: '$rootPath$package/CHANGELOG.md',
        text: changelogText,
      );
    }

    {
      const kPrelude = '''---
title: Introduction
hide_title: true
---

<!-- AUTO-GENERATED FILE - DO NOT EDIT -->

''';

      const repo = 'https://github.com/blueokanna/Calivene/blob/main';
      final websiteReadme = readmeText.replaceAllMapped(
        RegExp(r'\b(srcset|src)="website/misc/([^"\r\n]+)"'),
        (match) {
          final attribute = match[1] == 'srcset' ? 'srcSet' : 'src';
          return '$attribute={require("@site/misc/${match[2]}").default}';
        },
      );
      final text =
          kPrelude +
          websiteReadme.replaceAllMapped(RegExp(r'\]\(([^)]+)\)'), (match) {
            final target = match[1]!;
            if (target.startsWith('website/docs/')) {
              return '](./${target.substring('website/docs/'.length)})';
            }
            if (target.startsWith('website/static/')) {
              return '](../static/${target.substring('website/static/'.length)})';
            }
            if (Uri.parse(target).hasScheme || target.startsWith('#')) {
              return match[0]!;
            }
            return ']($repo/$target)';
          });
      File('${rootPath}website/docs/index.md').writeAsStringSync(text);
    }
  });
}

void _writeGeneratedDocumentationFile({
  required String path,
  required String text,
}) {
  if (FileSystemEntity.typeSync(path, followLinks: false) ==
      FileSystemEntityType.link) {
    Link(path).deleteSync();
  }

  File(path).writeAsStringSync(text);
}

Future<void> generateInternalBuildRunner(GenerateConfig config) async {
  await _wrapMaybeSetExitIfChanged(config, () async {
    await withBuildCliEnabled(
      repoRootPath: exec.pwd!,
      action: () async {
        for (final package in kDartBuildRunnerPackages) {
          await runPubGetIfNotRunYet(package);
          await exec('dart run build_runner build', relativePwd: package);
          await exec('dart format .', relativePwd: package);
        }
      },
    );
  });
}

Future<void> generateRunCaliveneCodegenCommandGenerate(
  GeneratePackageConfig config,
) async {
  await _wrapMaybeSetExitIfChanged(config, () async {
    await runPubGetIfNotRunYet(config.package);
    print("generating with ${config.package}");
    await executeCaliveneCodegen(
      'generate',
      relativePwd: config.package,
      coverage: config.coverage,
      coverageName: 'GenerateRunCaliveneCodegenCommandGenerate',
    );
    await _formatPackageAfterGenerate(config.package);
  });
}

Future<void> _formatPackageAfterGenerate(String package) async {
  switch (package) {
    case 'examples/pure_dart':
      await exec('dart format lib test benchmark', relativePwd: package);
    default:
      await exec('dart format .', relativePwd: package);
  }
  final rustPackage = '$package/rust';
  if (kRustPackages.contains(rustPackage)) {
    await executeRustFormat(pwd: path.join(exec.pwd!, rustPackage));
  }
}

Future<void> generateAppleScaffold() async {
  if (!Platform.isMacOS) {
    throw StateError(
      'generate-apple-scaffold requires macOS because Flutter only generates Apple scaffolds on macOS.',
    );
  }

  await wrapMaybeSetExitIfChangedRaw(true, () async {
    for (final package in integrateAppleScaffoldSourceOfTruthPackages()) {
      await generateRunCaliveneCodegenCommandIntegrate(
        generateAppleScaffoldPackageConfig(package),
      );
    }
  });
}

GenerateIntegratePackageConfig generateAppleScaffoldPackageConfig(
  String package,
) => GenerateIntegratePackageConfig(
  setExitIfChanged: false,
  package: package,
  coverage: false,
  includeOhos: false,
  skipCheckedInAppleScaffold: true,
);

Future<void> generateRunCaliveneCodegenCommandIntegrate(
  GenerateIntegratePackageConfig config,
) async {
  await _wrapMaybeSetExitIfChanged(
    config,
    extraArgs: integrateDiffExclusionArgs(
      config.package,
      needCompareOhos: config.includeOhos,
    ),
    () async {
      final dirPackage = path.join(exec.pwd!, config.package);

      // Use temp dir within the repo. If use system-wide temp directory,
      // may see "OS Error: Cross-device link, errno = 18" and cannot use the
      // cheap "move directory" operation.
      final dirTemp = path.join(
        exec.pwd!,
        'target',
        'GenerateRunCaliveneCodegenCommandIntegrate',
        randomTempDirName(),
      );
      print('Pick temporary directory: $dirTemp');
      await Directory(dirTemp).create(recursive: true);
      final dirTempOriginal = path.join(dirTemp, 'original');

      // We move instead of delete folder for extra safety of this script
      if (await Directory(dirPackage).exists()) {
        await Directory(dirPackage).rename(dirTempOriginal);
      }

      final recipe = _integrateRecipeForPackage(config.package);
      final packageName = path.basename(config.package);
      final backendArgs = _integrateBackendArgs(recipe.backend);

      try {
        switch (recipe.recipe) {
          case IntegrateExampleRecipe.createApp:
            await executeCaliveneCodegen(
              'create $packageName --local$backendArgs',
              relativePwd: 'examples',
              coverage: config.coverage,
              coverageName: 'GenerateRunCaliveneCodegenCommandIntegrate',
              extraEnv: {_kRefreshCargoLockOrderingEnv: '1'},
            );

          case IntegrateExampleRecipe.integrateApp:
            await exec(
              flutterCreateCommandForIntegrateForTesting(
                packageName: packageName,
                includeOhos: config.includeOhos,
              ),
              relativePwd: 'examples',
            );
            await executeCaliveneCodegen(
              'integrate --local$backendArgs',
              relativePwd: config.package,
              coverage: config.coverage,
              coverageName: 'GenerateRunCaliveneCodegenCommandIntegrate',
              extraEnv: {_kRefreshCargoLockOrderingEnv: '1'},
            );
          case IntegrateExampleRecipe.createPlugin:
            await executeCaliveneCodegen(
              'create --local --template plugin $packageName$backendArgs',
              relativePwd: 'examples',
              coverage: config.coverage,
              coverageName: 'GenerateRunCaliveneCodegenCommandIntegrate',
              extraEnv: {_kRefreshCargoLockOrderingEnv: '1'},
            );
        }

        if (!config.skipCheckedInAppleScaffold) {
          await applyCheckedInAppleScaffoldSourceOfTruth(
            package: config.package,
            generatedPackageDir: dirPackage,
          );
        }
        if (!config.includeOhos) {
          await preserveCheckedInOhosScaffold(
            package: config.package,
            originalPackageDir: dirTempOriginal,
            generatedPackageDir: dirPackage,
          );
        }
        final isPlugin = recipe.recipe == IntegrateExampleRecipe.createPlugin;
        final appDir = isPlugin ? path.join(dirPackage, 'example') : dirPackage;
        if (!config.skipCheckedInAppleScaffold &&
            recipe.backend == IntegrateExampleBackend.cargokit) {
          ensureMacosPodIncludes(appDir);
        }
        // Flutter creates fresh manifests with its own default versions. This
        // step only targets repository fixtures, never an integrated user app.
        synchronizeExampleVersions(
          packageRoot: dirPackage,
          isPlugin: isPlugin,
          version: kCaliveneRuntimeVersion,
        );
        preserveOhosCompatibleDesign(
          package: isPlugin ? '${config.package}/example' : config.package,
          generatedPackageDir: appDir,
        );
        preserveIntegratePubspecLocks(
          originalPackageDir: dirTempOriginal,
          generatedPackageDir: dirPackage,
        );
        const launchImages = 'ios/Runner/Assets.xcassets/LaunchImage.imageset';
        for (final subdir in [
          '',
          'example',
          'rust_builder',
          launchImages,
          'example/$launchImages',
        ]) {
          final generatedDir = Directory(path.join(dirPackage, subdir));
          if (!generatedDir.existsSync()) continue;
          for (final name in ['README.md', 'README.zh-CN.md']) {
            final original = File(path.join(dirTempOriginal, subdir, name));
            if (original.existsSync()) {
              original.copySync(path.join(generatedDir.path, name));
            }
          }
        }
        normalizePubspecFiles(packageRoot: dirPackage);
        if (isPlugin) normalizePubspecFiles(packageRoot: appDir);
        await runPubGet(config.package, kDartModeOfPackage[config.package]!);
        if (File(path.join(dirPackage, 'example', 'pubspec.yaml'))
            .existsSync()) {
          await runPubGet(
            path.join(config.package, 'example'),
            DartMode.flutter,
          );
        }
        await executeCaliveneCodegen(
          'generate',
          relativePwd: config.package,
          coverage: false,
          coverageName: 'GenerateRunCaliveneCodegenCommandIntegrateFinal',
        );
        await _formatPackageAfterGenerate(config.package);
        if (config.includeOhos) {
          await restoreOriginalPackageWithGeneratedOhosScaffold(
            package: config.package,
            originalPackageDir: dirTempOriginal,
            generatedPackageDir: dirPackage,
            temporaryDirectory: dirTemp,
          );
        }
      } catch (_) {
        if (config.includeOhos && Directory(dirTempOriginal).existsSync()) {
          await restoreOriginalPackageAfterFailedOhosGeneration(
            originalPackageDir: dirTempOriginal,
            generatedPackageDir: dirPackage,
            temporaryDirectory: dirTemp,
          );
        }
        rethrow;
      }

      // move back compilation cache to speed up future usage
      // for (final subPath in ['build', 'rust/target']) {
      //   await _renameDirIfExists(
      //       path.join(dirTempOriginal, subPath), path.join(dirPackage, subPath));
      // }
    },
  );
}

String flutterCreateCommandForIntegrateForTesting({
  required String packageName,
  required bool includeOhos,
}) =>
    'flutter create $packageName'
    '${includeOhos ? ' --platforms $_kFlutterCreatePlatformsWithOhos' : ''}';

IntegrateExamplePackage _integrateRecipeForPackage(String package) {
  for (final config in kDartExampleIntegratePackageConfigs) {
    if (config.package == package) return config;
  }

  throw Exception('Do not know how to handle package $package');
}

String _integrateBackendArgs(IntegrateExampleBackend backend) {
  return switch (backend) {
    IntegrateExampleBackend.cargokit => '',
    IntegrateExampleBackend.nativeAssets =>
      ' --integration-backend native-assets',
  };
}

Future<RunCommandOutput> executeCaliveneCodegen(
  String cmd, {
  required String relativePwd,
  required bool coverage,
  String? installedRoot,
  required String coverageName,
  String? toolchain,
  Map<String, String>? extraEnv,
}) async {
  if (installedRoot != null) {
    assert(!coverage);
    final executable = Platform.isWindows
        ? 'calivene_codegen.exe'
        : 'calivene_codegen';
    return await runCommand(
      path.join(installedRoot, 'bin', executable),
      cmd.split(' '),
      pwd: path.join(exec.pwd!, relativePwd),
      env: extraEnv,
      shell: false,
    );
  } else {
    final outputCodecovPath = '${getCoverageDir(coverageName)}/codecov.json';
    final toolchainPrefix = toolchain == null ? '' : '+$toolchain ';
    final run = coverage
        ? 'llvm-cov run --codecov --output-path "$outputCodecovPath"'
        : 'run';
    final ans = await exec(
      'cargo $toolchainPrefix$run --manifest-path "${exec.pwd}Cargo.toml" '
      '$kCodegenCargoFlags -- $cmd',
      relativePwd: relativePwd,
      extraEnv: {'RUST_BACKTRACE': '1', ...?extraEnv},
    );
    if (coverage) transformCodecovReport(outputCodecovPath);
    return ans;
  }
}

// Future<void> _renameDirIfExists(String src, String dst) async {
//   if (!await Directory(src).exists()) return;
//   await Directory(src).rename(dst);
// }

Future<void> _wrapMaybeSetExitIfChanged(
  _GenerateCommonConfig config,
  Future<void> Function() inner, {
  String? extraArgs,
}) async {
  await wrapMaybeSetExitIfChangedRaw(
    config.setExitIfChanged,
    inner,
    extraArgs: extraArgs,
  );
}

Future<void> _normalizeGeneratedOutputBeforeDiff() async {
  normalizePubspecs(repoRootPath: exec.pwd!, packages: kDartModeOfPackage.keys);
}

Future<void> wrapMaybeSetExitIfChangedRaw(
  bool enable,
  Future<void> Function() inner, {
  String? extraArgs,
}) async {
  // Before actually executing anything, check whether git repository is already dirty
  await _maybeSetExitIfChanged(
    enable,
    extraArgs: extraArgs,
    phase: _GitDiffPhase.before,
  );
  await inner();
  await _normalizeGeneratedOutputBeforeDiff();
  // The real check
  await _maybeSetExitIfChanged(
    enable,
    extraArgs: extraArgs,
    phase: _GitDiffPhase.after,
  );
}

Future<void> _maybeSetExitIfChanged(
  bool enable, {
  String? extraArgs,
  required _GitDiffPhase phase,
}) async {
  if (enable) {
    final command = 'git diff --exit-code ${extraArgs ?? ""}';
    final output = await _executeGitDiff(command);
    _handleGitDiffResult(
      command: command,
      output: output,
      phase: phase,
      isCi: _isCi(),
    );
  }
}

void _handleGitDiffResult({
  required String command,
  required RunCommandOutput output,
  required _GitDiffPhase phase,
  required bool isCi,
}) {
  switch (_classifyGitDiffExitCode(output.exitCode)) {
    case _GitDiffResult.clean:
      return;
    case _GitDiffResult.dirty:
      if (phase == _GitDiffPhase.before) {
        print(
          'Warning: working tree is already dirty before running the command; continuing anyway.',
        );
        return;
      }
      throw Exception(
        'Failed to check working tree after command: `$command` exited with ${output.exitCode}. Working tree changed.',
      );
    case _GitDiffResult.unavailable:
      if (!isCi) {
        print(
          'Warning: cannot check working tree cleanliness because git metadata is unavailable; continuing anyway.',
        );
        return;
      }
      throw Exception(
        'Failed to check working tree cleanliness: `$command` exited with ${output.exitCode}.',
      );
  }
}

Future<RunCommandOutput> _executeGitDiff(String command) =>
    exec(command, checkExitCode: false);

_GitDiffResult _classifyGitDiffExitCode(int exitCode) {
  if (exitCode == 0) return _GitDiffResult.clean;
  if (exitCode == 1) return _GitDiffResult.dirty;
  return _GitDiffResult.unavailable;
}

bool _isCi({Map<String, String>? environment}) {
  final effectiveEnvironment = environment ?? Platform.environment;
  final ciRaw = effectiveEnvironment['CI']?.toLowerCase();
  return effectiveEnvironment['GITHUB_ACTIONS'] == 'true' ||
      (ciRaw != null && ciRaw != 'false' && ciRaw != '0');
}

enum _GitDiffPhase { before, after }

enum _GitDiffResult { clean, dirty, unavailable }

String classifyGitDiffExitCodeForTesting(int exitCode) =>
    _classifyGitDiffExitCode(exitCode).name;

void handleGitDiffResultForTesting({
  String command = 'git diff --exit-code',
  required int exitCode,
  required bool isBefore,
  required bool isCi,
}) => _handleGitDiffResult(
  command: command,
  output: RunCommandOutput(stdout: '', stderr: '', exitCode: exitCode),
  phase: isBefore ? _GitDiffPhase.before : _GitDiffPhase.after,
  isCi: isCi,
);

bool isCiForTesting(Map<String, String> environment) =>
    _isCi(environment: environment);

Future<void> generateWebsite(GenerateWebsiteConfig config) async {
  await generateWebsiteBuild(config);
  await generateWebsiteMerge();
}

Future<void> generateWebsiteBuild(GenerateWebsiteConfig config) async {
  await exec('yarn install --frozen-lockfile', relativePwd: 'website');
  await exec('yarn build', relativePwd: 'website');

  await executeCaliveneCodegen(
    'build-web --release',
    relativePwd: 'examples/gallery',
    coverage: config.coverage,
    coverageName: 'GenerateWebsiteBuild',
  );
  await exec(
    'flutter build web '
    '--base-href /Calivene/demo/ '
    // Pwa seems to have conflict with the enable-threads.js hack
    // enable-threads.js: https://github.com/orgs/community/discussions/13309
    '--pwa-strategy none',
    relativePwd: 'examples/gallery',
  );

  await exec('mdbook build .', relativePwd: 'website/v1_mdbook');
}

const _kWebsiteDir = 'website/merged_target/Calivene';

Future<void> generateWebsiteMerge() async {
  await exec('rm -rf website/merged_target');
  await exec('mkdir -p website/merged_target');

  await exec('cp -r website/build/ $_kWebsiteDir');

  await exec('cp -r website/v1_mdbook/book/ $_kWebsiteDir/v1');

  await exec('rm $_kWebsiteDir/demo.html');
  await exec('mkdir $_kWebsiteDir/demo');
  await exec('cp -r examples/gallery/build/web/* $_kWebsiteDir/demo');
  await exec('rm $_kWebsiteDir/demo/pkg/.gitignore');
  await exec(
    'cp ${exec.pwd}website/build/demo.html ${exec.pwd}$_kWebsiteDir/demo/index.html',
  );
  // _generateWebsiteMergeDemoIndexHtml();

  await exec('ls -al $_kWebsiteDir ; ls -al $_kWebsiteDir/demo');
}

// TODO rm
// void _generateWebsiteMergeDemoIndexHtml() {
//   // https://docs.flutter.dev/deployment/web#hostelement
//   const headCode = '''
//   <script src="enable-threads.js"></script>
//   <script src="flutter.js" defer></script>
//   ''';
//   const bodyCode = '''
//     <script>
//       window.addEventListener("load", function (ev) {
//         _flutter.loader.loadEntrypoint({
//           onEntrypointLoaded: async function(engineInitializer) {
//             let appRunner = await engineInitializer.initializeEngine({
//               // Pass a reference to "div#flutter_host" into the Flutter engine.
//               hostElement: document.querySelector("#flutter_host")
//             });
//             await appRunner.runApp();
//           }
//         });
//       });
//     </script>
//   ''';
//
//   final htmlDocusaurus =
//       File('${exec.pwd}/website/build/demo/index.html').readAsStringSync();
//   final ans = htmlDocusaurus
//       .replaceFirst('</head>', '$headCode</head>')
//       .replaceFirst('</body>', '$bodyCode</body>');
//   File('${exec.pwd}/$_kWebsiteDir/demo/index.html').writeAsStringSync(ans);
// }

Future<void> generateWebsiteServe() async {
  await exec(
    'python -m http.server 8765',
    relativePwd: 'website/merged_target',
  );
}
