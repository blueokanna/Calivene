import 'dart:convert';
import 'dart:io';

import 'package:calivene_internal/src/makefile_dart/ci_plan.dart';
import 'package:test/test.dart';

void main() {
  group('CI job matrix snapshot', () {
    test('kCiJobs stays in sync with ci.yaml matrices', () {
      expect(_prettyJson(_ciJobsSnapshot()), _readSnapshot('full'));
    });
  });

  group('CI filter planning', () {
    test('full-like filters enable every job and full matrices', () {
      for (final filter in ['full', '*', '', '  ']) {
        final plan = buildCiPlan(filter: filter, automaticCiDisabled: false);

        expect(
          plan.enabledJobs,
          kCiJobs.map((job) => job.id).toSet(),
          reason: filter,
        );
        expect(
          plan.enabledJobs,
          contains(
            'generate_run_calivene_codegen_command_generate_from_scratch',
          ),
          reason: filter,
        );
        expect(plan.matrixByJob['test_dart_web'], {
          'include': [
            for (final package in [
              'dart',
              'examples--dart_minimal',
              'examples--pure_dart',
              'examples--pure_dart_pde',
            ])
              for (final wasm in [false, true])
                {'package': package, 'wasm': wasm},
          ],
        }, reason: filter);
      }
    });

    test('automatic disable suppresses every job regardless of filter', () {
      for (final filter in [
        'full',
        'test_dart_web[package=dart]',
        'lint_rust_primary',
      ]) {
        final plan = buildCiPlan(filter: filter, automaticCiDisabled: true);

        expect(plan.enabledJobs, isEmpty, reason: filter);
        expect(plan.matrixByJob['test_dart_web'], {'include': []});
      }
    });

    test('single non-matrix job filter enables just that job', () {
      final plan = buildCiPlan(
        filter: 'lint_rust_primary',
        automaticCiDisabled: false,
      );

      expect(plan.enabledJobs, {'lint_rust_primary'});
      expect(plan.matrixByJob.values, everyElement({'include': []}));
    });

    test('comma-separated job filters combine matrix and non-matrix jobs', () {
      final plan = buildCiPlan(
        filter: 'lint_dart_primary,test_dart_web[package=examples--pure_dart]',
        automaticCiDisabled: false,
      );

      expect(plan.enabledJobs, {'lint_dart_primary', 'test_dart_web'});
      expect(plan.matrixByJob['test_dart_web'], {
        'include': [
          for (final wasm in [false, true])
            {'package': 'examples--pure_dart', 'wasm': wasm},
        ],
      });
    });

    test('comma-separated whole job filters enable each selected job', () {
      final plan = buildCiPlan(
        filter: 'lint_dart_primary,test_dart_web',
        automaticCiDisabled: false,
      );

      expect(plan.enabledJobs, {'lint_dart_primary', 'test_dart_web'});
      expect(plan.matrixByJob['test_dart_web'], {
        'include': [
          for (final package in [
            'dart',
            'examples--dart_minimal',
            'examples--pure_dart',
            'examples--pure_dart_pde',
          ])
            for (final wasm in [false, true])
              {'package': package, 'wasm': wasm},
        ],
      });
    });

    test('matrix job without brackets enables its full matrix', () {
      final plan = buildCiPlan(
        filter: 'test_dart_valgrind',
        automaticCiDisabled: false,
      );

      expect(plan.enabledJobs, {'test_dart_valgrind'});
      expect(plan.matrixByJob['test_dart_valgrind'], {
        'include': [
          {'package': 'examples--dart_minimal'},
          {'package': 'examples--pure_dart'},
          {'package': 'examples--pure_dart_pde'},
        ],
      });
    });

    test('single package filter selects one dart web entry', () {
      final plan = buildCiPlan(
        filter: 'test_dart_web[package=examples--pure_dart_pde]',
        automaticCiDisabled: false,
      );

      expect(plan.enabledJobs, {'test_dart_web'});
      expect(plan.matrixByJob['test_dart_web'], {
        'include': [
          for (final wasm in [false, true])
            {'package': 'examples--pure_dart_pde', 'wasm': wasm},
        ],
      });
    });

    test('wasm dimension filter selects one dart web entry', () {
      final plan = buildCiPlan(
        filter: 'test_dart_web[package=examples--pure_dart_pde,wasm=true]',
        automaticCiDisabled: false,
      );

      expect(plan.enabledJobs, {'test_dart_web'});
      expect(plan.matrixByJob['test_dart_web'], {
        'include': [
          {'package': 'examples--pure_dart_pde', 'wasm': true},
        ],
      });
    });

    test('same dimension OR filter selects multiple entries', () {
      final plan = buildCiPlan(
        filter: 'test_dart_web[package=dart|examples--pure_dart_pde]',
        automaticCiDisabled: false,
      );

      expect(plan.enabledJobs, {'test_dart_web'});
      expect(plan.matrixByJob['test_dart_web'], {
        'include': [
          for (final package in ['dart', 'examples--pure_dart_pde'])
            for (final wasm in [false, true])
              {'package': package, 'wasm': wasm},
        ],
      });
    });

    test('multiple dimensions are ANDed for dart native', () {
      final plan = buildCiPlan(
        filter: 'test_dart_native[image=ubuntu-24.04,package=tools--dev]',
        automaticCiDisabled: false,
      );

      expect(plan.enabledJobs, {'test_dart_native'});
      expect(plan.matrixByJob['test_dart_native'], {
        'include': [
          {'image': 'ubuntu-24.04', 'package': 'tools--dev'},
        ],
      });
    });

    test('excluded matrix combinations stay excluded before filtering', () {
      expect(
        () => buildCiPlan(
          filter: 'test_dart_native[image=windows-2025,package=tools--dev]',
          automaticCiDisabled: false,
        ),
        throwsFormatException,
      );
    });

    test('nested info dimensions can be filtered by platform and package', () {
      final plan = buildCiPlan(
        filter: 'test_flutter_native_desktop[platform=linux,package=examples--gallery|examples--flutter_via_integrate]',
        automaticCiDisabled: false,
      );

      expect(plan.enabledJobs, {'test_flutter_native_desktop'});
      expect(plan.matrixByJob['test_flutter_native_desktop'], {
        'include': [
          {
            'info': {
              'image': 'ubuntu-latest',
              'platform': 'linux',
              'package': 'examples--flutter_via_integrate',
            },
          },
          {
            'info': {
              'image': 'ubuntu-latest',
              'platform': 'linux',
              'package': 'examples--gallery',
            },
          },
        ],
      });
    });

    test('nested info dimensions can be filtered by image and version', () {
      final plan = buildCiPlan(
        filter: 'test_rust[image=ubuntu-latest,version=nightly|1.89.0]',
        automaticCiDisabled: false,
      );

      expect(plan.enabledJobs, {'test_rust'});
      expect(plan.matrixByJob['test_rust'], {
        'include': [
          {
            'info': {'image': 'ubuntu-latest', 'version': 'nightly'},
          },
          {
            'info': {'image': 'ubuntu-latest', 'version': '1.89.0'},
          },
        ],
      });
    });

    test('numeric matrix values are matched as strings', () {
      final plan = buildCiPlan(
        filter: 'test_flutter_native_android[package=examples--flutter_via_create,device=pixel,api-level=35]',
        automaticCiDisabled: false,
      );

      expect(plan.enabledJobs, {'test_flutter_native_android'});
      expect(plan.matrixByJob['test_flutter_native_android'], {
        'include': [
          {
            'package': 'examples--flutter_via_create',
            'device': 'pixel',
            'api-level': 35,
          },
        ],
      });
    });

    test('quickstart smoke matrix can be filtered by platform and device', () {
      final plan = buildCiPlan(
        filter: 'test_flutter_quickstart_smoke[platform=web,device=chrome,package=examples--flutter_via_create]',
        automaticCiDisabled: false,
      );

      expect(plan.enabledJobs, {'test_flutter_quickstart_smoke'});
      expect(plan.matrixByJob['test_flutter_quickstart_smoke'], {
        'include': [
          {
            'info': {
              'image': 'ubuntu-latest',
              'platform': 'web',
              'target': 'web',
              'device': 'chrome',
              'package': 'examples--flutter_via_create',
              'package_path': 'examples/flutter_via_create',
            },
          },
        ],
      });
    });

    test('single NixOS Flutter smoke filter selects one entry', () {
      final plan = buildCiPlan(
        filter: 'test_flutter_quickstart_smoke[platform=nixos]',
        automaticCiDisabled: false,
      );

      expect(plan.enabledJobs, {'test_flutter_quickstart_smoke'});
      expect(plan.matrixByJob['test_flutter_quickstart_smoke'], {
        'include': [
          {
            'info': {
              'image': 'ubuntu-latest',
              'platform': 'nixos',
              'target': 'desktop',
              'device': 'linux',
              'package': 'examples--flutter_via_create',
              'package_path': 'examples/flutter_via_create',
            },
          },
        ],
      });
    });

    test('values containing spaces are accepted verbatim', () {
      final plan = buildCiPlan(
        filter: 'test_flutter_native_ios[device=iPhone 17 Pro Max Simulator (26.5),package=examples--rust_ui_counter--ui]',
        automaticCiDisabled: false,
      );

      expect(plan.enabledJobs, {'test_flutter_native_ios'});
      expect(plan.matrixByJob['test_flutter_native_ios'], {
        'include': [
          {
            'package': 'examples--rust_ui_counter--ui',
            'device': 'iPhone 17 Pro Max Simulator (26.5)',
          },
        ],
      });
    });

    test('duplicate filters merge values for the same dimension', () {
      final plan = buildCiPlan(
        filter: 'test_dart_web[package=dart,package=examples--pure_dart]',
        automaticCiDisabled: false,
      );

      expect(plan.matrixByJob['test_dart_web'], {
        'include': [
          for (final package in ['dart', 'examples--pure_dart'])
            for (final wasm in [false, true])
              {'package': package, 'wasm': wasm},
        ],
      });
    });

    test('repeated matrix job filters are unioned', () {
      final plan = buildCiPlan(
        filter: 'test_rust[image=ubuntu-latest,version=nightly],test_rust[image=ubuntu-latest,version=1.89.0]',
        automaticCiDisabled: false,
      );

      expect(plan.enabledJobs, {'test_rust'});
      expect(plan.matrixByJob['test_rust'], {
        'include': [
          {
            'info': {'image': 'ubuntu-latest', 'version': 'nightly'},
          },
          {
            'info': {'image': 'ubuntu-latest', 'version': '1.89.0'},
          },
        ],
      });
    });

    test(
      'repeated matrix job filters deduplicate by original matrix order',
      () {
        final plan = buildCiPlan(
          filter: 'test_dart_web[package=examples--pure_dart_pde],test_dart_web[package=dart|examples--pure_dart_pde]',
          automaticCiDisabled: false,
        );

        expect(plan.enabledJobs, {'test_dart_web'});
        expect(plan.matrixByJob['test_dart_web'], {
          'include': [
            for (final package in ['dart', 'examples--pure_dart_pde'])
              for (final wasm in [false, true])
                {'package': package, 'wasm': wasm},
          ],
        });
      },
    );

    test('generated JSON output keeps GitHub Actions shape', () {
      final plan = buildCiPlan(
        filter:
            'lint_rust_primary,test_dart_web[package=examples--pure_dart_pde]',
        automaticCiDisabled: false,
      );

      final json = jsonDecode(jsonEncode(buildCiPlanOutput(plan)));

      expect(json['lint_rust_primary'], {'enable': true});
      expect(json['test_dart_web'], {
        'enable': true,
        'matrix': {
          'include': [
            for (final wasm in [false, true])
              {'package': 'examples--pure_dart_pde', 'wasm': wasm},
          ],
        },
      });
      expect(json['test_rust'], {
        'enable': false,
        'matrix': {'include': []},
      });
    });
  });

  group('Documented ci_filter skill examples', () {
    test('full', () {
      final plan = buildCiPlan(filter: 'full', automaticCiDisabled: false);
      final fullPlan = buildCiPlan(filter: '', automaticCiDisabled: false);

      expect(plan.enabledJobs, fullPlan.enabledJobs);
      expect(plan.matrixByJob, fullPlan.matrixByJob);
    });

    for (final example in [
      const _CiFilterExample(
        filter: 'lint_dart_primary',
        enabledJobs: {'lint_dart_primary'},
      ),
      _CiFilterExample(
        filter: 'lint_dart_primary,test_dart_web',
        enabledJobs: {'lint_dart_primary', 'test_dart_web'},
        matrixByJob: {
          'test_dart_web': {
            'include': [
              for (final package in [
                'dart',
                'examples--dart_minimal',
                'examples--pure_dart',
                'examples--pure_dart_pde',
              ])
                for (final wasm in [false, true])
                  {'package': package, 'wasm': wasm},
            ],
          },
        },
      ),
      _CiFilterExample(
        filter: 'lint_dart_primary,test_dart_web[package=examples--pure_dart]',
        enabledJobs: {'lint_dart_primary', 'test_dart_web'},
        matrixByJob: {
          'test_dart_web': {
            'include': [
              for (final wasm in [false, true])
                {'package': 'examples--pure_dart', 'wasm': wasm},
            ],
          },
        },
      ),
      _CiFilterExample(
        filter: 'test_dart_web[package=examples--pure_dart_pde]',
        enabledJobs: {'test_dart_web'},
        matrixByJob: {
          'test_dart_web': {
            'include': [
              for (final wasm in [false, true])
                {'package': 'examples--pure_dart_pde', 'wasm': wasm},
            ],
          },
        },
      ),
      _CiFilterExample(
        filter: 'test_dart_web[package=dart|examples--pure_dart_pde]',
        enabledJobs: {'test_dart_web'},
        matrixByJob: {
          'test_dart_web': {
            'include': [
              for (final package in ['dart', 'examples--pure_dart_pde'])
                for (final wasm in [false, true])
                  {'package': package, 'wasm': wasm},
            ],
          },
        },
      ),
      _CiFilterExample(
        filter: 'test_dart_web[package=dart|examples--pure_dart_pde],lint_rust_primary',
        enabledJobs: {'test_dart_web', 'lint_rust_primary'},
        matrixByJob: {
          'test_dart_web': {
            'include': [
              for (final package in ['dart', 'examples--pure_dart_pde'])
                for (final wasm in [false, true])
                  {'package': package, 'wasm': wasm},
            ],
          },
        },
      ),
      const _CiFilterExample(
        filter: 'test_dart_native[image=ubuntu-24.04,package=tools--dev]',
        enabledJobs: {'test_dart_native'},
        matrixByJob: {
          'test_dart_native': {
            'include': [
              {'image': 'ubuntu-24.04', 'package': 'tools--dev'},
            ],
          },
        },
      ),
      const _CiFilterExample(
        filter: 'test_rust[image=ubuntu-latest,version=nightly|1.89.0]',
        enabledJobs: {'test_rust'},
        matrixByJob: {
          'test_rust': {
            'include': [
              {
                'info': {'image': 'ubuntu-latest', 'version': 'nightly'},
              },
              {
                'info': {'image': 'ubuntu-latest', 'version': '1.89.0'},
              },
            ],
          },
        },
      ),
      const _CiFilterExample(
        filter: 'test_rust[image=ubuntu-latest,version=nightly],test_rust[image=ubuntu-latest,version=1.89.0]',
        enabledJobs: {'test_rust'},
        matrixByJob: {
          'test_rust': {
            'include': [
              {
                'info': {'image': 'ubuntu-latest', 'version': 'nightly'},
              },
              {
                'info': {'image': 'ubuntu-latest', 'version': '1.89.0'},
              },
            ],
          },
        },
      ),
      const _CiFilterExample(
        filter: 'test_flutter_native_desktop[platform=linux,package=examples--gallery]',
        enabledJobs: {'test_flutter_native_desktop'},
        matrixByJob: {
          'test_flutter_native_desktop': {
            'include': [
              {
                'info': {
                  'image': 'ubuntu-latest',
                  'platform': 'linux',
                  'package': 'examples--gallery',
                },
              },
            ],
          },
        },
      ),
      const _CiFilterExample(
        filter: 'test_flutter_native_android[package=examples--flutter_via_create,device=pixel,api-level=35]',
        enabledJobs: {'test_flutter_native_android'},
        matrixByJob: {
          'test_flutter_native_android': {
            'include': [
              {
                'package': 'examples--flutter_via_create',
                'device': 'pixel',
                'api-level': 35,
              },
            ],
          },
        },
      ),
      const _CiFilterExample(
        filter: 'test_flutter_native_ios[device=iPhone 17 Pro Max Simulator (26.5),package=examples--rust_ui_counter--ui]',
        enabledJobs: {'test_flutter_native_ios'},
        matrixByJob: {
          'test_flutter_native_ios': {
            'include': [
              {
                'package': 'examples--rust_ui_counter--ui',
                'device': 'iPhone 17 Pro Max Simulator (26.5)',
              },
            ],
          },
        },
      ),
      const _CiFilterExample(
        filter:
            'generate_run_calivene_codegen_command_generate[image=macos-15-intel,package=examples--dart_build_rs],'
            'generate_run_calivene_codegen_command_generate[image=ubuntu-24.04,package=examples--integrate_third_party]',
        enabledJobs: {'generate_run_calivene_codegen_command_generate'},
        matrixByJob: {
          'generate_run_calivene_codegen_command_generate': {
            'include': [
              {
                'image': 'macos-15-intel',
                'package': 'examples--dart_build_rs',
                'sdk': 'dart',
              },
              {
                'image': 'ubuntu-24.04',
                'package': 'examples--integrate_third_party',
                'sdk': 'flutter',
              },
            ],
          },
        },
      ),
      const _CiFilterExample(
        filter:
            'generate_run_calivene_codegen_command_integrate[platforms=ohos]',
        enabledJobs: {'generate_run_calivene_codegen_command_integrate'},
        matrixByJob: {
          'generate_run_calivene_codegen_command_integrate': {
            'include': [
              {
                'image': 'ubuntu-24.04',
                'package': 'examples--flutter_via_create',
                'platforms': 'ohos',
              },
            ],
          },
        },
      ),
      const _CiFilterExample(
        filter: 'build_flutter[target=ohos]',
        enabledJobs: {'build_flutter'},
        matrixByJob: {
          'build_flutter': {
            'include': [
              {
                'info': {
                  'image': 'ubuntu-latest',
                  'target': 'ohos',
                  'package': 'examples--flutter_via_create',
                  'package_path': 'examples/flutter_via_create',
                },
              },
              {
                'info': {
                  'image': 'ubuntu-latest',
                  'target': 'ohos',
                  'package': 'examples--flutter_via_integrate',
                  'package_path': 'examples/flutter_via_integrate',
                  'prepare_ohos_package': 'examples--flutter_via_integrate',
                },
              },
            ],
          },
        },
      ),
      const _CiFilterExample(
        filter:
            'test_dart_sanitizer[sanitizer=asan,package=examples--pure_dart]',
        enabledJobs: {'test_dart_sanitizer'},
        matrixByJob: {
          'test_dart_sanitizer': {
            'include': [
              {'sanitizer': 'asan', 'package': 'examples--pure_dart'},
            ],
          },
        },
      ),
      const _CiFilterExample(
        filter: 'bench_dart_native[image=ubuntu-24.04]',
        enabledJobs: {'bench_dart_native'},
        matrixByJob: {
          'bench_dart_native': {
            'include': [
              {'image': 'ubuntu-24.04'},
            ],
          },
        },
      ),
    ]) {
      test(example.filter, () {
        _expectCiFilterExample(example);
      });
    }
  });

  group('CI filter validation', () {
    test('rejects unknown jobs', () {
      expect(
        () => buildCiPlan(filter: 'does_not_exist', automaticCiDisabled: false),
        throwsFormatException,
      );
    });

    test('rejects filters for non-matrix jobs', () {
      expect(
        () => buildCiPlan(
          filter: 'lint_rust_primary[package=dart]',
          automaticCiDisabled: false,
        ),
        throwsFormatException,
      );
    });

    test('rejects unknown matrix dimensions', () {
      expect(
        () => buildCiPlan(
          filter: 'test_dart_web[image=ubuntu-latest]',
          automaticCiDisabled: false,
        ),
        throwsFormatException,
      );
    });

    test('rejects filters that match no matrix entries', () {
      expect(
        () => buildCiPlan(
          filter: 'test_dart_web[package=not_a_package]',
          automaticCiDisabled: false,
        ),
        throwsFormatException,
      );
    });

    test('rejects malformed bracket syntax', () {
      for (final filter in [
        'test_dart_web]',
        'test_dart_web[package=dart',
        '[package=dart]',
        'test_dart_web[]',
      ]) {
        expect(
          () => buildCiPlan(filter: filter, automaticCiDisabled: false),
          throwsFormatException,
          reason: filter,
        );
      }
    });

    test('rejects malformed conditions', () {
      for (final filter in [
        'test_dart_web[package]',
        'test_dart_web[dart,examples--pure_dart_pde],lint_rust_primary',
        'test_dart_web[=dart]',
        'test_dart_web[package=]',
      ]) {
        expect(
          () => buildCiPlan(filter: filter, automaticCiDisabled: false),
          throwsFormatException,
          reason: filter,
        );
      }
    });
  });
}

Object _ciJobsSnapshot() => {
  'jobs': [
    for (final job in kCiJobs)
      {'id': job.id, if (job.matrix != null) 'matrix': job.matrix!.entries},
  ],
};

String _prettyJson(Object value) =>
    const JsonEncoder.withIndent('  ').convert(value);

String _readSnapshot(String name) {
  final snapshotPath = 'test/ci_plan_test_snapshot_$name.json';
  return File(snapshotPath).readAsStringSync().replaceAll('\r\n', '\n').trim();
}

void _expectCiFilterExample(_CiFilterExample example) {
  final plan = buildCiPlan(filter: example.filter, automaticCiDisabled: false);

  expect(plan.enabledJobs, example.enabledJobs);
  for (final entry in plan.matrixByJob.entries) {
    expect(
      entry.value,
      example.matrixByJob[entry.key] ?? {'include': []},
      reason: '${example.filter} should select matrix entries for ${entry.key}',
    );
  }
}

class _CiFilterExample {
  final String filter;
  final Set<String> enabledJobs;
  final Map<String, Map<String, Object?>> matrixByJob;

  const _CiFilterExample({
    required this.filter,
    required this.enabledJobs,
    this.matrixByJob = const {},
  });
}
