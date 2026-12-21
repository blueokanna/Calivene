// This is copied from Cargokit (which is the official way to use it currently)
// Details: https://github.com/blueokanna/Calivene/blob/main/website/docs/manual/integrate/02-builtin.md

import 'dart:io';

import 'package:calivene_config/calivene_config.dart';
import 'package:collection/collection.dart';
import 'package:ed25519_edwards/ed25519_edwards.dart';
import 'package:hex/hex.dart';
import 'package:logging/logging.dart';
import 'package:path/path.dart' as path;

import 'builder.dart';
import 'environment.dart';
import 'rustup.dart';

final _log = Logger('options');

typedef ConfigMap = Map<String, dynamic>;

T _load<T>(File file, T Function(ConfigMap) parse) {
  final data = decodeYaml(file.readAsStringSync(), path: file.path);
  try {
    return parse(data);
  } on FormatException catch (error) {
    throw FormatException('${file.path}: ${error.message}');
  }
}

void _checkKeys(ConfigMap data, String section, Set<String> allowed) {
  for (final name in data.keys) {
    if (!allowed.contains(name)) {
      throw FormatException(
        'Unknown $section option "$name". Expected ${allowed.join(', ')}.',
      );
    }
  }
}

enum Toolchain { stable, beta, nightly }

class CargoBuildOptions {
  final Toolchain toolchain;
  final List<String> flags;

  CargoBuildOptions({required this.toolchain, required this.flags});

  static CargoBuildOptions parse(ConfigMap data) {
    _checkKeys(data, 'cargo', const {'toolchain', 'extra_flags'});
    final name = data.containsKey('toolchain') ? data['toolchain'] : 'stable';
    final toolchain = Toolchain.values.firstWhereOrNull(
      (item) => item.name == name,
    );
    if (toolchain == null) {
      throw FormatException(
        'Unknown cargo.toolchain "$name". Expected stable, beta or nightly.',
      );
    }
    final flags = data.containsKey('extra_flags')
        ? data['extra_flags']
        : const <String>[];
    if (flags is! List || flags.any((flag) => flag is! String)) {
      throw const FormatException(
        'cargo.extra_flags must be a list of strings',
      );
    }
    return CargoBuildOptions(
      toolchain: toolchain,
      flags: List<String>.from(flags),
    );
  }
}

class PrecompiledBinaries {
  final String uriPrefix;
  final PublicKey publicKey;

  PrecompiledBinaries({required this.uriPrefix, required this.publicKey});

  static PrecompiledBinaries parse(Object? data) {
    if (data case {'url_prefix': String url, 'public_key': String key}) {
      if (key.length != 64 || !RegExp(r'^[0-9a-fA-F]+$').hasMatch(key)) {
        throw const FormatException(
          'precompiled_binaries.public_key must contain 32 hexadecimal bytes',
        );
      }
      return PrecompiledBinaries(
        uriPrefix: url,
        publicKey: PublicKey(HEX.decode(key)),
      );
    }
    throw const FormatException(
      'precompiled_binaries requires string fields url_prefix and public_key',
    );
  }
}

class CargokitCrateOptions {
  CargokitCrateOptions({this.cargo = const {}, this.precompiledBinaries});

  final Map<BuildConfiguration, CargoBuildOptions> cargo;
  final PrecompiledBinaries? precompiledBinaries;

  static CargokitCrateOptions parse(ConfigMap data) {
    _checkKeys(data, 'cargokit', const {'cargo', 'precompiled_binaries'});
    final options = <BuildConfiguration, CargoBuildOptions>{};
    if (data.containsKey('cargo')) {
      final cargo = data['cargo'];
      if (cargo is! ConfigMap) {
        throw const FormatException('cargo must be a map');
      }
      for (final entry in cargo.entries) {
        final config = BuildConfiguration.values.firstWhereOrNull(
          (item) => item.name == entry.key,
        );
        if (config == null) {
          throw FormatException(
            'Unknown build configuration cargo.${entry.key}',
          );
        }
        final value = entry.value;
        if (value is! ConfigMap) {
          throw FormatException('cargo.${entry.key} must be a map');
        }
        options[config] = CargoBuildOptions.parse(value);
      }
    }
    return CargokitCrateOptions(
      cargo: options,
      precompiledBinaries: data.containsKey('precompiled_binaries')
          ? PrecompiledBinaries.parse(data['precompiled_binaries'])
          : null,
    );
  }

  static CargokitCrateOptions load({required String manifestDir}) {
    final file = File(path.join(manifestDir, 'cargokit.yaml'));
    return file.existsSync() ? _load(file, parse) : CargokitCrateOptions();
  }
}

class CargokitUserOptions {
  static bool defaultUsePrecompiledBinaries() =>
      Rustup.executablePath() == null;

  CargokitUserOptions({
    required this.usePrecompiledBinaries,
    required this.verboseLogging,
  });

  static CargokitUserOptions parse(ConfigMap data) {
    _checkKeys(data, 'cargokit', const {
      'use_precompiled_binaries',
      'verbose_logging',
    });
    for (final entry in data.entries) {
      if (entry.value is! bool) {
        throw FormatException('${entry.key} must be a boolean');
      }
    }
    return CargokitUserOptions(
      usePrecompiledBinaries:
          data['use_precompiled_binaries'] as bool? ??
          defaultUsePrecompiledBinaries(),
      verboseLogging: data['verbose_logging'] as bool? ?? false,
    );
  }

  static CargokitUserOptions load() {
    var dir = Directory(Environment.rootProjectDir);
    while (dir.parent.path != dir.path) {
      final file = File(path.join(dir.path, 'cargokit_options.yaml'));
      if (file.existsSync()) {
        final options = _load(file, parse);
        if (options.verboseLogging) {
          _log.info('Found user options file at ${file.path}');
        }
        return options;
      }
      dir = dir.parent;
    }
    return parse(const {});
  }

  final bool usePrecompiledBinaries;
  final bool verboseLogging;
}
