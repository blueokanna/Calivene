@TestOn('vm')
library;

import 'dart:io';

import 'package:calivene/native_assets.dart';
import 'package:code_assets/code_assets.dart';
import 'package:native_toolchain_rust/native_toolchain_rust.dart'
    as native_toolchain_rust;
import 'package:test/test.dart';

void main() {
  late Directory fixture;
  setUp(() {
    fixture = Directory.systemTemp.createTempSync('calivene_hook_');
    addTearDown(() => fixture.deleteSync(recursive: true));
  });

  test('only OHOS hook requests select the OHOS builder', () {
    expect(isOhosBuild(_createBuildInput(fixture)), isFalse);
    expect(isOhosBuild(_createBuildInput(fixture, os: 'ohos')), isTrue);
    expect(isOhosBuild(_createBuildInput(fixture, os: 'linux')), isFalse);
    final sdk = fixture.uri.resolve('SDK with spaces/openharmony/native/');
    expect(
      isOhosBuild(_createBuildInput(fixture, os: 'linux', sdk: sdk)),
      isTrue,
    );
    expect(
      isOhosBuild(_createBuildInput(fixture, os: 'windows', sdk: sdk)),
      isFalse,
    );
    expect(
      isOhosBuild(_createBuildInput(fixture, os: 'linux', sdk: fixture.uri)),
      isFalse,
    );
  });

  test(
    'OHOS rejects unsupported ABI, static-only linking and missing SDK tools',
    () async {
      Future<void> run(BuildInput input) => const CaliveneNativeAssetsBuilder()
          .run(input: input, output: BuildOutputBuilder());
      await run(_createBuildInput(fixture));
      await expectLater(
        run(_createBuildInput(fixture, os: 'ohos', arch: 'arm')),
        throwsUnsupportedError,
      );
      await expectLater(
        run(_createBuildInput(fixture, os: 'ohos', mode: 'static')),
        throwsUnsupportedError,
      );
      await expectLater(
        run(_createBuildInput(fixture, os: 'ohos', sdk: fixture.uri)),
        throwsA(
          isA<StateError>().having(
            (e) => e.message,
            'message',
            contains('sysroot'),
          ),
        ),
      );
    },
  );

  for (final (arch, machine) in [('arm64', 183), ('x64', 62)]) {
    final sdk = Platform.environment['OHOS_SDK_HOME'];
    test(
      'builds and routes a real OHOS $arch cdylib',
      () async {
        final crate = Directory.fromUri(fixture.uri.resolve('native crate/'));
        await Directory.fromUri(
          crate.uri.resolve('src/'),
        ).create(recursive: true);
        await File.fromUri(crate.uri.resolve('Cargo.toml')).writeAsString('''
[workspace]
[package]
name = "probe-crate"
version = "0.1.0"
edition = "2021"
[lib]
crate-type = ["cdylib"]
[features]
default = ["wrong"]
wrong = []
probe = []
''');
        await File.fromUri(crate.uri.resolve('src/lib.rs')).writeAsString('''
#[cfg(any(feature = "wrong", not(feature = "probe"), not(target_env = "ohos")))]
compile_error!("incorrect feature selection or target");
#[no_mangle]
pub extern "C" fn probe() -> u32 { 42 }
''');
        final input = _createBuildInput(
          fixture,
          os: arch == 'arm64' ? 'linux' : 'ohos',
          arch: arch,
          sdk: Directory(sdk!).absolute.uri,
        );
        final output = BuildOutputBuilder();
        await const CaliveneNativeAssetsBuilder(
          cratePath: 'native crate',
          assetName: 'binding.dart',
          buildMode: CaliveneBuildMode.debug,
          enableDefaultFeatures: false,
          features: ['probe'],
          extraCargoBuildArgs: ['--offline'],
        ).run(input: input, output: output);
        final result = output.build();
        final asset = result.assets.code.single;
        expect(asset.id, 'package:calivene_package/binding.dart');
        expect(asset.linkMode, isA<DynamicLoadingBundled>());
        expect(asset.file!.path, endsWith('/debug/libprobe_crate.so'));
        expect(result.dependencies, containsAll([crate.uri, asset.file]));
        final bytes = await File.fromUri(asset.file!).openRead(0, 20).first;
        expect(bytes.take(4), [0x7f, 0x45, 0x4c, 0x46]);
        expect(bytes[18], machine);
      },
      skip: sdk == null
          ? 'Requires OHOS_SDK_HOME and Rust OHOS targets'
          : false,
    );
  }

  test(
    'builder defaults to generated IO asset, rust crate path, and release build mode',
    () {
      const builder = CaliveneNativeAssetsBuilder();

      expect(builder.assetName, 'src/rust/calivene_generated.io.dart');
      expect(builder.cratePath, 'rust');
      expect(builder.buildMode, native_toolchain_rust.BuildMode.release);
    },
  );

  test('builder keeps explicit build mode override', () {
    const builder = CaliveneNativeAssetsBuilder(
      buildMode: native_toolchain_rust.BuildMode.debug,
    );

    expect(builder.buildMode, native_toolchain_rust.BuildMode.debug);
  });

  test('buildInputForHost uses short Windows output directory', () async {
    final input = _createBuildInput(fixture);
    final adjusted = await buildInputForHost(isWindows: true, input: input);
    final shortOutputDirectoryShared = adjusted.outputDirectoryShared;
    final shortOutputDirectorySharedPath = Directory.fromUri(
      shortOutputDirectoryShared,
    ).path;

    expect(
      shortOutputDirectorySharedPath,
      startsWith(
        '${Directory.systemTemp.path}${Platform.pathSeparator}'
        'calivene_native_assets_',
      ),
    );
    expect(shortOutputDirectoryShared, isNot(input.outputDirectoryShared));
    expect(adjusted.json, {
      ...input.json,
      'out_dir_shared': shortOutputDirectorySharedPath,
    });
    expect(
      Directory.fromUri(adjusted.outputDirectory).path,
      startsWith(shortOutputDirectorySharedPath),
    );
  });

  test('buildInputForHost keeps non-Windows input unchanged', () async {
    final input = _createBuildInput(fixture);

    expect(
      await buildInputForHost(isWindows: false, input: input),
      same(input),
    );
  });
}

BuildInput _createBuildInput(
  Directory fixture, {
  String? os,
  String arch = 'arm64',
  Uri? sdk,
  String mode = 'dynamic',
}) {
  final builder = BuildInputBuilder()
    ..setupShared(
      packageRoot: fixture.uri,
      packageName: 'calivene_package',
      outputDirectoryShared: fixture.uri.resolve('calivene-long/'),
      outputFile: fixture.uri.resolve('output.json'),
    )
    ..setupBuildInput();
  builder.config.setupBuild(linkingEnabled: false);
  if (os != null) {
    final bin = sdk?.resolve('llvm/bin/');
    final exe = Platform.isWindows ? '.exe' : '';
    CodeAssetExtension(
      targetOS: os == 'ohos' ? OS.linux : OS.fromString(os),
      targetArchitecture: Architecture.fromString(arch),
      linkModePreference: LinkModePreference.fromString(mode),
      cCompiler: bin == null
          ? null
          : CCompilerConfig(
              compiler: bin.resolve('clang$exe'),
              archiver: bin.resolve('llvm-ar$exe'),
              linker: bin.resolve('ld.lld$exe'),
            ),
    ).setupBuildInput(builder);
    if (os == 'ohos') {
      final config = builder.json['config'] as Map;
      ((config['extensions'] as Map)['code_assets'] as Map)['target_os'] = os;
    }
  }
  return builder.build();
}
