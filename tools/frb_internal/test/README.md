# Calivene internal tool tests

[简体中文](README.zh-CN.md) · [Contributor tools](../../README.md)

These Dart tests cover the [Calivene maintenance CLI](../bin/calivene_internal.dart). They exercise the code that plans CI, prepares examples and interprets tool output. A passing suite does not establish that an app builds or runs on a device.

## Run the package tests

Use a full checkout. The [package manifest](../pubspec.yaml) requires Dart `^3.13.0` and depends on [Calivene](../../../frb_dart/) by path. Start at the repository root and stay in `tools/frb_internal` for all `dart test` commands. Tests resolve fixtures relative to that directory and locate the repository two levels above it.

```sh
cd tools/frb_internal
dart pub get
dart test
```

`dart test` discovers `*_test.dart` under `test/`. To narrow a failure, pass a file or match part of a test name.

```sh
dart test test/ci_plan_test.dart
dart test test/makefile_dart_test.dart -n 'git clean check'
dart test test/ohos_build_test.dart test/ohos_hap_test.dart
```

The three [Docker metadata and precommit suites](src/makefile_dart/) use the prefix `test_` and fall outside default discovery. Pass their filenames explicitly. The metadata test reads the [devcontainer Dockerfile](../../../.devcontainer/Dockerfile). The autofix tests use Git in temporary repositories or simulate container commands.

```sh
dart test test/src/makefile_dart/test_dev_docker_metadata.dart test/src/makefile_dart/test_precommit_autofix.dart test/src/makefile_dart/test_precommit_autofix_in_dev_container.dart
```

## Trace a failure

| Area | What to compare |
| --- | --- |
| [CI planning](ci_plan_test.dart) | The test compares `kCiJobs` from [the matrix definitions](../lib/src/makefile_dart/ci_plan/full_jobs.dart) with the [full snapshot](ci_plan_test_snapshot_full.json) after normalizing line endings. Review matrix changes against [ci.yaml](../../../.github/workflows/ci.yaml) separately. |
| [Command behavior](makefile_dart_test.dart) | Check package paths, lockfiles, release checks and quickstart detection. For leak detection, compare the [sample report](fixtures/cst_lsan_suppressions.txt) with the [suppression rules](../../dart_lsan_cst.supp). |
| Example generation | Check [generation arguments](generate_test.dart), [Apple scaffold selection](integrate_apple_scaffold_test.dart), [diff exclusions](integrate_diff_exclusions_test.dart), [lockfile preservation](integrate_pubspec_locks_test.dart), [SDK constraints](pubspec_normalizer_test.dart) and [Flutter project files](flutter_upgrade_compatibility_test.dart). |
| OHOS | [Scaffold handling](integrate_ohos_scaffold_test.dart), [build checks](ohos_build_test.dart), [HAP inspection](ohos_hap_test.dart) and [device smoke logic](ohos_device_smoke_test.dart) use sample inputs. See the [device checklist](../../manual_tests/ohos-device-smoke.md) for hardware validation. |
| Coverage | [Report merging](codecov_preaggregator_test.dart) and [line filtering](codecov_transformer_test.dart) test different stages of Rust coverage processing. |

## Use the repository runner

From the repository root, the [Bash launcher](../../../frb_internal) accepts the package path below. The [CI matrix](../lib/src/makefile_dart/ci_plan/full_jobs.dart) spells it `tools--frb_internal` and runs this entry on Ubuntu 24.04.

```bash
bash ./frb_internal test-dart-native --package tools/frb_internal
```

The [runner](../lib/src/makefile_dart/test.dart) resolves dependencies as needed and runs `dart --enable-vm-service=0 --no-dds run test`. It creates a coverage directory even without `--coverage`. After a successful test run it can [normalize manifests and lockfiles](../lib/src/makefile_dart/pubspec_normalizer.dart) across packages, even with `--check-clean` off. Use direct `dart test` for a focused change. With `--coverage`, the runner activates `coverage` globally and formats LCOV for `frb_dart`.

## Check build_runner preservation separately

The [integration test](../integration_test/build_runner_preservation_test.dart) runs on the Dart VM outside Windows. From `tools/frb_internal`, use a Rust toolchain with Cargo and allow for dependency downloads and compilation.

```sh
dart test integration_test/build_runner_preservation_test.dart
```

The equivalent root command is `bash ./frb_internal test-build-runner-preservation`. The test copies the [fixture](../integration_test/fixtures/build_runner_preservation/) into a temporary package, builds [calivene_codegen](../../../frb_codegen/Cargo.toml) and runs generation with warm, cold and filtered builds. It checks that other builders' outputs survive and that filtered generation skips unrelated outputs even when they are missing.
