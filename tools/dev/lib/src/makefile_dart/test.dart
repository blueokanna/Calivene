// ignore_for_file: avoid_print

import 'dart:convert';
import 'dart:io';

import 'package:args/command_runner.dart';
import 'package:build_cli_annotations/build_cli_annotations.dart';
import 'package:calivene_internal/src/commands/test_web_command.dart';
import 'package:calivene_internal/src/dart_web_test_utils/run_test.dart';
import 'package:calivene_internal/src/makefile_dart/consts.dart';
import 'package:calivene_internal/src/makefile_dart/generate.dart';
import 'package:calivene_internal/src/makefile_dart/misc.dart';
import 'package:calivene_internal/src/makefile_dart/post_release.dart';
import 'package:calivene_internal/src/makefile_dart/quickstart_smoke.dart';
import 'package:calivene_internal/src/makefile_dart/release.dart';
import 'package:calivene_internal/src/misc/dart_sanitizer_tester/runner.dart'
    as dart_sanitizer_tester;
import 'package:calivene_internal/src/utils/codecov_transformer.dart';
import 'package:calivene_internal/src/utils/makefile_dart_infra.dart';
import 'package:meta/meta.dart';
import 'package:retry/retry.dart';
import 'package:calivene_config/calivene_config.dart';

part 'test.g.dart';

List<Command<void>> createCommands() {
  return [
    SimpleConfigCommand(
      'test-mimic-quickstart',
      testMimicQuickstart,
      _$populateTestMimicQuickstartConfigParser,
      _$parseTestMimicQuickstartConfigResult,
    ),
    SimpleCommand(
      'test-build-runner-preservation',
      testBuildRunnerPreservation,
    ),
    SimpleCommand('test-upgrade', testUpgrade),
    SimpleConfigCommand(
      'test-rust',
      testRust,
      _$populateTestRustConfigParser,
      _$parseTestRustConfigResult,
    ),
    SimpleConfigCommand(
      'test-rust-package',
      testRustPackage,
      _$populateTestRustPackageConfigParser,
      _$parseTestRustPackageConfigResult,
    ),
    SimpleConfigCommand(
      'test-dart-native',
      testDartNative,
      _$populateTestDartNativeConfigParser,
      _$parseTestDartNativeConfigResult,
    ),
    SimpleConfigCommand(
      'test-dart-web',
      testDartWeb,
      _$populateTestDartWebConfigParser,
      _$parseTestDartWebConfigResult,
    ),
    SimpleConfigCommand(
      'test-dart-valgrind',
      testDartValgrind,
      _$populateTestDartConfigParser,
      _$parseTestDartConfigResult,
    ),
    SimpleConfigCommand(
      'test-dart-sanitizer',
      testDartSanitizer,
      _$populateTestDartSanitizerConfigParser,
      _$parseTestDartSanitizerConfigResult,
    ),
    SimpleConfigCommand(
      'test-flutter-native',
      testFlutterNative,
      _$populateTestFlutterConfigParser,
      _$parseTestFlutterConfigResult,
    ),
    SimpleConfigCommand(
      'test-flutter-web',
      testFlutterWeb,
      _$populateTestFlutterWebConfigParser,
      _$parseTestFlutterWebConfigResult,
    ),
    SimpleConfigCommand(
      'test-flutter-quickstart-smoke',
      testFlutterQuickstartSmoke,
      _$populateTestFlutterQuickstartSmokeConfigParser,
      _$parseTestFlutterQuickstartSmokeConfigResult,
    ),
  ];
}

@CliOptions()
class TestConfig {
  const TestConfig();
}

@CliOptions()
class TestMimicQuickstartConfig {
  @CliOption(defaultsTo: IntegrateExampleBackend.cargokit)
  final IntegrateExampleBackend integrationBackend;

  const TestMimicQuickstartConfig({required this.integrationBackend});
}

@CliOptions()
class TestRustConfig {
  final bool updateGoldens;
  final bool coverage;

  const TestRustConfig({required this.updateGoldens, required this.coverage});
}

@CliOptions()
class TestRustPackageConfig {
  final String package;
  final bool updateGoldens;
  final bool coverage;

  const TestRustPackageConfig({
    required this.package,
    required this.updateGoldens,
    required this.coverage,
  });
}

@CliOptions()
class TestDartConfig {
  @CliOption(convert: convertConfigPackage)
  final String package;

  const TestDartConfig({required this.package});
}

@CliOptions()
class TestDartWebConfig {
  @CliOption(convert: convertConfigPackage)
  final String package;
  final bool wasm;

  const TestDartWebConfig({required this.package, required this.wasm});
}

@CliOptions()
class TestDartNativeConfig {
  @CliOption(convert: convertConfigPackage)
  final String package;
  final bool coverage;
  @CliOption(defaultsTo: false)
  final bool checkClean;

  const TestDartNativeConfig({
    required this.package,
    required this.coverage,
    required this.checkClean,
  });
}

enum Sanitizer { asan, msan, lsan, tsan }

@CliOptions()
class TestDartSanitizerConfig {
  @CliOption(convert: convertConfigPackage)
  final String package;
  final bool useLocalSanitizedDartBinary;
  final Sanitizer sanitizer;

  const TestDartSanitizerConfig({
    required this.package,
    required this.useLocalSanitizedDartBinary,
    required this.sanitizer,
  });
}

@CliOptions()
class TestFlutterConfig {
  final String? flutterTestArgs;
  @CliOption(convert: convertConfigPackage)
  final String package;

  const TestFlutterConfig({this.flutterTestArgs, required this.package});
}

@CliOptions()
class TestFlutterWebConfig {
  @CliOption(convert: convertConfigPackage)
  final String package;
  final bool coverage;
  final bool wasm;

  const TestFlutterWebConfig({
    required this.package,
    required this.coverage,
    required this.wasm,
  });
}

@CliOptions()
class TestFlutterQuickstartSmokeConfig {
  @CliOption(convert: convertConfigPackage)
  final String package;
  final QuickstartSmokeTarget target;
  final String? deviceId;

  const TestFlutterQuickstartSmokeConfig({
    required this.package,
    required this.target,
    this.deviceId,
  });
}

Future<void> testMimicQuickstart(TestMimicQuickstartConfig config) =>
    MimicQuickstartTester(integrationBackend: config.integrationBackend).test();

class MimicQuickstartTester {
  final bool coverage;
  final IntegrateExampleBackend integrationBackend;
  final String? installedRoot;
  // CargoKit repeats the app name three times in the MSVC linker path.
  final String _packageName = 'app_${pid.toRadixString(36)}';

  MimicQuickstartTester({
    this.coverage = false,
    this.integrationBackend = IntegrateExampleBackend.cargokit,
    this.installedRoot,
  });

  Future<void> test({String? expectedVersion}) async {
    _prepareDir();
    try {
      await _quickstartStepCreate(codegenRoot: installedRoot);
      await _quickstartStepModify();
      await _quickstartStepGenerate();
      if (expectedVersion != null) {
        await verifyQuickstartDependencies(
          Directory(_baseDir),
          expectedVersion,
        );
      }
      await _quickstartStepRun();
    } finally {
      await _cleanup();
    }
  }

  void _prepareDir() {
    Directory('${exec.pwd}examples').createSync(recursive: true);
    if (FileSystemEntity.typeSync(_baseDir, followLinks: false) !=
        FileSystemEntityType.notFound) {
      throw StateError('Quickstart project already exists at $_baseDir');
    }
  }

  Future<void> _cleanup() async {
    final project = Directory(_baseDir);
    if (await project.exists()) await project.delete(recursive: true);
  }

  String get _relativeDir => 'examples/$_packageName';
  String get _baseDir => '${exec.pwd}$_relativeDir/';

  Future<void> _quickstartStepCreate({required String? codegenRoot}) async {
    await executeCaliveneCodegen(
      [
        'create',
        _packageName,
        '--skip-fvm-install',
        if (codegenRoot == null) '--local',
        if (_mimicQuickstartBackendArg.isNotEmpty) _mimicQuickstartBackendArg,
      ].join(' '),
      relativePwd: 'examples',
      coverage: coverage,
      installedRoot: codegenRoot,
      coverageName: 'MimicQuickstartStepCreate',
    );

    // Older releases may create a crate that inherits the repository workspace.
    final manifest = '${_baseDir}rust/Cargo.toml';
    if (!decodeToml(File(manifest).readAsStringSync())
        .containsKey('workspace')) {
      simpleReplaceFile(manifest, '[lib]', '[workspace]\n\n[lib]');
    }
  }

  Future<void> _quickstartStepRun() async {
    final String deviceId;
    if (Platform.isWindows) {
      deviceId = 'windows';
    } else if (Platform.isMacOS) {
      deviceId = 'macos';
    } else if (Platform.isLinux) {
      deviceId = 'linux';
    } else {
      throw UnimplementedError();
    }

    await flutterIntegrationTestRaw(
      flutterTestArgs: '--device-id $deviceId',
      relativePwd: _relativeDir,
    );
  }

  Future<void> _quickstartStepModify() async {
    const kExtraRustSrc =
        '''pub fn hello(a: String) -> String { a.repeat(2) }''';
    final extraDartTestPrelude =
        '''
    import 'package:$_packageName/src/rust/api/simple.dart';
    ''';
    const kExtraDartTestBody = '''
  testWidgets('Can call the new function', (WidgetTester tester) async {
    var result = await hello(a: "Hi");
    expect(result, 'HiHi');
  });
  ''';

    final pathRustSrc = '${_baseDir}rust/src/api/simple.rs';
    final pathDartTest = '${_baseDir}integration_test/simple_test.dart';

    simpleActFile(pathRustSrc, (x) => x + kExtraRustSrc);
    simpleActFile(pathDartTest, (x) => extraDartTestPrelude + x);
    simpleReplaceFile(
      pathDartTest,
      'testWidgets(',
      '$kExtraDartTestBody\ntestWidgets(',
    );

    for (final path in [pathRustSrc, pathDartTest]) {
      print('path=$path content=${File(path).readAsStringSync()}');
    }
  }

  Future<void> _quickstartStepGenerate() async {
    await executeCaliveneCodegen(
      'generate --skip-fvm-install',
      relativePwd: _relativeDir,
      coverage: coverage,
      coverageName: 'MimicQuickstartStepGenerate',
      installedRoot: installedRoot,
    );
  }

  String get _mimicQuickstartBackendArg {
    return switch (integrationBackend) {
      IntegrateExampleBackend.cargokit => '',
      IntegrateExampleBackend.nativeAssets =>
        '--integration-backend native-assets',
    };
  }
}

Future<void> verifyQuickstartDependencies(
  Directory project,
  String version,
) async {
  final pub = decodeYaml(
    File('${project.path}/pubspec.lock').readAsStringSync(),
  );
  final dart = pub['packages'][kRustPackageName];
  if (dart == null ||
      dart['source'] != 'hosted' ||
      dart['description']['url'] != 'https://pub.dev' ||
      dart['version'] != version) {
    throw StateError(
      'Expected hosted calivene $version in pubspec.lock, got $dart',
    );
  }
  final args = ['metadata', '--format-version', '1', '--locked'];
  final result = await Process.run(
    'cargo',
    args,
    workingDirectory: '${project.path}/rust',
  );
  if (result.exitCode != 0) {
    throw ProcessException(
      'cargo',
      args,
      result.stderr.toString(),
      result.exitCode,
    );
  }
  final cargo = jsonDecode(result.stdout as String) as Map<String, dynamic>;
  final packages = (cargo['packages'] as List).where(
    (p) => p['name'] == kRustPackageName,
  );
  if (packages.length != 1 ||
      packages.single['version'] != version ||
      packages.single['source'] !=
          'registry+https://github.com/rust-lang/crates.io-index') {
    throw StateError(
      'Expected crates.io calivene $version in Cargo.lock, got $packages',
    );
  }
  print('Verified calivene $version in Cargo.lock and pubspec.lock');
}

Future<void> testBuildRunnerPreservation() async {
  await runPubGetIfNotRunYet('tools/dev');
  await exec(
    'dart test integration_test/build_runner_preservation_test.dart',
    relativePwd: 'tools/dev',
  );
}

Future<void> testUpgrade() async {
  final tester = MimicQuickstartTester(coverage: true);
  void checkVersion({required String expectVersion}) {
    print('checkVersion expectVersion=$expectVersion');

    final baseDir = tester._baseDir;

    final pubspecYaml = decodeYaml(
      File('${baseDir}pubspec.yaml').readAsStringSync(),
    );
    final dartVersion = pubspecYaml['dependencies']['calivene'];
    if (dartVersion != expectVersion) {
      throw Exception(
        'checkVersion failed. dartVersion=$dartVersion expectVersion=$expectVersion',
      );
    }

    final cargoToml = decodeToml(
      File('${baseDir}rust/Cargo.toml').readAsStringSync(),
    );
    final rustVersion = cargoToml['dependencies']['calivene'];
    if (rustVersion != '=$expectVersion') {
      throw Exception('rustVersion=$rustVersion expectVersion=$expectVersion');
    }
  }

  final newVersion = getCaliveneDartVersion();
  final oldVersion = await resolvePreviousCodegenVersion(newVersion);
  if (oldVersion == null) {
    print(
      'Upgrade test skipped because no earlier stable release includes codegen.',
    );
    return;
  }

  tester._prepareDir();
  final install = await quickstartStepInstall(
    CodegenInstallMode.cargoInstall,
    versionConstraint: '=$oldVersion',
  );
  try {
    await tester._quickstartStepCreate(codegenRoot: install.path);
    checkVersion(expectVersion: oldVersion);
    await tester._quickstartStepGenerate();
    checkVersion(expectVersion: newVersion);
  } finally {
    await install.delete(recursive: true);
    await tester._cleanup();
  }
}

Future<void> testRust(TestRustConfig config) async {
  for (final package in kRustPackages) {
    await testRustPackage(
      TestRustPackageConfig(
        package: package,
        updateGoldens: config.updateGoldens,
        coverage: config.coverage,
      ),
    );
  }
}

Future<void> testRustPackage(TestRustPackageConfig config) async {
  await runPubGetIfNotRunYet('examples/dart_minimal');
  await runPubGetIfNotRunYet('examples/pure_dart');
  print("testRustPackage ${config.package}");
  final isRootPackage = config.package == kRustRootPackage;
  final feature = getRustFeaturesOfPackage(config.package);
  final cargoArgs = isRootPackage
      ? '--workspace --all-features'
      : feature != null
      ? '--features $feature'
      : '';
  await exec('cargo build $cargoArgs', relativePwd: config.package);

  final outputCodecovPath = config.coverage && isRootPackage
      ? '${getCoverageDir('test_rust_package_$kRustPackageName')}/codecov.json'
      : null;
  final test = outputCodecovPath == null
      ? 'test'
      : 'llvm-cov --codecov --output-path "$outputCodecovPath"';
  await exec(
    'cargo $test $cargoArgs',
    relativePwd: config.package,
    extraEnv: {
      'CALIVENE_SKIP_GENERATE_CALIVENE_EXAMPLE_TEST': '1',
      if (config.updateGoldens) 'UPDATE_GOLDENS': '1',
      ...kEnvEnableRustBacktrace,
    },
  );

  if (outputCodecovPath != null) transformCodecovReport(outputCodecovPath);
}

Future<void> testDartNative(TestDartNativeConfig config) async {
  final enableRustCoverage =
      config.coverage && !kDartNonExamplePackages.contains(config.package);

  await withLlvmCovReport(
    relativeRustPwd: '${config.package}/rust',
    enable: enableRustCoverage,
    reportPath: '${getCoverageDir('rust')}/codecov.json',
    (rustEnvMap) async {
      await runPubGetIfNotRunYet(config.package);

      final dartMode = kDartModeOfPackage[config.package]!;

      var extraFlags = '';
      // native-assets experiment was stabilized in Dart 3.10, so we no longer need the flag
      // VM service is automatically enabled in Dart 3.10+ when running tests

      // extra check for e.g. #1807
      await wrapMaybeSetExitIfChangedRaw(config.checkClean, () async {
        await exec(
          '${_testCommand(dartMode)} $extraFlags ${config.coverage ? ' --coverage="coverage"' : ""}',
          relativePwd: config.package,
          extraEnv: {
            if (config.package == 'examples/pure_dart' ||
                config.package == 'examples/pure_dart_pde')
              ...kEnvEnableRustBacktrace,
            ...rustEnvMap,
          },
        );
      });
    },
  );

  if (config.coverage) {
    await _formatDartCoverage(package: config.package);
  }
}

// Native tests need core VM-service RPCs for coverage and forced GC.
// Keep their endpoint stable by avoiding asynchronous DDS startup.
String _testCommand(DartMode mode) => mode == DartMode.dart
    ? 'dart --enable-vm-service=0 --no-dds run test'
    : 'flutter test';

// Follow steps in https://github.com/taiki-e/cargo-llvm-cov#get-coverage-of-external-tests
Future<T> withLlvmCovReport<T>(
  Future<T> Function(Map<String, String> envMap) inner, {
  required bool enable,
  required String relativeRustPwd,
  required String reportPath,
}) async {
  if (!enable) {
    return await inner({});
  }

  // `--release`, since our dart tests by default build rust release libs
  const cargoLlvmCovCommonArgs = '--release';

  final rawEnvs = (await exec(
    'cargo llvm-cov show-env $cargoLlvmCovCommonArgs',
    relativePwd: relativeRustPwd,
  )).stdout;
  final envMap = Map.fromEntries(
    rawEnvs.trim().split('\n').map((line) {
      final m = RegExp(r"""^(\w+)=['"]?(.+?)['"]?$""").firstMatch(line)!;
      return MapEntry(m.group(1)!, m.group(2)!);
    }),
  );
  // For Dart 3.10+ native-assets hooks, pass RUSTFLAGS via NIX_CALIVENE_RUSTFLAGS
  // because hooks run in a semi-hermetic environment
  if (envMap.containsKey('RUSTFLAGS')) {
    envMap['NIX_CALIVENE_RUSTFLAGS'] = envMap['RUSTFLAGS']!;
  }
  print('envMap=$envMap');

  await exec(
    'cargo llvm-cov clean --workspace $cargoLlvmCovCommonArgs',
    relativePwd: relativeRustPwd,
    extraEnv: envMap,
  );

  final ans = await inner(envMap);

  await exec(
    'cargo llvm-cov report --codecov '
    '--output-path $reportPath '
    "--ignore-filename-regex '.*/examples/.*' "
    '$cargoLlvmCovCommonArgs',
    relativePwd: relativeRustPwd,
    extraEnv: envMap,
  );
  transformCodecovReport(reportPath);

  return ans;
}

// ref: https://github.com/rrousselGit/riverpod/blob/67d26d2a47a7351d6676012c44eb53dd6ff79787/scripts/coverage.sh#L10
// ref: https://github.com/mobxjs/mobx.dart/blob/52515a1d82f15a2b2eb48822d030647e217134cc/tool/coverage.sh#L12
Future<void> _formatDartCoverage({required String package}) async {
  await _installDartCoverage();

  final reportOn = '${exec.pwd}/dart';
  await exec(
    'dart pub global run coverage:format_coverage --check-ignore --lcov --in=coverage --out=${getCoverageDir('dart')}/lcov.info --packages=.dart_tool/package_config.json --report-on=$reportOn',
    relativePwd: package,
  );
}

Future<void> _installDartCoverage() async {
  await exec('dart pub global activate coverage');
}

String getCoverageDir(String lang) {
  final ans = '${exec.pwd}target/coverage/$lang';
  Directory(ans).createSync(recursive: true);
  return ans;
}

Future<void> testDartWeb(TestDartWebConfig config) async {
  await runPubGetIfNotRunYet(config.package);

  final package = config.package;
  if (package == 'dart') {
    await exec(
      'dart test -p chrome ${config.wasm ? "--compiler dart2wasm" : ""}',
      relativePwd: package,
      extraEnv: await _dartTestChromeExtraEnv(),
    );
  } else {
    final features = getRustFeaturesOfPackage(package);
    await executeTestWeb(
      TestWebConfig()
        ..entrypoint = '${exec.pwd}$package/test/dart_web_test_entrypoint.dart'
        ..rustFeatures = [?features]
        ..headless = true
        ..wasm = config.wasm,
    );
  }
}

Future<Map<String, String>?> _dartTestChromeExtraEnv() async {
  final customChromeExecutable = Platform.environment['CHROME_EXECUTABLE'];
  if (customChromeExecutable != null && customChromeExecutable.isNotEmpty) {
    return null;
  }

  final wrapperPath = await _dockerChromeWrapperPath();
  if (wrapperPath == null) return null;

  return {'CHROME_EXECUTABLE': wrapperPath};
}

/// ref https://github.com/dart-lang/sdk/blob/master/runtime/tools/valgrind.py
Future<void> testDartValgrind(TestDartConfig config) async {
  await exec('sudo apt install -y valgrind');
  await runPubGetIfNotRunYet(config.package);
  await exec(_dartValgrindCompileCommand(), relativePwd: config.package);

  final valgrindCommand =
      '${_dartValgrindCommand()} '
      '--leak-check=full '
      '--trace-children=yes '
      // Used for implicit null checks.
      '--ignore-ranges=0x000-0xFFF '
      // Valgrind crashes with the default level (2).
      '--vex-iropt-level=1';

  final output = await exec(
    '$valgrindCommand ${_dartValgrindOutputExecutablePath()}',
    relativePwd: config.package,
    extraEnv: kEnvEnableRustBacktrace,
  );

  checkValgrindOutput(
    stdout: output.stdout,
    stderr: output.stderr,
    exitCode: output.exitCode,
  );
}

String _dartValgrindCommand() =>
    'valgrind '
    '--suppressions=../../tools/dart_valgrind.supp '
    '--error-exitcode=1 '
    '--errors-for-leak-kinds=definite,indirect';

@visibleForTesting
String dartValgrindCommandForTesting() => _dartValgrindCommand();

String _dartValgrindCompileCommand() {
  return 'dart build cli '
      '-t test/dart_valgrind_test_entrypoint.dart '
      '-o ${_dartValgrindOutputDirectory()}';
}

@visibleForTesting
String dartValgrindCompileCommandForTesting() => _dartValgrindCompileCommand();

String _dartValgrindOutputDirectory() => 'build/valgrind_test_output/';

@visibleForTesting
String dartValgrindOutputDirectoryForTesting() =>
    _dartValgrindOutputDirectory();

String _dartValgrindOutputExecutablePath() {
  return 'build/valgrind_test_output/bundle/bin/dart_valgrind_test_entrypoint';
}

@visibleForTesting
String dartValgrindOutputExecutablePathForTesting() =>
    _dartValgrindOutputExecutablePath();

@visibleForTesting
void checkValgrindOutput({
  required String stdout,
  required String stderr,
  required int exitCode,
}) {
  if (exitCode != 0) {
    throw Exception('Valgrind failed with exit code $exitCode');
  }

  final output = '$stdout\n$stderr';
  const kDartAllTestsPassedStr = 'All tests passed!';
  if (!output.contains(kDartAllTestsPassedStr)) {
    throw Exception(
      'valgrind_util does not find "$kDartAllTestsPassedStr", thus dart test seems failed',
    );
  }

  const re = r'(?:definitely|indirectly) lost: (\d+) bytes';
  final matches = RegExp(re).allMatches(output).toList();
  if (![0, 2, 3].contains(matches.length)) {
    throw Exception('Invalid number of matches for `$re` (matches=$matches)');
  }

  for (final match in matches) {
    final lostBytes = int.parse(match.group(1)!);
    if (lostBytes != 0) {
      throw Exception(
        'There are some lost bytes, so the check fails. '
        'This may or may not be a problem. '
        'If you can confirm the lost bytes are reasonable, just change the checker script and let the check pass. '
        'line=${match.group(0)}',
      );
    }
  }
}

Future<void> testDartSanitizer(TestDartSanitizerConfig config) async =>
    await dart_sanitizer_tester.run(config);

Future<void> testFlutterNative(TestFlutterConfig config) async {
  await _runFlutterDoctor();
  await runPubGetIfNotRunYet(config.package);

  await flutterIntegrationTestRaw(
    relativePwd: config.package,
    flutterTestArgs: config.flutterTestArgs ?? '',
  );
}

Future<void> flutterIntegrationTestRaw({
  String flutterTestArgs = '',
  required String relativePwd,
}) async {
  const timeout = Duration(minutes: 20);
  await retry(
    () async => await exec(
      'flutter test integration_test/simple_test.dart --verbose --reporter=expanded $flutterTestArgs',
      relativePwd: relativePwd,
      timeout: timeout,
    ),
    maxAttempts: 3,
    onRetry: (e) => print(
      'ERROR when executing flutterIntegrationTestRaw, thus retry (exception=$e)',
    ),
  );
}

Future<void> testFlutterWeb(TestFlutterWebConfig config) async {
  await _runFlutterDoctor();
  await runPubGetIfNotRunYet(config.package);
  if (config.coverage) {
    await _installDartCoverage();
  }

  final buildWebPackage = resolveBuildWebPackage(config.package);
  await executeCaliveneCodegen(
    'build-web${config.coverage ? " --dart-coverage" : ""}',
    relativePwd: buildWebPackage,
    coverage: config.coverage,
    coverageName: 'TestFlutterWeb',
  );

  await exec(
    'flutter drive '
    '--driver=test_driver/integration_test.dart '
    '--target=integration_test/simple_test.dart '
    '-d web-server '
    '${await _flutterWebChromeBinaryArg()}'
    '${config.wasm ? '--wasm ' : ''}'
    '--verbose',
    relativePwd: config.package,
  );

  if (config.coverage) {
    await _formatDartCoverage(package: buildWebPackage);
  }
}

@visibleForTesting
String resolveBuildWebPackage(String package) =>
    kBuildWebPackageReplacer[package] ?? package;

Future<void> testFlutterQuickstartSmoke(
  TestFlutterQuickstartSmokeConfig config,
) async {
  const supportedPackages = {
    'examples/flutter_via_create',
    'examples/flutter_via_create_native_assets',
  };
  if (!supportedPackages.contains(config.package)) {
    throw Exception(
      'test-flutter-quickstart-smoke currently supports only '
      '${supportedPackages.map((package) => '`$package`').join(', ')}, '
      'but got `${config.package}`',
    );
  }

  await _runFlutterDoctor();
  await runPubGetIfNotRunYet(config.package);
  if (config.target == QuickstartSmokeTarget.web) {
    print('Building web wasm artifacts before quickstart smoke');
    await executeCaliveneCodegen(
      'build-web',
      relativePwd: config.package,
      coverage: false,
      coverageName: 'TestFlutterQuickstartSmoke',
    );
  }
  await runFlutterViaCreateQuickstartSmokeTest(
    package: config.package,
    target: config.target,
    deviceId: config.deviceId,
  );
}

Future<void> _runFlutterDoctor() async {
  if (Platform.environment['CALIVENE_SKIP_FLUTTER_DOCTOR'] == '1') {
    print('Skip flutter doctor because CALIVENE_SKIP_FLUTTER_DOCTOR=1');
    return;
  }

  await exec('flutter doctor -v');
}

Future<String> _flutterWebChromeBinaryArg() async {
  final chromeBinary = Platform.environment['CHROME_EXECUTABLE'];
  if (chromeBinary != null && chromeBinary.isNotEmpty) {
    return '--chrome-binary=${_shellEscapeArgument(chromeBinary)} ';
  }

  final wrapperPath = await _dockerChromeWrapperPath();
  return wrapperPath == null ? '' : '--chrome-binary=$wrapperPath ';
}

Future<String?> _dockerChromeWrapperPath() async {
  if (!File('/.dockerenv').existsSync()) return null;

  final wrapper = File('${Directory.systemTemp.path}/calivene-test-chrome.sh');
  if (!wrapper.existsSync()) {
    wrapper.writeAsStringSync('''
#!/bin/sh
exec /usr/bin/google-chrome --no-sandbox --disable-setuid-sandbox --disable-dev-shm-usage "\$@"
''');
    await exec('chmod 755 ${wrapper.path}');
  }

  return wrapper.path;
}

String _shellEscapeArgument(String value) => Platform.isWindows
    ? "'${value.replaceAll("'", "''")}'"
    : "'${value.replaceAll("'", r"'\''")}'";

const kEnvEnableRustBacktrace = {'RUST_BACKTRACE': 'full'};
