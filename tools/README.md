# Calivene contributor tools

[简体中文](README.zh-CN.md) · [Calivene](../README.md)

Start at the repository root. These tools maintain the checkout, run checks and prepare local test environments.

## Run the internal CLI

The [Dart package](frb_internal/pubspec.yaml) is named `calivene_internal` and requires Dart `^3.13.0`. [CI](../.github/workflows/ci.yaml) uses Dart 3.14.0. Check `dart --version` if you use the SDK bundled with Flutter.

Use the [Bash launcher](../frb_internal) with `readlink -f` support. The second command prints the plan for one CI job on Ubuntu without dispatching a workflow.

```bash
./frb_internal --help
./frb_internal plan-ci --filter 'test_dart_native[image=ubuntu-24.04,package=tools--frb_internal]'
```

On Windows, use the [batch launcher](../frb_internal.bat) from PowerShell.

```powershell
.\frb_internal.bat --help
.\frb_internal.bat plan-ci --filter 'test_dart_native[image=ubuntu-24.04,package=tools--frb_internal]'
```

Both launchers change into `tools/frb_internal`. The Bash script runs `dart pub get` if the package configuration is missing or points to a missing absolute dependency path. To set up dependencies explicitly and run a focused test, use the [entry point](frb_internal/bin/calivene_internal.dart) directly from that package.

```sh
cd tools/frb_internal
dart pub get
dart run bin/calivene_internal.dart --help
dart test test/ci_plan_test.dart -n 'CI filter planning'
```

See the [test guide](frb_internal/test/README.md) for discovery, fixtures and the separate integration test. Browse the [command implementations](frb_internal/lib/src/makefile_dart/) before running generation, autofix or release commands. They can rewrite the checkout, commit, push or publish packages.

## CI development image

The [Docker workflow](../.github/workflows/publish_dev_docker.yaml) builds and smoke tests AMD64 and ARM64 images on matching pushes and pull requests without Docker Hub credentials. To publish, set the `DOCKERHUB_USERNAME` and `DOCKERHUB_TOKEN` Actions secrets, then run the workflow manually from the latest `main` commit with `publish` checked.

## Configuration codec

The generator and [Dart build tools](calivene_config/lib/calivene_config.dart) use NextJson 0.1.6. The [Wasm module](calivene_config/rust/src/lib.rs) shares the generator's [YAML layout handling](../frb_codegen/src/library/utils/project_yaml.rs). The Dart API accepts a mapping at the document root, limits UTF-8 input to 4 MiB and caps Wasm linear memory at 64 MiB. Use a single YAML document and explicit block scalars for multiline text. The module runs on the build host only.

Run `dart tools/calivene_config/rebuild.dart --check` from the repository root to compare the bundled files with the local package. After changing the Rust adapter, shared YAML code or dependencies, rebuild and distribute the module with Rust 1.88.0 and the `wasm32-unknown-unknown` target.

```sh
dart tools/calivene_config/rebuild.dart
dart tools/calivene_config/rebuild.dart --check
```

## Choose a platform check

Run each example from the repository root on the indicated host.

| Task | Command and prerequisites |
| --- | --- |
| Find an [iOS simulator UDID](find_ios_simulator_udid.py) | On macOS with Xcode and Python 3.9+, run `python3 tools/find_ios_simulator_udid.py 'iPhone 17 Pro Max Simulator (26.5)'`. Substitute an installed device name. |
| Check the [Tart macOS template](tart_macos/README.md) | On an Apple silicon Mac with Packer, run `packer fmt -check tools/tart_macos/packer` to check formatting. The [provision script](tart_macos/packer/scripts/provision-frb-tart-base.sh) runs inside the guest. |
| Check the [VMware Windows host](vmware_windows/README.md) | On macOS, run `python3 tools/vmware_windows/frb_vmware_windows_env.py check-host` to locate Fusion's `vmrun`, Vagrant and Packer. The [build wrapper](vmware_windows/run_packer_build.zsh) has additional prerequisites. |
| Run the [NixOS smoke test](nixos/flutter_quickstart_smoke.nix) | On x86-64 Linux with Nix, `<nixpkgs>` and KVM, run `nix-build tools/nixos/flutter_quickstart_smoke.nix --no-out-link` after building the [example](../frb_example/flutter_via_create/) with `flutter build linux --debug` in its directory. The VM checks the displayed greeting with OCR. |

The simulator script also accepts `--simctl-json PATH` after the label for saved `xcrun simctl list devices available -j` output. If the requested runtime is missing, it warns and tries the newest runtime with that device name. It requires exactly one match and prints only the UDID to stdout.

[Manual test plans](manual_tests/) describe checks and evidence to collect. Some assume local helpers outside this checkout. Use the linked VM guides for current commands. The [LSan](dart_lsan_cst.supp), [TSan for pure Dart](dart_tsan_pure.supp), [TSan for PDE](dart_tsan_pde.supp) and [Valgrind](dart_valgrind.supp) files are suppression rules for the corresponding test runners.
