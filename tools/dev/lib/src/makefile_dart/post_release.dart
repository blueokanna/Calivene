// ignore_for_file: avoid_print

import 'dart:convert';
import 'dart:io';

import 'package:args/command_runner.dart';
import 'package:build_cli_annotations/build_cli_annotations.dart';
import 'package:dio/dio.dart';
import 'package:calivene_internal/src/makefile_dart/consts.dart';
import 'package:calivene_internal/src/makefile_dart/released_version.dart';
import 'package:calivene_internal/src/makefile_dart/test.dart';
import 'package:calivene_internal/src/utils/makefile_dart_infra.dart';
import 'package:pub_semver/pub_semver.dart';

part 'post_release.g.dart';

List<Command<void>> createCommands() {
  return [
    SimpleCommand('post-release-plan', postReleasePlan),
    SimpleConfigCommand(
      'post-release-mimic-quickstart',
      postReleaseMimicQuickstart,
      _$populatePostReleaseConfigParser,
      _$parsePostReleaseConfigResult,
    ),
  ];
}

@CliOptions()
class PostReleaseConfig {
  final CodegenInstallMode codegenInstallMode;
  final ReleaseChannel releaseChannel;
  final String? releaseVersion;
  @CliOption(defaultsTo: IntegrateExampleBackend.cargokit)
  final IntegrateExampleBackend integrationBackend;

  const PostReleaseConfig({
    required this.codegenInstallMode,
    required this.releaseChannel,
    this.releaseVersion,
    required this.integrationBackend,
  });
}

Future<void> postReleaseMimicQuickstart(PostReleaseConfig config) async {
  final version = config.releaseVersion;
  if (version != null &&
      validateReleaseVersion(version).isPreRelease !=
          (config.releaseChannel == ReleaseChannel.unstable)) {
    throw ArgumentError('Version $version does not match the release channel');
  }
  final versionRequirement = version == null
      ? await resolveCodegenVersionRequirement(config.releaseChannel)
      : '=$version';

  if (versionRequirement == null) {
    print(
      'Post-release codegen install skipped: '
      'release_channel=${config.releaseChannel.name} '
      'codegen_install_mode=${config.codegenInstallMode.name} '
      'integration_backend=${config.integrationBackend.name} '
      'package=$kRustPackageName '
      'reason=no newer unstable version',
    );
    return;
  }

  print(
    'Post-release codegen install: '
    'release_channel=${config.releaseChannel.name} '
    'codegen_install_mode=${config.codegenInstallMode.name} '
    'integration_backend=${config.integrationBackend.name} '
    'package=$kRustPackageName '
    'version_requirement=$versionRequirement',
  );

  final expected = versionRequirement.substring(1);
  final installed = await quickstartStepInstall(
    config.codegenInstallMode,
    versionConstraint: versionRequirement,
  );
  try {
    await MimicQuickstartTester(
      integrationBackend: config.integrationBackend,
      installedRoot: installed.path,
    ).test(expectedVersion: expected);
  } finally {
    await installed.delete(recursive: true);
  }
}

enum CodegenInstallMode { cargoInstall, cargoBinstall }

enum ReleaseChannel { stable, unstable }

/// Freeze both registries once, before starting platform builds.
List<String> selectReleaseVersions({
  required Map<String, dynamic> crates,
  required Map<String, dynamic> pub,
  String? requested,
}) {
  final wanted = requested?.replaceFirst(RegExp('^v'), '');
  final versions = <String>[];
  if (wanted != null && wanted.isNotEmpty) {
    if (!codegenVersions(crates).contains(validateReleaseVersion(wanted))) {
      throw StateError(
        'No unyanked $kRustPackageName $wanted with codegen on crates.io',
      );
    }
    versions.add(wanted);
  } else {
    if (requested == 'v') {
      throw const FormatException('Missing version after v');
    }
    for (final channel in ReleaseChannel.values) {
      final version = selectCodegenVersion(crates, channel);
      if (version != null) versions.add(version);
    }
  }
  final hosted = pubDevVersions(pub);
  for (final version in versions) {
    if (!hosted.contains(version)) {
      throw StateError(
        'Missing or retracted $kRustPackageName $version on pub.dev',
      );
    }
  }
  return versions;
}

List<Map<String, String>> quickstartMatrix(
  String version, {
  required bool binaries,
}) {
  final channel = validateReleaseVersion(version).isPreRelease
      ? 'unstable'
      : 'stable';
  return [
    for (final image in ['ubuntu-24.04', 'windows-2025', 'macos-15-intel'])
      for (final backend in [
        'cargokit',
        if (image != 'macos-15-intel') 'native-assets',
      ])
        for (final mode in [
          'cargo-install',
          if (binaries && backend == 'cargokit') 'cargo-binstall',
        ])
          {
            'image': image,
            'integration_backend': backend,
            'codegen_install_mode': mode,
            'release_channel': channel,
            'version': version,
          },
  ];
}

Future<void> postReleasePlan() async {
  final env = Platform.environment;
  final crates = await fetchCratesIoMetadata(kRustPackageName);
  final pub = await fetchReleaseMetadata(
    Uri.https('pub.dev', '/api/packages/$kRustPackageName'),
  );
  final versions = selectReleaseVersions(
    crates: crates,
    pub: pub,
    requested: env['CALIVENE_RELEASE_VERSION'],
  );
  final include = <Map<String, String>>[];
  final summary = StringBuffer('## Published packages\n\n');
  for (final version in versions) {
    final binaries = await _hasPublishedRelease(version);
    if (!binaries && env['CALIVENE_REQUIRE_BINARIES'] == 'true') {
      throw StateError(
        'Expected GitHub Release v$version with codegen binaries',
      );
    }
    include.addAll(quickstartMatrix(version, binaries: binaries));
    summary.writeln(
      '- [crates.io](https://crates.io/crates/calivene/$version) and '
      '[pub.dev](https://pub.dev/packages/calivene/versions/$version) · `$version` · '
      '${binaries ? 'cargo install and cargo binstall' : 'cargo install only (no published GitHub Release)'}',
    );
  }
  final matrix = jsonEncode({'include': include});
  print(summary);
  print(matrix);
  if (env['GITHUB_OUTPUT'] case final output?) {
    await File(output).writeAsString('matrix=$matrix\n', mode: FileMode.append);
  }
  if (env['GITHUB_STEP_SUMMARY'] case final file?) {
    await File(file).writeAsString('$summary\n', mode: FileMode.append);
  }
}

Future<bool> _hasPublishedRelease(String version) async {
  final repository =
      Platform.environment['GITHUB_REPOSITORY'] ?? 'blueokanna/Calivene';
  try {
    final release = await fetchReleaseMetadata(
      Uri.https('api.github.com', '/repos/$repository/releases/tags/v$version'),
    );
    if (release['tag_name'] != 'v$version' || release['draft'] != false) {
      throw StateError('Invalid GitHub release for $version');
    }
    return true;
  } on DioException catch (error) {
    if (error.response?.statusCode == 404) return false;
    rethrow;
  }
}

typedef CratesIoMetadataFetcher = Future<Map<String, dynamic>> Function(
  String package,
);

Future<String?> resolveCodegenVersionRequirement(
  ReleaseChannel channel, {
  CratesIoMetadataFetcher fetcher = fetchCratesIoMetadata,
}) async {
  final version = selectCodegenVersion(
    await fetcher(kRustPackageName),
    channel,
  );
  return version == null ? null : '=$version';
}

Version validateReleaseVersion(String value) {
  final version = Version.parse(value);
  if (version.toString() != value || version.build.isNotEmpty) {
    throw FormatException('Expected an exact release version', value);
  }
  return version;
}

List<Version> codegenVersions(Map<String, dynamic> metadata) {
  final versions = [
    for (final entry in metadata['versions'] as List)
      if (entry is Map &&
          entry['yanked'] != true &&
          entry['features'] is Map &&
          (entry['features'] as Map).containsKey('codegen'))
        validateReleaseVersion(entry['num'] as String),
  ]..sort();
  return versions;
}

String? selectCodegenVersion(
  Map<String, dynamic> metadata,
  ReleaseChannel channel,
) {
  final versions = codegenVersions(metadata);
  final stable = versions.where((v) => !v.isPreRelease).lastOrNull;
  if (channel == ReleaseChannel.stable) {
    if (stable == null) {
      throw StateError('No stable $kRustPackageName version with codegen');
    }
    return stable.toString();
  }
  return versions
      .where((v) => v.isPreRelease && (stable == null || v > stable))
      .lastOrNull
      ?.toString();
}

Future<String?> resolvePreviousCodegenVersion(
  String currentVersion, {
  CratesIoMetadataFetcher fetcher = fetchCratesIoMetadata,
}) async {
  final current = Version.parse(currentVersion);
  final Map<String, dynamic> metadata;
  try {
    metadata = await fetcher(kRustPackageName);
  } on DioException catch (error) {
    if (error.response?.statusCode == 404) return null;
    rethrow;
  }

  final candidates = codegenVersions(metadata)
      .where((version) => !version.isPreRelease && version < current);
  return candidates.lastOrNull?.toString();
}

Future<Map<String, dynamic>> fetchCratesIoMetadata(String package) =>
    fetchReleaseMetadata(Uri.https('crates.io', '/api/v1/crates/$package'));

Future<Directory> quickstartStepInstall(
  CodegenInstallMode mode, {
  required String versionConstraint,
}) async {
  final version = validateReleaseVersion(versionConstraint.substring(1));
  if (versionConstraint != '=$version') {
    throw ArgumentError.value(versionConstraint, 'versionConstraint');
  }
  final root = await Directory.systemTemp.createTemp('calivene_codegen_');
  final bin = Directory('${root.path}/bin');
  try {
    final args = switch (mode) {
      CodegenInstallMode.cargoInstall => [
        'install',
        '$kRustPackageName@$versionConstraint',
        '--locked',
        ...kCodegenCargoFlags.split(' '),
        '--root',
        root.path,
      ],
      CodegenInstallMode.cargoBinstall => [
        'binstall',
        '-y',
        '--strategies',
        'crate-meta-data',
        '--no-track',
        '--install-path',
        bin.path,
        '$kRustPackageName@$versionConstraint',
      ],
    };
    await bin.create();
    final process = await Process.start(
      'cargo',
      args,
      mode: ProcessStartMode.inheritStdio,
    );
    final status = await process.exitCode;
    if (status != 0) {
      throw ProcessException('cargo', args, 'Install failed', status);
    }
    final cli =
        '${bin.path}/calivene_codegen${Platform.isWindows ? '.exe' : ''}';
    final result = await Process.run(cli, ['--version']);
    if (result.exitCode != 0 ||
        result.stdout.toString().trim() != 'calivene_codegen $version') {
      throw StateError(
        'Expected calivene_codegen $version, got ${result.stdout} ${result.stderr}',
      );
    }
    return root;
  } catch (_) {
    await root.delete(recursive: true);
    rethrow;
  }
}
