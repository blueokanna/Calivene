# Calivene examples

[简体中文](README.zh-CN.md) · [Calivene](../README.md) · [Integration templates](../codegen/assets/integration_template/README.md)

Start with [dart_minimal](dart_minimal/README.md) to follow a call across the Dart–Rust boundary. For a Flutter app, choose [flutter_via_create](flutter_via_create/README.md). Each project uses local path dependencies, so keep the checkout intact. The [root Cargo workspace](../Cargo.toml) excludes the examples. Run each project from the directory indicated in its guide.

## Run the smallest example

From `examples/`, use Dart 3.13 or later in the 3.x series for these fixtures, Rust 1.88 or later, Cargo and a native linker.

```sh
cd dart_minimal
dart pub get
dart run lib/main.dart
dart test test/minimal_test.dart
```

The Dart hook builds the native library. The program prints `Call Rust and get: 100+200 = 300`.

## Choose a Flutter workflow

| Starting point | CargoKit | Native Assets |
| --- | --- | --- |
| Create an app | [flutter_via_create](flutter_via_create/README.md) | [flutter_via_create_native_assets](flutter_via_create_native_assets/README.md) |
| Add Rust to an existing app | [flutter_via_integrate](flutter_via_integrate/README.md) | [flutter_via_integrate_native_assets](flutter_via_integrate_native_assets/README.md) |
| Expose a package API | [flutter_package](flutter_package/README.md) · [Consumer](flutter_package/example/README.md) | [flutter_package_native_assets](flutter_package_native_assets/README.md) · [Consumer](flutter_package_native_assets/example/README.md) |

All six call `greet` and expect `Hello, Tom!`. CargoKit uses platform build scripts. Native Assets uses `hook/build.dart` and [`package:calivene/native_assets.dart`](../dart/lib/native_assets.dart). Check each app’s SDK constraints and lockfile before selecting Flutter. Use `flutter devices` to choose a native target with the required platform tools. For packages, run Flutter tests inside `example/` and regenerate bindings from its parent.

## HarmonyOS builds

Use the [OHOS toolchain](../website/docs/guides/miscellaneous/harmony-os.md) and install the Rust target for each ABI. Run Flutter commands from the host app directory. For either standalone plugin, use `example/`. For the counter and todo list, use `ui/`. If that directory lacks an `ohos/` runner, create one with the OHOS Flutter fork before building.

```sh
flutter create --platforms=ohos .
flutter pub get
flutter build hap --release --target-platform ohos-arm64 --no-codesign
```

Use `ohos-x64` for x86-64. A signed HAP is required for device tests. The native library and the Flutter runner are built separately. A successful Rust build alone does not verify the app on a device.

## Explore specific behavior

| Project | What to try |
| --- | --- |
| [dart_build_rs](dart_build_rs/README.md) | Generate bindings from Cargo’s build script and test Rust-to-Dart logging. |
| [gallery](gallery/README.md) | Render Mandelbrot images asynchronously and adjust the number of work items. |
| [rust_ui_counter](rust_ui_counter/README.md) | Follow one Rust state mutation through a Flutter rebuild. |
| [rust_ui_todo_list](rust_ui_todo_list/README.md) | Add, filter and remove items in Rust from Flutter controls. |
| [integrate_third_party](integrate_third_party/README.md) | Inspect generated `web-audio-api` bindings and local overrides. The test only initializes the bridge. |
| [pure_dart](pure_dart/README.md) and [pure_dart_pde](pure_dart_pde/README.md) | Compare the same Dart tests with full-dependency and PDE dispatch. |
| [native_symbol_prefix](native_symbol_prefix/README.md) | Load two bridges from a single host library through the two Dart suites. |
| [deliberate_bad](deliberate_bad/README.md) | Check sanitizer diagnostics in isolation. The suite intentionally triggers faults. |

## Regenerate bindings

The examples include generated bindings. After changing a public API, use `cargo-expand`, rustfmt and the generator from the same checkout. To install the CLI, start at the **repository root**.

```sh
cargo install --path . --locked --no-default-features --features codegen --bin calivene_codegen
calivene_codegen --version
```

Resolve dependencies in the project with `dart pub get` or `flutter pub get`. Run `calivene_codegen generate` beside that project’s `calivene.yaml`, then rebuild and rerun its test. The Rust UI examples keep this configuration in `ui/`. The `dart_build_rs` build script already invokes the generator. See the individual guides for additional tools such as LLVM and for fixture regeneration order.
