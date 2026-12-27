// ignore_for_file: avoid_print

import 'dart:convert';
import 'dart:io';

import 'package:args/command_runner.dart';
import 'package:build_cli_annotations/build_cli_annotations.dart';
import 'package:dio/dio.dart';
import 'package:calivene_internal/src/makefile_dart/consts.dart';
import 'package:calivene_internal/src/utils/makefile_dart_infra.dart';
import 'package:calivene_config/calivene_config.dart';
import 'package:retry/retry.dart';

part 'released_version.g.dart';

List<Command<void>> createCommands() {
  return [
    SimpleConfigCommand(
      'get-released-version',
      getReleasedVersion,
      _$populateGetReleasedVersionConfigParser,
      _$parseGetReleasedVersionConfigResult,
    ),
  ];
}

@CliOptions()
class GetReleasedVersionConfig {
  final String? version;

  const GetReleasedVersionConfig({this.version});
}

Future<void> getReleasedVersion(GetReleasedVersionConfig config) async {
  final statuses = await fetchReleasePackageStatuses(
    targetVersion: config.version,
  );
  print(
    const JsonEncoder.withIndent('  ')
        .convert(buildReleasePackageStatusOutput(statuses)),
  );
}

class ReleasePackageStatus {
  final String registry;
  final String name;
  final String manifestVersion;
  final String? releasedVersion;

  const ReleasePackageStatus({
    required this.registry,
    required this.name,
    required this.manifestVersion,
    required this.releasedVersion,
  });

  bool get isReleased => manifestVersion == releasedVersion;

  Map<String, Object?> toJson() => {
    'registry': registry,
    'name': name,
    'manifestVersion': manifestVersion,
    'releasedVersion': releasedVersion,
    'isReleased': isReleased,
  };
}

typedef ReleaseMetadataFetcher = Future<Map<String, dynamic>> Function(Uri uri);
typedef DartPackageManifestFetcher = String Function(String package);

Future<List<ReleasePackageStatus>> fetchReleasePackageStatuses({
  String? targetVersion,
  ReleaseMetadataFetcher fetcher = fetchReleaseMetadata,
  DartPackageManifestFetcher dartPackageManifestFetcher =
      _defaultDartPackageManifestFetcher,
}) async {
  final rustVersion = targetVersion ?? getWorkspaceRustVersion();
  final dartPackages = [
    for (final package in kDartPublishedPackages)
      parseDartPackageManifest(dartPackageManifestFetcher(package)),
  ];

  return [
    ReleasePackageStatus(
      registry: 'crates.io',
      name: kRustPackageName,
      manifestVersion: rustVersion,
      releasedVersion: await fetchCratesIoReleasedVersion(
        kRustPackageName,
        fetcher: fetcher,
      ),
    ),
    for (final package in dartPackages)
      ReleasePackageStatus(
        registry: 'pub.dev',
        name: package.name,
        manifestVersion: targetVersion ?? package.version,
        releasedVersion: await fetchPubDevReleasedVersion(
          package.name,
          targetVersion: targetVersion ?? package.version,
          fetcher: fetcher,
        ),
      ),
  ];
}

Map<String, Object?> buildReleasePackageStatusOutput(
  List<ReleasePackageStatus> statuses,
) => {
  'allReleased': statuses.every((status) => status.isReleased),
  'packages': statuses.map((status) => status.toJson()).toList(),
};

Future<String?> fetchCratesIoReleasedVersion(
  String package, {
  ReleaseMetadataFetcher fetcher = fetchReleaseMetadata,
}) async {
  final json = await fetcher(Uri.https('crates.io', '/api/v1/crates/$package'));
  return parseCratesIoReleasedVersion(json);
}

String? parseCratesIoReleasedVersion(Map<String, dynamic> json) =>
    (json['crate'] as Map<String, dynamic>?)?['max_version'] as String?;

Future<String?> fetchPubDevReleasedVersion(
  String package, {
  String? targetVersion,
  ReleaseMetadataFetcher fetcher = fetchReleaseMetadata,
}) async {
  final json = await fetcher(Uri.https('pub.dev', '/api/packages/$package'));
  return parsePubDevReleasedVersion(json, targetVersion: targetVersion);
}

String? parsePubDevReleasedVersion(
  Map<String, dynamic> json, {
  String? targetVersion,
}) {
  if (targetVersion != null && pubDevVersions(json).contains(targetVersion)) {
    return targetVersion;
  }

  return (json['latest'] as Map<String, dynamic>?)?['version'] as String?;
}

Set<String> pubDevVersions(Map<String, dynamic> json) =>
    ((json['versions'] as List<dynamic>?) ?? [])
        .whereType<Map<String, dynamic>>()
        .where((version) => version['retracted'] != true)
        .map((version) => version['version'])
        .whereType<String>()
        .toSet();

({String name, String version}) parseDartPackageManifest(String raw) {
  final yaml = decodeYaml(raw);
  return (name: yaml['name'] as String, version: yaml['version'] as String);
}

String _defaultDartPackageManifestFetcher(String package) =>
    File('${exec.pwd}$package/pubspec.yaml').readAsStringSync();

Future<Map<String, dynamic>> fetchReleaseMetadata(Uri uri) async {
  final client = Dio(
    BaseOptions(
      connectTimeout: const Duration(seconds: 15),
      receiveTimeout: const Duration(seconds: 25),
      followRedirects: false,
      headers: {
        if (uri.host == 'api.github.com' &&
            Platform.environment['GH_TOKEN'] != null)
          'Authorization': 'Bearer ${Platform.environment['GH_TOKEN']}',
        'User-Agent':
            'Calivene release checks (+https://github.com/blueokanna/Calivene)',
      },
    ),
  );
  final response = await retry(
    () => client.getUri<Map<String, dynamic>>(uri),
    maxAttempts: 3,
    retryIf: (error) {
      if (error is! DioException) return false;
      final status = error.response?.statusCode;
      return status == null || status == 429 || status >= 500;
    },
  ).whenComplete(() => client.close(force: true));
  final data = response.data;
  if (data == null) {
    throw Exception('No release metadata returned from $uri');
  }
  return data;
}

String getWorkspaceRustVersion() =>
    parseWorkspaceRustVersion(File('${exec.pwd}Cargo.toml').readAsStringSync());

String parseWorkspaceRustVersion(String raw) =>
    decodeToml(raw)['package']['version'] as String;
