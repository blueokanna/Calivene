# Calivene contributor tools

[简体中文](README.zh-CN.md) · [Calivene](../README.md)

Start at the repository root. The published Dart/Flutter runtime and Native Assets hooks live in [`dart/`](../dart/). The former `calivene_utils` build and browser test commands live in [`tools/dev/`](dev/). The source of the CargoKit configuration parser lives in [`tools/calivene_config/`](calivene_config/).

## Run the internal CLI

The [Dart package](dev/pubspec.yaml) is unpublished, is named `calivene_internal`, and requires Dart `^3.13.0`. [CI](../.github/workflows/ci.yaml) uses Dart 3.14.0. Check `dart --version` if you use the SDK bundled with Flutter.

Use the [Bash launcher](../calivene_dev) with `readlink -f` support. The second command prints the plan for one CI job on Ubuntu without dispatching a workflow.

```bash
./calivene_dev --help
./calivene_dev plan-ci --filter 'test_dart_native[image=ubuntu-24.04,package=tools--dev]'
```

On Windows, use the [batch launcher](../calivene_dev.bat) from PowerShell.

```powershell
.\calivene_dev.bat --help
.\calivene_dev.bat plan-ci --filter 'test_dart_native[image=ubuntu-24.04,package=tools--dev]'
```

Both launchers change into `tools/dev`. The Bash script runs `dart pub get` if the package configuration is missing or points to a missing absolute dependency path. To set up dependencies explicitly and run a focused test, use the [entry point](dev/bin/calivene_dev.dart) directly from that package.

```sh
cd tools/dev
dart pub get
dart run bin/calivene_dev.dart --help
dart test test/ci_plan_test.dart -n 'CI filter planning'
```

See the [test guide](dev/test/README.md) for discovery, fixtures and the separate integration test. Browse the [command implementations](dev/lib/src/makefile_dart/) before running generation, autofix or release commands. They can rewrite the checkout, commit, push or publish packages.

Run `./calivene_dev lint-dart` for formatting, analysis and package checks. The format check reads Dart files tracked by Git or eligible to be added, including checked-in generated bindings. Use `--fix` to write formatting and apply analyzer fixes. Package scoring uses pinned Pana and standalone dartdoc releases so Pana can pass its HTML sanitization and output size options.

## Release verification

[Post-Release](../.github/workflows/post_release.yaml) runs daily at 03:17 UTC. In **Actions → Post-Release → Run workflow**, select `main` and enter an exact version such as `1.0.0` or `v1.0.0`. A blank version checks the latest stable generator and any newer prerelease. The plan requires the same version on crates.io and pub.dev. A yanked crate or a retracted Dart package is ineligible.

Each job installs the CLI in a temporary directory, creates a Flutter app, adds a Rust function, regenerates the bindings and runs a desktop integration test. It verifies the registry sources and versions in both lockfiles. CargoKit runs on Linux, Windows and Intel macOS. Native Assets runs on Linux and Windows. Run these commands from the repository root to inspect the plan and reproduce one check.

```sh
./calivene_dev post-release-plan
./calivene_dev post-release-mimic-quickstart --codegen-install-mode cargo-install --release-channel stable --release-version 1.0.0 --integration-backend cargokit
```

[Release](../.github/workflows/release.yaml) builds the Rust CLI archives. Leave `publish_tag` blank for a build that stores only Actions artifacts. Each runner downloads its archive, checks the SHA-256 digest and unpacks the executable. Native builds also check the extracted CLI version against `Cargo.toml`.

Publish the Rust and Dart packages separately before publishing the GitHub Release. Publishing a GitHub Release or entering its existing `vX.Y.Z` tag attaches the binaries and SHA-256 files, then calls Post-Release for that version. A published GitHub Release enables `cargo binstall` checks. Select `require_binaries` to fail if the release is missing.

**No Response** checks issues labeled `await response` after 21 days of inactivity. **Remove labels** clears that label when the author replies. **Close stale issues and PRs** marks inactive items after 60 days and closes them after 7 more days. It exempts `pinned`, `security`, `await response` and draft PRs. Manual maintenance runs default to `dry_run`.

## CI development image

The [Docker workflow](../.github/workflows/publish_dev_docker.yaml) builds and smoke tests AMD64 and ARM64 images on matching pushes and pull requests without Docker Hub credentials. To publish, set the `DOCKERHUB_USERNAME` and `DOCKERHUB_TOKEN` Actions secrets, then run the workflow manually from the latest `main` commit with `publish` checked.

## Android CI dependency resolution

Android CI builds and emulator tests use the [Gradle retry script](../.github/scripts/retry-android-build.sh). After Maven Central returns HTTP 429, the next attempt uses its Google-hosted mirror for plugin classpaths and declared Central repositories, including those in Flutter's included Gradle build. The script removes the temporary Gradle configuration when it exits and preserves the build's final status.

## Web builds and browser tests

[CI](../.github/workflows/ci.yaml) checks the home page, Flutter demo and v1 manual after building the website. On `main`, download the `github-pages` artifact from the workflow run. When GitHub Pages is enabled with **Settings → Pages → Source → GitHub Actions**, CI also deploys that artifact. A failed configuration check or deployment fails the run.

From the repository root, use `build-flutter --target web` for JavaScript Dart output or `--target web-wasm` for Dart Wasm output. Both build the Rust Wasm assets before Flutter. For plugin fixtures, Rust assets are built in the plugin and Flutter builds the example app.

```sh
./calivene_dev build-flutter --target web --package examples/flutter_via_create
./calivene_dev build-flutter --target web-wasm --package examples/flutter_package_native_assets/example
./calivene_dev serve-web --web-root "$PWD/examples/flutter_via_create/build/web"
./calivene_dev test-dart-web --package examples/dart_minimal --wasm
```

Pass an absolute path to `serve-web`. Its cross-origin isolation headers enable shared Wasm memory in the browser. Include `Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy: require-corp` if you use another server.

Web tests use `wasm-pack`, Chrome, and a Rust nightly with `rust-src` and the `wasm32-unknown-unknown` target. The [web build command](../dart/lib/src/cli/build_web/executor.dart) selects its compiler from `--wasm-pack-rustup-toolchain`, then `CALIVENE_WASM_TOOLCHAIN`, then `nightly`. Set `PUPPETEER_EXECUTABLE_PATH` to use an installed Chrome executable. The fixture APIs are `package:calivene_internal/build.dart` and `package:calivene_internal/web_test.dart`. [Minimal browser test](../examples/dart_minimal/README.md#browser-tests) · [Changelog](../CHANGELOG.md)

## Configuration codec

The generator and [Dart build tools](calivene_config/lib/calivene_config.dart) use NextJson 0.1.6. The [Wasm module](calivene_config/rust/src/lib.rs) shares the generator's [YAML layout handling](../codegen/src/library/utils/project_yaml.rs). The Dart API accepts a mapping at the document root, limits UTF-8 input to 4 MiB and caps Wasm linear memory at 64 MiB. Use a single YAML document and explicit block scalars for multiline text. The module runs on the build host only.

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
| Check the [Tart macOS template](tart_macos/README.md) | On an Apple silicon Mac with Packer, run `packer fmt -check tools/tart_macos/packer` to check formatting. The [provision script](tart_macos/packer/scripts/provision-calivene-tart-base.sh) runs inside the guest. |
| Check the [VMware Windows host](vmware_windows/README.md) | On macOS, run `python3 tools/vmware_windows/calivene_vmware_windows_env.py check-host` to locate Fusion's `vmrun`, Vagrant and Packer. The [build wrapper](vmware_windows/run_packer_build.zsh) has additional prerequisites. |
| Run the [NixOS smoke test](nixos/flutter_quickstart_smoke.nix) | On x86-64 Linux with Nix, `<nixpkgs>` and KVM, run `nix-build tools/nixos/flutter_quickstart_smoke.nix --no-out-link` after building the [example](../examples/flutter_via_create/) with `flutter build linux --debug` in its directory. The VM checks the displayed greeting with OCR. |

The simulator script also accepts `--simctl-json PATH` after the label for saved `xcrun simctl list devices available -j` output. If the requested runtime is missing, it warns and tries the newest runtime with that device name. It requires exactly one match and prints only the UDID to stdout.

The Apple quickstart check uses Xcode and macOS Vision to read the greeting from the screenshot. From the repository root on a Mac with Flutter and Xcode, run the same check as CI. Use a simulator name installed in Xcode.

```sh
udid=$(python3 tools/find_ios_simulator_udid.py 'iPhone 17 Pro Max Simulator (26.5)')
xcrun simctl bootstatus "$udid" -b
./calivene_dev test-flutter-quickstart-smoke --package examples--flutter_via_create --target ios --device-id "$udid"
```

The Flutter log, screenshot, and recognized text are written to `examples/flutter_via_create/target/quickstart_smoke/`.

[Manual test plans](manual_tests/) describe checks and evidence to collect. Some assume local helpers outside this checkout. Use the linked VM guides for current commands. The [LSan](dart_lsan_cst.supp), [TSan for pure Dart](dart_tsan_pure.supp), [TSan for PDE](dart_tsan_pde.supp) and [Valgrind](dart_valgrind.supp) files are suppression rules for the corresponding test runners.
