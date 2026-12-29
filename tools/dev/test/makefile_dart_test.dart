import 'dart:ffi' show Abi;
import 'dart:io';

import 'package:calivene_internal/src/calivene_example_pure_dart_generator/generator.dart';
import 'package:calivene_internal/src/makefile_dart/build.dart';
import 'package:calivene_internal/src/makefile_dart/build_cli.dart';
import 'package:calivene_internal/src/makefile_dart/consts.dart';
import 'package:calivene_internal/src/makefile_dart/generate.dart';
import 'package:calivene_internal/src/makefile_dart/generate_from_scratch.dart';
import 'package:calivene_internal/src/makefile_dart/lint.dart';
import 'package:calivene_internal/src/makefile_dart/post_release.dart';
import 'package:calivene_internal/src/makefile_dart/quickstart_smoke.dart';
import 'package:calivene_internal/src/makefile_dart/release.dart';
import 'package:calivene_internal/src/makefile_dart/released_version.dart'
    as released_version;
import 'package:calivene_internal/src/makefile_dart/test.dart';
import 'package:calivene_internal/src/misc/dart_sanitizer_tester/dart_sdk.dart';
import 'package:calivene_internal/src/misc/dart_sanitizer_tester/runner.dart';
import 'package:calivene_internal/src/misc/dart_sanitizer_tester/sanitizer.dart';
import 'package:path/path.dart' as path;
import 'package:test/test.dart';

void main() {
  test('known thread suppressions are limited to their TSAN entrypoints', () {
    for (final package in [
      'examples/pure_dart_pde',
      'examples/pure_dart',
      'examples/deliberate_bad',
      'examples/dart_minimal',
    ]) {
      for (final sanitizer in Sanitizer.values) {
        final environment = sanitizerEntrypointEnvironmentForTesting(
          package: package,
          sanitizer: sanitizer,
          environment: const {'TSAN_OPTIONS': 'halt_on_error=1'},
        );
        expect(
          Map.of(environment)..remove('LSAN_OPTIONS'),
          (package == 'examples/pure_dart_pde' ||
                      package == 'examples/pure_dart') &&
                  sanitizer == Sanitizer.tsan
              ? {
                  'TSAN_OPTIONS':
                      'halt_on_error=1:report_thread_leaks=1:'
                      'print_suppressions=1:'
                      'suppressions=../../tools/dart_tsan_${package.endsWith('_pde') ? 'pde' : 'pure'}.supp',
                }
              : <String, String>{},
        );
      }
    }
  });

  test('CST leak suppressions apply only to pure Dart leak detectors', () {
    for (final package in kDartModeOfPackage.keys) {
      for (final sanitizer in Sanitizer.values) {
        final environment = sanitizerEntrypointEnvironmentForTesting(
          package: package,
          sanitizer: sanitizer,
          environment: const {'LSAN_OPTIONS': 'verbosity=1'},
        );
        expect(
          environment['LSAN_OPTIONS'],
          package == 'examples/pure_dart' &&
                  (sanitizer == Sanitizer.asan || sanitizer == Sanitizer.lsan)
              ? 'verbosity=1:detect_leaks=1:exitcode=23:print_suppressions=1:'
                    'suppressions=../../tools/dart_lsan_cst.supp'
              : isNull,
        );
      }
    }
  });

  test('CST leak suppression rejects unknown rules and excess leaks', () {
    const rule =
        '^calivene_gen_calivene_example_pure_dart_cst_new_list_RustOpaque_HideDataTwinMoi\$';
    const report =
        '-----------------------------------------------------\n'
        'Suppressions used:\n'
        '  count bytes template\n'
        '     36   576 $rule\n'
        '-----------------------------------------------------\n';
    expect(() => checkCstLeakSuppressionForTesting(''), returnsNormally);
    expect(() => checkCstLeakSuppressionForTesting(report), returnsNormally);
    final secondRule = rule.replaceAll('TwinMoi', 'TwinNormal');
    final multiple = report.replaceAll(
      '36   576 $rule',
      '20 320 $rule\n16 256 $secondRule',
    );
    expect(() => checkCstLeakSuppressionForTesting(multiple), returnsNormally);
    for (final unexpected in [
      multiple.replaceAll('16 256', '17 256'),
      multiple.replaceAll('16 256', '16 257'),
      report.replaceAll('36   576', '37   576'),
      report.replaceAll('36   576', '36   577'),
      report.replaceAll(rule, 'calivene_rust_vec_u8_new'),
      report.replaceAll(rule, '*'),
      report.replaceAll('36   576 $rule', '36   576 $rule\n1 16 $rule'),
      '$report$report',
      'Suppressions used:\nmalformed\n',
    ]) {
      expect(
        () => checkCstLeakSuppressionForTesting(unexpected),
        throwsException,
      );
    }
    expect(
      () => checkSanitizerResultForTesting(
        exitCode: 23,
        stdout: 'CALIVENE_DART_TEST_RESULT: success',
        stderr: '$report\nERROR: LeakSanitizer: detected memory leaks',
        expectSucceed: true,
      ),
      throwsException,
    );
  });

  test('CST leak suppression accepts the complete known CI workload', () {
    final report = File('test/fixtures/cst_lsan_suppressions.txt')
        .readAsStringSync();
    expect(() => checkCstLeakSuppressionForTesting(report), returnsNormally);
  });

  test('LSAN rules name only the observed CST container allocators', () {
    final rules = File('../../tools/dart_lsan_cst.supp').readAsLinesSync();
    final expected = {
      for (final kind in ['enum_opaque', 'opaque_nested'])
        for (final variant in [
          'moi',
          'normal',
          'rust_async',
          'rust_async_moi',
          'sync',
          'sync_moi',
        ])
          'leak:^calivene_gen_calivene_example_pure_dart_cst_new_box_autoadd_${kind}_twin_$variant\$',
      for (final variant in [
        'Moi',
        'Normal',
        'RustAsync',
        'RustAsyncMoi',
        'Sync',
        'SyncMoi',
      ])
        'leak:^calivene_gen_calivene_example_pure_dart_cst_new_list_RustOpaque_HideDataTwin$variant\$',
    };
    expect(rules.toSet(), expected);
    expect(rules.length, expected.length);
  });

  test('PDE thread suppression accepts only one known creation path', () {
    const rule =
        'thread:calivene_example_pure_dart_pde::api::async_spawn::'
        'simple_use_async_spawn_blocking::';
    expect(
      File('../../tools/dart_tsan_pde.supp')
          .readAsStringSync()
          .replaceAll('\r\n', '\n'),
      '$rule\n',
    );
    const report =
        'ThreadSanitizer: Matched 1 suppressions (pid=123):\n'
        '1 $rule\n';
    expect(() => checkPdeThreadLeakSuppressionForTesting(''), returnsNormally);
    expect(
      () => checkPdeThreadLeakSuppressionForTesting(report),
      returnsNormally,
    );
    for (final unexpected in [
      report.replaceAll('Matched 1', 'Matched 2'),
      report.replaceAll('1 thread:', '2 thread:'),
      report.replaceAll('thread:', 'race:'),
      report.replaceAll('simple_use_async_spawn_blocking::', 'different_api::'),
      '$report$report',
      'ThreadSanitizer: Matched malformed summary\n',
    ]) {
      expect(
        () => checkPdeThreadLeakSuppressionForTesting(unexpected),
        throwsException,
      );
    }
  });

  test('pure thread suppression accepts only its one known creation path', () {
    const rule =
        'thread:calivene_example_pure_dart::api::async_spawn::'
        'simple_use_async_spawn_blocking::';
    expect(
      File('../../tools/dart_tsan_pure.supp')
          .readAsStringSync()
          .replaceAll('\r\n', '\n'),
      '$rule\n',
    );
    const report =
        'ThreadSanitizer: Matched 1 suppressions (pid=123):\n'
        '1 $rule\n';
    expect(() => checkPureThreadLeakSuppressionForTesting(''), returnsNormally);
    expect(
      () => checkPureThreadLeakSuppressionForTesting(report),
      returnsNormally,
    );
    for (final unexpected in [
      report.replaceAll('Matched 1', 'Matched 2'),
      report.replaceAll('1 thread:', '2 thread:'),
      report.replaceAll('thread:', 'race:'),
      report.replaceAll('simple_use_async_spawn_blocking::', 'different_api::'),
      report.replaceAll('pure_dart::', 'pure_dart_pde::'),
      '$report$report',
      'ThreadSanitizer: Matched malformed summary\n',
    ]) {
      expect(
        () => checkPureThreadLeakSuppressionForTesting(unexpected),
        throwsException,
      );
    }
    expect(
      () => checkPdeThreadLeakSuppressionForTesting(report),
      throwsException,
    );
  });

  test('dart valgrind command uses the Dart AOT suppression file', () {
    expect(
      dartValgrindCommandForTesting(),
      contains('--suppressions=../../tools/dart_valgrind.supp'),
    );
    expect(File('../../tools/dart_valgrind.supp').existsSync(), true);
  });

  test('dart valgrind command treats only checked leak kinds as errors', () {
    expect(dartValgrindCommandForTesting(), contains('--error-exitcode=1'));
    expect(
      dartValgrindCommandForTesting(),
      contains('--errors-for-leak-kinds=definite,indirect'),
    );
  });

  test('Valgrind suppresses only the known CST allocators', () {
    final suppressions = File('../../tools/dart_valgrind.supp')
        .readAsStringSync();
    expect(
      RegExp(r'fun:(calivene_gen_\S+)')
          .allMatches(suppressions)
          .map((m) => m[1]),
      [
        'calivene_gen_calivene_example_pure_dart_cst_new_box_speed_twin_sync',
        'calivene_gen_calivene_example_pure_dart_cst_new_box_autoadd_note_twin_sync',
        'calivene_gen_calivene_example_pure_dart_cst_new_list_RustOpaque_HideDataTwinMoi',
        'calivene_gen_calivene_example_pure_dart_cst_new_list_RustOpaque_HideDataTwinMoi',
      ],
    );
    expect(suppressions, isNot(contains('calivene_rust_vec_u8_new')));
  });

  test('dart valgrind compile command uses dart build output directory', () {
    expect(
      dartValgrindCompileCommandForTesting(),
      'dart build cli -t test/dart_valgrind_test_entrypoint.dart -o build/valgrind_test_output/',
    );
  });

  test('dart valgrind output directory matches build output directory', () {
    expect(
      dartValgrindOutputDirectoryForTesting(),
      'build/valgrind_test_output/',
    );
  });

  test('dart valgrind executable path points to cli bundle binary', () {
    expect(
      dartValgrindOutputExecutablePathForTesting(),
      'build/valgrind_test_output/bundle/bin/dart_valgrind_test_entrypoint',
    );
  });

  test('sanitized Dart release defaults to checked-in artifact tag', () {
    expect(
      sanitizedDartReleaseName(environment: {}),
      kDefaultSanitizedDartReleaseName,
    );
  });

  test('sanitized Dart release can be overridden by environment', () {
    expect(
      sanitizedDartReleaseName(
        environment: {'CALIVENE_SANITIZED_DART_RELEASE_NAME': ' Build_test '},
      ),
      'Build_test',
    );
  });

  test('sanitized Dart cache path remains outside the repository', () {
    expect(
      sanitizedDartCacheRelativePathForTesting(
        repoRootPath: path.absolute(
          'home',
          'runner',
          'work',
          'calivene',
          'calivene',
        ),
        cacheRootPath: path.absolute(
          'tmp',
          'calivene_sanitized_dart',
          'release',
        ),
      ),
      path.join(
        '..',
        '..',
        '..',
        '..',
        '..',
        'tmp',
        'calivene_sanitized_dart',
        'release',
      ),
    );
  });

  test('sanitized Dart version check is skipped without main Dart env', () {
    checkSanitizedDartVersionForTesting(
      versionOutput: 'Dart SDK version: 3.11.0 (stable)',
      environment: {},
    );
  });

  test('sanitized Dart version check accepts matching main Dart env', () {
    checkSanitizedDartVersionForTesting(
      versionOutput: 'Dart SDK version: 3.11.0 (stable)',
      environment: {'CALIVENE_MAIN_DART_VERSION': '3.11.0'},
    );
  });

  test('sanitized Dart version check rejects stale artifact version', () {
    expect(
      () => checkSanitizedDartVersionForTesting(
        versionOutput: 'Dart SDK version: 3.10.0 (stable)',
        environment: {'CALIVENE_MAIN_DART_VERSION': '3.11.0'},
      ),
      throwsA(
        isA<Exception>().having(
          (error) => error.toString(),
          'message',
          contains('Build a new sanitized Dart artifact'),
        ),
      ),
    );
  });

  test('ASAN rustflags keep production runtime semantics', () {
    expect(
      sanitizerRustflagsForTesting(Sanitizer.asan),
      '-Zsanitizer=address -Zmerge-functions=disabled -Cdebuginfo=1',
    );
  });

  test('sanitizer rustflags keep full MSAN instrumentation', () {
    expect(
      sanitizerRustflagsForTesting(Sanitizer.msan),
      '-Zsanitizer=memory -Zmerge-functions=disabled -Cdebuginfo=1',
    );
  });

  test('LSAN rustflags keep production runtime semantics', () {
    expect(
      sanitizerRustflagsForTesting(Sanitizer.lsan),
      '-Zsanitizer=leak -Zmerge-functions=disabled -Cdebuginfo=1',
    );
  });

  test('TSAN rustflags preserve production synchronization semantics', () {
    expect(
      sanitizerRustflagsForTesting(Sanitizer.tsan),
      '-Zsanitizer=thread -Zmerge-functions=disabled -Cdebuginfo=1',
    );
  });

  test(
    'sanitizer entrypoints reject every nonzero exit regardless of report',
    () {
      const knownReport =
          '==123==ERROR: LeakSanitizer: detected memory leaks\n'
          'Direct leak of 16 byte(s) in 1 object(s) allocated from:\n'
          '    #0 0x1234  (/tmp/sdk/out/dartvm+0x217a63f) '
          '(BuildId: abcdef)\n'
          '    #1 0xabcd known_runtime_function '
          '(libcalivene_example_pure_dart.so+0x11f0446) (BuildId: 012345)\n'
          'SUMMARY: LeakSanitizer: 16 byte(s) leaked in 1 allocation(s).\n';
      final unrelatedStackReport = knownReport.replaceFirst(
        'known_runtime_function',
        'new_regression_function',
      );
      final unstableValuesChanged = knownReport
          .replaceAll('0x1234', '0x9999')
          .replaceAll('0xabcd', '0x8888')
          .replaceAll('==123==', '==987==')
          .replaceAll('/tmp/sdk/out/dartvm', '/other/sdk/dartvm')
          .replaceAll('abcdef', 'fedcba')
          .replaceAll('012345', '543210');
      for (final exitCode in [1, 23, 66, 137, -9]) {
        for (final report in [
          '',
          knownReport,
          'ERROR: AddressSanitizer: heap-use-after-free\n$knownReport',
          'WARNING: ThreadSanitizer: data race\n$knownReport',
          'SUMMARY: LeakSanitizer: 16 byte(s) leaked in 1 allocation(s).\n',
          unrelatedStackReport,
          unstableValuesChanged,
          '$knownReport\n$unrelatedStackReport',
        ]) {
          expect(
            () => checkSanitizerResultForTesting(
              exitCode: exitCode,
              stdout: 'CALIVENE_DART_TEST_RESULT: success',
              stderr: report,
              expectSucceed: true,
              expectStdoutContains: 'CALIVENE_DART_TEST_RESULT: success',
            ),
            throwsException,
            reason: 'Nonzero exit $exitCode must not be forgiven by a report',
          );
        }
      }
    },
  );

  test('sanitizer entrypoints require their success marker on stdout', () {
    const marker = 'CALIVENE_DART_TEST_RESULT: success';
    for (final stdout in ['', 'CALIVENE_DART_TEST_RESULT: failure', marker]) {
      expect(
        () => checkSanitizerResultForTesting(
          exitCode: 0,
          stdout: stdout,
          stderr: marker,
          expectSucceed: true,
          expectStdoutContains: marker,
        ),
        stdout == marker ? returnsNormally : throwsException,
      );
    }
  });

  test('sanitizer negative controls require failure and the diagnostic', () {
    for (final diagnostic in [
      'ERROR: AddressSanitizer: heap-use-after-free',
      'ERROR: LeakSanitizer: detected memory leaks',
      'WARNING: MemorySanitizer: use-of-uninitialized-value',
      'WARNING: ThreadSanitizer: data race',
    ]) {
      for (final exitCode in [0, 1, 23, 66]) {
        for (final stderr in ['', 'unrelated failure', diagnostic]) {
          expect(
            () => checkSanitizerResultForTesting(
              exitCode: exitCode,
              stdout: diagnostic,
              stderr: stderr,
              expectSucceed: false,
              expectStderrContains: diagnostic,
            ),
            exitCode != 0 && stderr == diagnostic
                ? returnsNormally
                : throwsException,
          );
        }
      }
    }
  });

  test('Windows artifacts follow the Flutter SDK architecture', () {
    expect(
      windowsBuildBundlePath(Abi.windowsX64),
      'build/windows/x64/runner/Release',
    );
    expect(
      windowsBuildBundlePath(Abi.windowsArm64),
      'build/windows/arm64/runner/Release',
    );
  });

  test('linux build bundle path follows the current machine architecture', () {
    expect(
      linuxBuildBundlePathForTesting(machineArchitecture: 'x86_64'),
      'build/linux/x64/release/bundle',
    );
    expect(
      linuxBuildBundlePathForTesting(machineArchitecture: 'amd64'),
      'build/linux/x64/release/bundle',
    );
    expect(
      linuxBuildBundlePathForTesting(machineArchitecture: 'aarch64'),
      'build/linux/arm64/release/bundle',
    );
    expect(
      linuxBuildBundlePathForTesting(machineArchitecture: 'arm64'),
      'build/linux/arm64/release/bundle',
    );
    expect(
      linuxBuildBundlePathForTesting(machineArchitecture: 'riscv64'),
      'build/linux/riscv64/release/bundle',
    );
  });

  test('GitHub release create command does not label prerelease versions', () {
    expect(
      githubReleaseCreateCommand(
        version: '2.13.0-beta.1',
        notesFile: 'temp.txt',
      ),
      'gh release create v2.13.0-beta.1 --notes-file temp.txt --title v2.13.0-beta.1',
    );
  });

  test(
    'GitHub release create command keeps stable versions latest-neutral',
    () {
      expect(
        githubReleaseCreateCommand(version: '2.13.0', notesFile: 'temp.txt'),
        'gh release create v2.13.0 --notes-file temp.txt --title v2.13.0',
      );
    },
  );

  test('release Cargo lock template path exists', () {
    expect(File(releaseCargoLockTemplatePathForTesting()).existsSync(), true);
  });

  test('release updates local lock entries and preserves external versions', () {
    const info = VersionInfo(oldVersion: '1.1.0', newVersion: '1.2.0-beta.1');
    const cargo =
        '[[package]]\r\nname = "sample"\r\nversion = "1.1.0"\r\n'
        '[[package]]\r\nname = "other"\r\nversion = "1.1.0"\r\nsource = "registry+test"\r\n';
    const pub =
        '    source: hosted\n    version: "1.1.0"\n'
        '    source: path\n    version: "1.1.0"\n';
    final cases = <String, (String, String)>{
      'examples/a/rust/Cargo.lock': (
        cargo,
        cargo.replaceFirst('1.1.0', info.newVersion),
      ),
      'codegen/assets/integration_template/shared/Cargo.lock.template': (
        cargo,
        cargo.replaceFirst('1.1.0', info.newVersion),
      ),
      'examples/a/pubspec.lock': (
        pub,
        pub.replaceFirst('1.1.0', info.newVersion, pub.indexOf('path')),
      ),
      'examples/a/pubspec.yaml': (
        'version: 1.1.0+1\r\n  version: 1.1.0',
        'version: 1.2.0-beta.1+1\r\n  version: 1.1.0',
      ),
      'examples/a/windows/runner/Runner.rc': (
        'VERSION_AS_NUMBER 1,1,0,1',
        'VERSION_AS_NUMBER 1,2,0,1',
      ),
      'examples/a/ios/rust.podspec': (
        "s.version   = '1.1.0'",
        "s.version   = '1.2.0-beta.1'",
      ),
      'codegen/test_fixtures/example/pubspec.yaml': (
        'version: 1.1.0',
        'version: 1.1.0',
      ),
    };
    for (final entry in cases.entries) {
      final (before, after) = entry.value;
      expect(
        updateWorkspaceVersion(entry.key, before, info),
        after,
        reason: entry.key,
      );
      expect(
        updateWorkspaceVersion(entry.key, after, info),
        after,
        reason: entry.key,
      );
    }
  });

  test('release updates only generated code with the expected version', () {
    const info = VersionInfo(oldVersion: '1.1.0', newVersion: '1.2.0');
    const marker = '// @generated by `calivene`@ 1.1.0.\r\n';
    const dart = "String get codegenVersion => '1.1.0';";
    const rust = 'const CALIVENE_CODEGEN_VERSION: &str = "1.1.0";';
    for (final line in [dart, rust]) {
      final before = marker + line;
      final after = before.replaceAll('1.1.0', '1.2.0');
      expect(updateGeneratedVersion(before, info), after);
      expect(updateGeneratedVersion(after, info), after);
      expect(updateGeneratedVersion(line, info), line);
      final quoted = "const fixture = '$marker';\n$line";
      expect(updateGeneratedVersion(quoted, info), quoted);
      expect(updateGeneratedVersion('    $before', info), '    $after');
      final prerelease = before.replaceAll('1.1.0', '1.1.0-beta.2');
      expect(updateGeneratedVersion(prerelease, info), prerelease);
    }
  });

  test('release publishes the consolidated Dart package', () {
    expect(kDartPublishedPackages.map(dartPublishCommand), [
      'cd dart && dart pub publish --force --server=https://pub.dartlang.org',
    ]);
  });

  test('release guard rejects uninitialized submodules', () {
    expect(
      () => verifyReleaseSubmodules(
        submoduleStatus: '-6f7144d codegen/assets/integration_template/cargokit/app/rust_builder/cargokit',
      ),
      throwsA(
        isA<Exception>().having(
          (error) => error.toString(),
          'message',
          contains('git submodule update --init --recursive'),
        ),
      ),
    );
  });

  test('release guard accepts initialized submodules', () {
    expect(
      () => verifyReleaseSubmodules(
        submoduleStatus:
            ' 6f7144d codegen/assets/integration_template/cargokit/app/rust_builder/cargokit (heads/main)\n'
            ' 6f7144d codegen/assets/integration_template/cargokit/plugin/cargokit (heads/main)',
      ),
      returnsNormally,
    );
  });

  test('release guard reports all uninitialized submodules', () {
    expect(
      uninitializedSubmodulePathsForTesting(
        '-6f7144d codegen/assets/integration_template/cargokit/app/rust_builder/cargokit\n'
        ' 6f7144d codegen/assets/integration_template/cargokit/plugin/cargokit\n'
        '-1234567 unrelated/submodule',
      ),
      [
        'codegen/assets/integration_template/cargokit/app/rust_builder/cargokit',
        'unrelated/submodule',
      ],
    );
  });

  test(
    'pure dart generator resolves package from repo root instead of cwd',
    () {
      final root = path.absolute('workspace', 'calivene');
      expect(
        pureDartUriForTesting(repoRootPath: root),
        Uri.directory(path.join(root, 'examples', 'pure_dart')),
      );
    },
  );

  test('lint ffigen normalization ignores formatting-only differences', () {
    expect(
      normalizeFfigenLintText('''
void fn(
  int value,
) {
  return inner(
    value,
  );
}
      '''),
      normalizeFfigenLintText('''
void fn(int value) {
  return inner(value);
}
      '''),
    );
  });

  test('lint ffigen normalization canonicalizes ffi void function syntax', () {
    expect(
      normalizeFfigenLintText('''
late final ptr = _lookup<ffi.NativeFunction<ffi.Void Function(ffi.Pointer<ffi.Void>)>>();
      '''),
      normalizeFfigenLintText('''
late final ptr = _lookup<ffi.NativeFunction<ffi.VoidFunction(ffi.Pointer<ffi.Void>)>>();
      '''),
    );
  });

  test('lint ffigen normalization canonicalizes callback function spacing', () {
    expect(
      normalizeFfigenLintText('''
late final callback = ptr.asFunction<void Function(ffi.Pointer<ffi.Void>)>();
      '''),
      normalizeFfigenLintText('''
late final callback = ptr.asFunction<voidFunction(ffi.Pointer<ffi.Void>)>();
      '''),
    );
  });

  test(
    'integrate Cargo.lock source of truth keeps local crate after calivene',
    () {
      for (final (package, crateName) in [
        (
          'examples/flutter_via_create/rust/Cargo.lock',
          'rust_lib_flutter_via_create',
        ),
        (
          'examples/flutter_via_integrate/rust/Cargo.lock',
          'rust_lib_flutter_via_integrate',
        ),
        (
          'examples/flutter_via_create_native_assets/rust/Cargo.lock',
          'rust_lib_flutter_via_create_native_assets',
        ),
        (
          'examples/flutter_via_integrate_native_assets/rust/Cargo.lock',
          'rust_lib_flutter_via_integrate_native_assets',
        ),
      ]) {
        final content = File('../../$package').readAsStringSync();
        final localCrateIndex = content.indexOf('name = "$crateName"');
        final caliveneIndex = content.indexOf('name = "calivene"');

        expect(localCrateIndex, greaterThanOrEqualTo(0), reason: package);
        expect(caliveneIndex, greaterThanOrEqualTo(0), reason: package);
        expect(localCrateIndex, greaterThan(caliveneIndex), reason: package);
      }
    },
  );

  test('resolveBuildWebPackage uses replacement package for flutter package example', () {
    expect(
      resolveBuildWebPackage('examples/flutter_package/example'),
      'examples/flutter_package',
    );
    expect(
      resolveBuildWebPackage('examples/flutter_package_native_assets/example'),
      'examples/flutter_package_native_assets',
    );
  });

  test('resolveBuildWebPackage keeps package when no replacement exists', () {
    expect(resolveBuildWebPackage('examples/gallery'), 'examples/gallery');
  });

  test(
    'book help normalization removes trailing spaces and Windows suffix',
    () {
      expect(
        normalizeBookHelpForTesting(
          'line with spaces   \n'
          '          \n'
          'Usage: calivene_codegen.exe [OPTIONS]  \n'
          'plain\n',
        ),
        '''
line with spaces

Usage: calivene_codegen [OPTIONS]
plain
''',
      );
    },
  );

  test('published Dart changelogs match the repository changelog', () {
    String contents(String file) =>
        File('../../$file').readAsStringSync().replaceAll('\r\n', '\n');
    final expected = contents('CHANGELOG.md');
    for (final package in kDartPublishedPackages) {
      expect(contents('$package/CHANGELOG.md'), expected, reason: package);
    }
  });

  test('build_cli state is restored when internal generation fails', () async {
    final tempDir = await Directory.systemTemp.createTemp(
      'calivene_build_cli_',
    );
    addTearDown(() => tempDir.delete(recursive: true));
    final pubspec = File('${tempDir.path}/dart/pubspec.yaml');
    const disabledContents =
        'dev_dependencies:\r\n  # Enabled by the internal generator.\r\n'
        '  # build_cli: ^2.3.2\r\n  ffigen: ">=20.1.1 <24.0.0"\r\n';
    await pubspec.create(recursive: true);
    await pubspec.writeAsString(disabledContents);

    await expectLater(
      withBuildCliEnabled(
        repoRootPath: tempDir.path,
        action: () async {
          expect(
            await pubspec.readAsString(),
            disabledContents.replaceFirst('# build_cli:', 'build_cli:'),
          );
          throw StateError('generation failed');
        },
      ),
      throwsStateError,
    );
    expect(await pubspec.readAsString(), disabledContents);
  });

  test('build_cli requires a disabled entry before generation', () async {
    final tempDir = await Directory.systemTemp.createTemp(
      'calivene_build_cli_',
    );
    addTearDown(() => tempDir.delete(recursive: true));
    final pubspec = File('${tempDir.path}/dart/pubspec.yaml');
    const original = 'dev_dependencies:\n';
    await pubspec.create(recursive: true);
    await pubspec.writeAsString(original);

    await expectLater(
      withBuildCliEnabled(
        repoRootPath: tempDir.path,
        action: () async => fail('Generation should not run'),
      ),
      throwsStateError,
    );
    expect(await pubspec.readAsString(), original);
  });

  test('from-scratch selection keeps every tracked generated output', () {
    expect(
      selectTrackedGeneratedFilesForFromScratchForTesting([
        'examples/example/calivene_generated.h',
        'examples/example/lib/src/rust/calivene_generated.dart',
        'examples/example/lib/src/rust/api/model.dart',
        'examples/example/lib/src/rust/api/model.freezed.dart',
        'examples/example/lib/src/rust/third_party/binding.dart',
        'examples/example/lib/unrelated_model.g.dart',
        'examples/rust_ui/src/calivene_generated.rs',
        'runtime/src/internal_generated/mod.rs',
        'dart/lib/src/ffigen_generated/multi_package.dart',
        'dart/lib/src/cli/build_web/entrypoint.g.dart',
        'codegen/assets/integration_template/shared/lib/src/rust/calivene_generated.dart',
        'codegen/assets/integration_template/shared/lib/model.g.dart',
        'examples/example/lib/model.dart',
      ]),
      [
        'examples/example/calivene_generated.h',
        'examples/example/lib/src/rust/calivene_generated.dart',
        'examples/example/lib/src/rust/api/model.dart',
        'examples/example/lib/src/rust/api/model.freezed.dart',
        'examples/example/lib/src/rust/third_party/binding.dart',
        'examples/example/lib/unrelated_model.g.dart',
        'examples/rust_ui/src/calivene_generated.rs',
        'runtime/src/internal_generated/mod.rs',
        'dart/lib/src/ffigen_generated/multi_package.dart',
        'dart/lib/src/cli/build_web/entrypoint.g.dart',
      ],
    );
  });

  test('from-scratch restoration check reports every missing output', () async {
    final tempDir = await Directory.systemTemp.createTemp(
      'calivene_generated_restore_',
    );
    try {
      final restoredFile = File('${tempDir.path}/restored.g.dart');
      await restoredFile.writeAsString('restored');

      expect(
        () => verifyGeneratedFilesRestoredForTesting(
          repoRoot: tempDir.path,
          expectedGeneratedFiles: [
            'restored.g.dart',
            'missing.freezed.dart',
            'rust/src/calivene_generated.rs',
          ],
        ),
        throwsA(
          isA<StateError>()
              .having(
                (error) => error.message,
                'message',
                contains('missing.freezed.dart'),
              )
              .having(
                (error) => error.message,
                'message',
                contains('rust/src/calivene_generated.rs'),
              ),
        ),
      );
    } finally {
      await tempDir.delete(recursive: true);
    }
  });

  test('pub get guard refreshes stale package config roots', () async {
    final tempDir = await Directory.systemTemp.createTemp(
      'calivene_pub_get_guard_',
    );
    try {
      final packageConfig = File(
        '${tempDir.path}/package/.dart_tool/package_config.json',
      );
      await packageConfig.parent.create(recursive: true);
      await packageConfig.writeAsString('''
{
  "configVersion": 2,
  "packages": [
    {
      "name": "missing_lints",
      "rootUri": "${tempDir.uri.resolve('missing_lints/')}",
      "packageUri": "lib/"
    }
  ]
}
''');

      expect(await shouldRunPubGetForTesting('${tempDir.path}/package'), true);

      await Directory('${tempDir.path}/missing_lints').create();
      expect(await shouldRunPubGetForTesting('${tempDir.path}/package'), false);
    } finally {
      await tempDir.delete(recursive: true);
    }
  });

  test('quickstart smoke OCR normalization ignores punctuation', () {
    expect(
      normalizeQuickstartSmokeOcrTextForTesting(
        'Action: Call Rust `greet("Tom")`\nResult: `Hello, Tom!`',
      ),
      'action call rust greet tom result hello tom',
    );
  });

  test('quickstart smoke OCR accepts hello tom text', () {
    expect(
      () => checkQuickstartSmokeOcrTextForTesting('Result: `Hello,\nTom!`'),
      returnsNormally,
    );
  });

  test('quickstart smoke resolves package from repo root instead of cwd', () {
    final root = path.absolute('workspace', 'calivene');
    expect(
      path.normalize(
        quickstartSmokePackagePathForTesting(
          'examples/flutter_via_create',
          repoRootPath: '$root${path.separator}',
        ),
      ),
      path.join(root, 'examples', 'flutter_via_create'),
    );
  });

  test('quickstart smoke selects the built macOS app regardless of name', () {
    final package = Directory.systemTemp.createTempSync('quickstart-app-');
    addTearDown(() => package.deleteSync(recursive: true));
    final products = '${package.path}/build/macos/Build/Products/Debug';
    final app = Directory('$products/flutter_via_create_native_assets.app')
      ..createSync(recursive: true);
    Directory('$products/FlutterMacOS.framework').createSync();
    File('$products/not-an-app.app').writeAsStringSync('');

    expect(
      path.normalize(quickstartSmokeMacosAppPathForTesting(package)),
      path.normalize(app.absolute.path),
    );
  });

  test('quickstart smoke rejects missing or ambiguous macOS apps', () {
    final package = Directory.systemTemp.createTempSync('quickstart-app-');
    addTearDown(() => package.deleteSync(recursive: true));
    final products = Directory(
      '${package.path}/build/macos/Build/Products/Debug',
    )..createSync(recursive: true);

    expect(
      () => quickstartSmokeMacosAppPathForTesting(package),
      throwsStateError,
    );
    Directory('${products.path}/first.app').createSync();
    Directory('${products.path}/second.app').createSync();
    expect(
      () => quickstartSmokeMacosAppPathForTesting(package),
      throwsStateError,
    );
  });

  test(
    'quickstart smoke waits for Flutter run readiness before screenshot',
    () {
      expect(
        quickstartSmokeFlutterRunIsReadyForTesting(
          'Debug service listening on ws://127.0.0.1:1234/ws',
        ),
        true,
      );
      expect(
        quickstartSmokeFlutterRunIsReadyForTesting('Flutter run key commands.'),
        true,
      );
    },
  );

  test('quickstart smoke gives iOS cold builds more readiness time', () {
    expect(
      quickstartSmokeFlutterRunReadyTimeoutForTesting(
        QuickstartSmokeTarget.ios,
      ),
      const Duration(minutes: 10),
    );
  });

  test('quickstart smoke disables DDS for Android runs', () {
    expect(
      quickstartSmokeFlutterRunArgsForTesting(
        target: QuickstartSmokeTarget.android,
        deviceId: 'emulator-5554',
      ),
      ['run', '-d', 'emulator-5554', '--no-dds'],
    );
  });

  test(
    'quickstart smoke gives macOS desktop cold builds more readiness time',
    () {
      expect(
        quickstartSmokeFlutterRunReadyTimeoutForTesting(
          QuickstartSmokeTarget.desktop,
          isMacOS: true,
        ),
        const Duration(minutes: 10),
      );
      expect(
        quickstartSmokeFlutterRunReadyTimeoutForTesting(
          QuickstartSmokeTarget.desktop,
          isMacOS: false,
        ),
        const Duration(minutes: 5),
      );
    },
  );

  test('quickstart smoke does not capture while Flutter is still building', () {
    expect(
      quickstartSmokeFlutterRunIsReadyForTesting(
        'Running Gradle task \'assembleDebug\'...',
      ),
      false,
    );
    expect(
      quickstartSmokeFlutterRunIsReadyForTesting(
        'Building Windows application...',
      ),
      false,
    );
  });

  test('quickstart smoke detects web worker startup failures', () {
    expect(
      quickstartSmokeOutputFailurePatternForTesting(
        'DataCloneError: Failed to execute postMessage',
      ),
      'DataCloneError',
    );
  });

  test('quickstart smoke ignores unrelated Android graphics warnings', () {
    expect(
      quickstartSmokeOutputFailurePatternForTesting(
        'W/HWUI: Failed to initialize 101010-2 format, error = EGL_SUCCESS',
      ),
      isNull,
    );
  });

  test('quickstart smoke OCR rejects unrelated text', () {
    expect(
      () => checkQuickstartSmokeOcrTextForTesting(
        'Failed to initialize the application',
      ),
      throwsA(
        isA<Exception>().having(
          (exception) => exception.toString(),
          'message',
          contains('Hello, Tom'),
        ),
      ),
    );
  });

  test('quickstart smoke OCR rejects separate greeting and action text', () {
    expect(
      () => checkQuickstartSmokeOcrTextForTesting(
        'Hello from Flutter\nAction: Call Rust `greet("Tom")`',
      ),
      throwsException,
    );
  });

  group('git clean check', () {
    test('classifies git diff exit codes', () {
      expect(classifyGitDiffExitCodeForTesting(0), 'clean');
      expect(classifyGitDiffExitCodeForTesting(1), 'dirty');
      expect(classifyGitDiffExitCodeForTesting(128), 'unavailable');
    });

    test('detects CI from common environment variables', () {
      expect(isCiForTesting({'GITHUB_ACTIONS': 'true'}), true);
      expect(isCiForTesting({'CI': 'true'}), true);
      expect(isCiForTesting({'CI': '1'}), true);
      expect(isCiForTesting({'CI': 'false'}), false);
      expect(isCiForTesting({'CI': '0'}), false);
      expect(isCiForTesting({}), false);
    });

    test('decides clean git diff should continue silently', () {
      expect(
        () => handleGitDiffResultForTesting(
          exitCode: 0,
          isBefore: false,
          isCi: false,
        ),
        returnsNormally,
      );
    });

    test('warns when working tree is already dirty before command', () {
      expect(
        () => handleGitDiffResultForTesting(
          exitCode: 1,
          isBefore: true,
          isCi: false,
        ),
        prints(contains('working tree is already dirty')),
      );
    });

    test('fails when working tree changed after command', () {
      expect(
        () => handleGitDiffResultForTesting(
          exitCode: 1,
          isBefore: false,
          isCi: false,
        ),
        throwsA(
          isA<Exception>().having(
            (exception) => exception.toString(),
            'message',
            contains('Working tree changed'),
          ),
        ),
      );
    });

    test('warns when git metadata is unavailable outside CI', () {
      expect(
        () => handleGitDiffResultForTesting(
          exitCode: 128,
          isBefore: false,
          isCi: false,
        ),
        prints(contains('git metadata is unavailable')),
      );
    });

    test('fails when git metadata is unavailable in CI', () {
      expect(
        () => handleGitDiffResultForTesting(
          exitCode: 128,
          isBefore: false,
          isCi: true,
        ),
        throwsA(
          isA<Exception>().having(
            (exception) => exception.toString(),
            'message',
            contains('Failed to check working tree cleanliness'),
          ),
        ),
      );
    });
  });

  group('release version check', () {
    test('parses crates.io package metadata', () {
      expect(
        released_version.parseCratesIoReleasedVersion({
          'crate': {'max_version': '2.12.0'},
        }),
        '2.12.0',
      );
    });

    test('parses pub.dev package metadata', () {
      expect(
        released_version.parsePubDevReleasedVersion({
          'latest': {'version': '2.12.0'},
        }),
        '2.12.0',
      );
    });

    test('finds pub.dev prerelease target version outside latest', () {
      expect(
        released_version.parsePubDevReleasedVersion({
          'latest': {'version': '2.12.0'},
          'versions': [
            {'version': '2.12.0'},
            {'version': '2.13.0-beta.1'},
          ],
        }, targetVersion: '2.13.0-beta.1'),
        '2.13.0-beta.1',
      );
    });

    test('summarizes whether every package is published', () {
      final output = released_version.buildReleasePackageStatusOutput([
        const released_version.ReleasePackageStatus(
          registry: 'crates.io',
          name: 'calivene',
          manifestVersion: '2.12.0',
          releasedVersion: '2.12.0',
        ),
        const released_version.ReleasePackageStatus(
          registry: 'pub.dev',
          name: 'calivene',
          manifestVersion: '2.12.0',
          releasedVersion: '2.11.1',
        ),
      ]);

      expect(output['allReleased'], false);
      expect(output['packages'], [
        {
          'registry': 'crates.io',
          'name': 'calivene',
          'manifestVersion': '2.12.0',
          'releasedVersion': '2.12.0',
          'isReleased': true,
        },
        {
          'registry': 'pub.dev',
          'name': 'calivene',
          'manifestVersion': '2.12.0',
          'releasedVersion': '2.11.1',
          'isReleased': false,
        },
      ]);
    });

    test('uses explicit target version for every published package', () async {
      final statuses = await released_version.fetchReleasePackageStatuses(
        targetVersion: '9.9.9',
        fetcher: (uri) async {
          if (uri.host == 'crates.io') {
            return {
              'crate': {'max_version': '9.9.9'},
            };
          }
          return {
            'latest': {'version': '9.9.9'},
            'versions': [
              {'version': '9.9.9'},
            ],
          };
        },
      );

      expect(
        statuses.map((status) => status.manifestVersion),
        everyElement('9.9.9'),
      );
      expect(statuses.map((status) => (status.registry, status.name)), [
        ('crates.io', 'calivene'),
        ('pub.dev', 'calivene'),
      ]);
      expect(statuses.map((status) => status.isReleased), everyElement(true));
    });

    test('reports the Dart package as unreleased when its target version is absent', () async {
      final statuses = await released_version.fetchReleasePackageStatuses(
        targetVersion: '9.9.9',
        fetcher: (uri) async {
          if (uri.host == 'crates.io') {
            return {
              'crate': {'max_version': '9.9.9'},
            };
          }
          return {'versions': <Map<String, String>>[]};
        },
      );

      final output = released_version.buildReleasePackageStatusOutput(statuses);
      final dartStatus = statuses.singleWhere(
        (status) => status.registry == 'pub.dev',
      );
      expect(output['allReleased'], false);
      expect(dartStatus.releasedVersion, isNull);
      expect(dartStatus.isReleased, false);
    });

    test(
      'reports the Dart package as unreleased when only another version exists',
      () async {
        final statuses = await released_version.fetchReleasePackageStatuses(
          targetVersion: '9.9.9',
          fetcher: (uri) async {
            if (uri.host == 'crates.io') {
              return {
                'crate': {'max_version': '9.9.9'},
              };
            }
            return {
              'latest': {'version': '9.9.8'},
              'versions': [
                {'version': '9.9.8'},
              ],
            };
          },
        );

        final output = released_version.buildReleasePackageStatusOutput(
          statuses,
        );
        final dartStatus = statuses.singleWhere(
          (status) => status.registry == 'pub.dev',
        );
        expect(output['allReleased'], false);
        expect(dartStatus.releasedVersion, '9.9.8');
        expect(dartStatus.isReleased, false);
      },
    );

    test(
      'uses the local Dart manifest version as its pub.dev target',
      () async {
        final rustVersion = released_version.getWorkspaceRustVersion();
        final statuses = await released_version.fetchReleasePackageStatuses(
          dartPackageManifestFetcher: (package) => switch (package) {
            'dart' =>
              '''
name: calivene
version: 9.9.9
''',
            _ => throw StateError('Unexpected Dart package: $package'),
          },
          fetcher: (uri) async {
            if (uri.host == 'crates.io') {
              return {
                'crate': {'max_version': rustVersion},
              };
            }
            return {
              'versions': [
                {'version': '9.9.9'},
              ],
            };
          },
        );

        final pubDevStatuses = statuses.where(
          (status) => status.registry == 'pub.dev',
        );
        expect(pubDevStatuses, hasLength(1));
        expect(
          pubDevStatuses.map((status) => (status.name, status.manifestVersion)),
          [('calivene', '9.9.9')],
        );
        expect(
          pubDevStatuses.map((status) => status.isReleased),
          everyElement(true),
        );
      },
    );
  });

  group('post-release config', () {
    Map<String, dynamic> crate(String version, {bool yanked = false}) => {
      'num': version,
      'features': {'codegen': <String>[]},
      'yanked': yanked,
    };

    test(
      'pins the newest stable registry release with the codegen feature',
      () async {
        final requirement = await resolveCodegenVersionRequirement(
          ReleaseChannel.stable,
          fetcher: (_) async => {
            'versions': [
              crate('2.0.0', yanked: true),
              crate('2.0.0-beta.2'),
              {
                'num': '1.9.0',
                'features': {'runtime': []},
              },
              crate('1.2.0'),
              crate('1.1.0'),
            ],
          },
        );

        expect(requirement, '=1.2.0');
      },
    );

    test('uses latest unstable exact constraint from crates.io', () async {
      final requirement = await resolveCodegenVersionRequirement(
        ReleaseChannel.unstable,
        fetcher: (_) async => {
          'crate': {'max_stable_version': '2.12.0'},
          'versions': [
            crate('2.14.0-beta.1', yanked: true),
            crate('2.13.0-alpha.1'),
            crate('2.13.0-beta.1'),
            crate('2.12.0'),
          ],
        },
      );

      expect(requirement, '=2.13.0-beta.1');
    });

    test('skips unstable channel when only old prereleases exist', () async {
      final requirement = await resolveCodegenVersionRequirement(
        ReleaseChannel.unstable,
        fetcher: (_) async => {
          'crate': {'max_stable_version': '2.12.0'},
          'versions': [crate('2.12.0'), crate('2.0.0-dev.42')],
        },
      );

      expect(requirement, isNull);
    });

    test('requires the selected version in both registries', () {
      final crates = {
        'versions': [crate('1.2.0'), crate('1.3.0-beta.1'), crate('1.1.0')],
      };
      final pub = {
        'versions': [
          {'version': '1.1.0'},
          {'version': '1.2.0'},
          {'version': '1.3.0-beta.1', 'retracted': true},
        ],
      };
      expect(
        () => selectReleaseVersions(crates: crates, pub: pub),
        throwsStateError,
      );
      expect(
        selectReleaseVersions(crates: crates, pub: pub, requested: 'v1.1.0'),
        ['1.1.0'],
      );
      expect(
        () => selectReleaseVersions(
          crates: crates,
          pub: pub,
          requested: 'v1.9.0',
        ),
        throwsStateError,
      );
      for (final version in [
        'main',
        'v',
        '^1.0.0',
        '1.0.0; command',
        '1.0.0\nfoo=bar',
      ]) {
        expect(
          () => selectReleaseVersions(
            crates: crates,
            pub: pub,
            requested: version,
          ),
          throwsFormatException,
        );
      }
    });

    test(
      'source installs cover desktop backends before binaries are published',
      () {
        final source = quickstartMatrix('1.0.0', binaries: false);
        expect(source, hasLength(5));
        expect(
          source.map((job) => job['codegen_install_mode']),
          everyElement('cargo-install'),
        );
        expect(
          source.where((job) => job['integration_backend'] == 'native-assets'),
          hasLength(2),
        );
        final full = quickstartMatrix('1.1.0-beta.1', binaries: true);
        expect(
          full.where((job) => job['codegen_install_mode'] == 'cargo-binstall'),
          hasLength(3),
        );
        expect(
          full.map((job) => job['release_channel']),
          everyElement('unstable'),
        );
      },
    );

    test('finds the newest stable codegen release below the target', () async {
      final version = await resolvePreviousCodegenVersion(
        '1.2.0',
        fetcher: (package) async {
          expect(package, 'calivene');
          return {
            'versions': [
              {
                'num': '1.2.0',
                'features': {'codegen': []},
              },
              {
                'num': '1.1.3',
                'features': {'runtime': []},
              },
              {
                'num': '1.1.2',
                'features': {'codegen': []},
                'yanked': true,
              },
              {
                'num': '1.1.1-beta.1',
                'features': {'codegen': []},
              },
              {
                'num': '1.1.0',
                'features': {'codegen': []},
              },
              {
                'num': '1.0.0',
                'features': {'codegen': []},
              },
            ],
          };
        },
      );
      expect(version, '1.1.0');
    });

    test('parses release channel from CLI arguments', () {
      final config = parsePostReleaseConfig([
        '--codegen-install-mode',
        'cargo-install',
        '--release-channel',
        'unstable',
        '--integration-backend',
        'native-assets',
      ]);

      expect(config.codegenInstallMode, CodegenInstallMode.cargoInstall);
      expect(config.releaseChannel, ReleaseChannel.unstable);
      expect(config.integrationBackend, IntegrateExampleBackend.nativeAssets);
    });

    test('defaults post-release backend to cargokit', () {
      final config = parsePostReleaseConfig([
        '--codegen-install-mode',
        'cargo-install',
        '--release-channel',
        'unstable',
      ]);

      expect(config.integrationBackend, IntegrateExampleBackend.cargokit);
    });

    test('parses mimic quickstart backend from CLI arguments', () {
      final config = parseTestMimicQuickstartConfig([
        '--integration-backend',
        'native-assets',
      ]);

      expect(config.integrationBackend, IntegrateExampleBackend.nativeAssets);
    });

    test('defaults mimic quickstart backend to cargokit', () {
      final config = parseTestMimicQuickstartConfig([]);

      expect(config.integrationBackend, IntegrateExampleBackend.cargokit);
    });
  });

  group('test checkValgrindOutput', () {
    test('accepts a clean run', () {
      checkValgrindOutput(
        stdout: '00:00 +1: All tests passed!',
        stderr: '''
==3667== LEAK SUMMARY:
==3667==    definitely lost: 0 bytes in 0 blocks
==3667==    indirectly lost: 0 bytes in 0 blocks
==3667==      possibly lost: 1,216 bytes in 4 blocks
==3667==    still reachable: 16,530 bytes in 202 blocks
==3667==         suppressed: 0 bytes in 0 blocks
==3667== Reachable blocks (those to which a pointer was found) are not shown.
==3667== To see them, rerun with: --leak-check=full --show-leak-kinds=all
    ''',
        exitCode: 0,
      );
    });

    test('rejects an error reported only on stderr', () {
      expect(
        () => checkValgrindOutput(
          stdout: '00:00 +1: All tests passed!',
          stderr: '''
==3667== LEAK SUMMARY:
==3667==    definitely lost: 4 bytes in 0 blocks
==3667==    indirectly lost: 0 bytes in 0 blocks
==3667==      possibly lost: 1,216 bytes in 4 blocks
==3667==    still reachable: 16,530 bytes in 202 blocks
==3667==         suppressed: 0 bytes in 0 blocks
==3667== Reachable blocks (those to which a pointer was found) are not shown.
==3667== To see them, rerun with: --leak-check=full --show-leak-kinds=all
    ''',
          exitCode: 0,
        ),
        throwsA(isA<Exception>()),
      );
    });

    test('rejects an error reported only on stdout', () {
      expect(
        () => checkValgrindOutput(
          stdout: '''
00:00 +1: All tests passed!
==3667== LEAK SUMMARY:
==3667==    definitely lost: 4 bytes in 0 blocks
==3667==    indirectly lost: 0 bytes in 0 blocks
    ''',
          stderr: '',
          exitCode: 0,
        ),
        throwsA(isA<Exception>()),
      );
    });

    test('rejects indirectly lost bytes', () {
      expect(
        () => checkValgrindOutput(
          stdout: '00:00 +1: All tests passed!',
          stderr: '''
==3667== LEAK SUMMARY:
==3667==    definitely lost: 0 bytes in 0 blocks
==3667==    indirectly lost: 4 bytes in 0 blocks
==3667==      possibly lost: 1,216 bytes in 4 blocks
==3667==    still reachable: 16,530 bytes in 202 blocks
==3667==         suppressed: 0 bytes in 0 blocks
==3667== Reachable blocks (those to which a pointer was found) are not shown.
==3667== To see them, rerun with: --leak-check=full --show-leak-kinds=all
    ''',
          exitCode: 0,
        ),
        throwsA(isA<Exception>()),
      );
    });

    test('rejects a nonzero exit code', () {
      expect(
        () => checkValgrindOutput(
          stdout: '00:00 +1: All tests passed!',
          stderr: '',
          exitCode: 1,
        ),
        throwsA(isA<Exception>()),
      );
    });

    test('rejects output without the test success marker', () {
      expect(
        () => checkValgrindOutput(
          stdout: '',
          stderr: '''
==3667== LEAK SUMMARY:
==3667==    definitely lost: 0 bytes in 0 blocks
==3667==    indirectly lost: 0 bytes in 0 blocks
==3667==      possibly lost: 1,216 bytes in 4 blocks
==3667==    still reachable: 16,530 bytes in 202 blocks
==3667==         suppressed: 0 bytes in 0 blocks
==3667== Reachable blocks (those to which a pointer was found) are not shown.
==3667== To see them, rerun with: --leak-check=full --show-leak-kinds=all
    ''',
          exitCode: 0,
        ),
        throwsA(isA<Exception>()),
      );
    });
  });
}
