import 'dart:io';

import 'package:build_tool/src/artifacts_provider.dart';
import 'package:build_tool/src/builder.dart';
import 'package:build_tool/src/cargo.dart';
import 'package:build_tool/src/options.dart';
import 'package:build_tool/src/target.dart';
import 'package:build_tool/src/util.dart';
import 'package:path/path.dart' as path;
import 'package:test/test.dart';

void main() {
  group('OHOS', () {
    late Directory sdk;
    final exe = Platform.isWindows ? '.exe' : '';
    String tool(String name) => path.join(sdk.path, 'llvm', 'bin', '$name$exe');
    RustBuilder builder(Target target) => RustBuilder(
      target: target,
      environment: BuildEnvironment(
        configuration: BuildConfiguration.release,
        crateOptions: CargokitCrateOptions(),
        targetTempDir: path.join(sdk.path, 'target'),
        manifestDir: path.join(sdk.path, 'crate'),
        crateInfo: CrateInfo(packageName: 'probe'),
        isAndroid: false,
        ohosSdkHome: sdk.path,
        glibcVersion: '2.17',
      ),
    );

    setUp(() {
      sdk = Directory.systemTemp.createTempSync('OHOS SDK ');
      addTearDown(() {
        testRunCommandOverride = null;
        sdk.deleteSync(recursive: true);
      });
    });

    for (final (flutter, arch) in [
      ('ohos-arm64', 'aarch64'),
      ('ohos-x64', 'x86_64'),
    ]) {
      test(
        '$flutter uses SDK clang, preserves spaces and bypasses Zig',
        () async {
          final sysroot = path.join(sdk.path, 'sysroot');
          Directory(sysroot).createSync();
          for (final name in ['clang', 'clang++', 'llvm-ar']) {
            File(tool(name)).createSync(recursive: true);
          }
          final triple = '$arch-unknown-linux-ohos';
          late TestRunCommandArgs command;
          testRunCommandOverride = (args) {
            command = args;
            return TestRunCommandResult();
          };
          await builder(Target.forFlutterName(flutter)!).build();
          expect(
            command.arguments,
            containsAllInOrder(['cargo', 'build', '--target', triple]),
          );
          final env = command.environment!;
          expect(
            env['CARGO_TARGET_${arch.toUpperCase()}_UNKNOWN_LINUX_OHOS_LINKER'],
            tool('clang'),
          );
          expect(env['CXX_$triple'], tool('clang++'));
          expect(env['AR_$triple'], tool('llvm-ar'));
          expect(
            env['CARGO_ENCODED_RUSTFLAGS']!.split('\u001f'),
            containsAll([
              '-Clink-arg=--target=$arch-linux-ohos',
              '-Clink-arg=--sysroot=$sysroot',
            ]),
          );
        },
      );
    }

    test('finds Cargo cdylibs for hyphenated package names', () {
      expect(
        getArtifactNames(
          target: Target.forFlutterName('ohos-arm64')!,
          libraryName: 'probe-crate',
          remote: false,
        ),
        ['libprobe_crate.so'],
      );
    });

    test(
      'rejects unsupported ABI and incomplete SDK before running Cargo',
      () async {
        testRunCommandOverride = (_) => fail('unexpected Cargo invocation');
        expect(Target.forFlutterName('ohos-arm'), isNull);
        await expectLater(
          builder(Target(rust: 'unknown', ohos: 'unknown')).build(),
          throwsA(isA<BuildException>()),
        );
        await expectLater(
          builder(Target.forFlutterName('ohos-x64')!).build(),
          throwsA(
            isA<BuildException>().having(
              (e) => e.message,
              'message',
              contains('sysroot'),
            ),
          ),
        );
      },
    );
  });

  test('parseBuildConfiguration', () {
    var b = BuildEnvironment.parseBuildConfiguration('debug');
    expect(b, BuildConfiguration.debug);

    b = BuildEnvironment.parseBuildConfiguration('profile');
    expect(b, BuildConfiguration.profile);

    b = BuildEnvironment.parseBuildConfiguration('release');
    expect(b, BuildConfiguration.release);

    b = BuildEnvironment.parseBuildConfiguration('debug-dev');
    expect(b, BuildConfiguration.debug);

    b = BuildEnvironment.parseBuildConfiguration('profile');
    expect(b, BuildConfiguration.profile);

    b = BuildEnvironment.parseBuildConfiguration('profile-prod');
    expect(b, BuildConfiguration.profile);

    // fallback to release
    b = BuildEnvironment.parseBuildConfiguration('unknown');
    expect(b, BuildConfiguration.release);
  });
}
