# flutter_package_native_assets

[简体中文](README.zh-CN.md)

This Flutter package exposes Rust functions through Calivene. Import `package:flutter_package_native_assets/flutter_package_native_assets.dart` from a Flutter app that depends on the package. Call `await RustLib.init()` once before using `greet(name: 'Tom')`. The synchronous call returns `Hello, Tom!`.

## Run the example

Use a Flutter SDK that supports Native Assets and satisfies the package and example SDK constraints. Install rustup and the native build tools for your target. `rust/rust-toolchain.toml` pins Rust 1.88.0. Start in the package root, replace `windows` with a native device ID and quit the app before running the test.

```sh
flutter pub get
cd example
flutter pub get
flutter devices
flutter run -d windows
flutter test integration_test/simple_test.dart -d windows
```

The example depends on the parent package by path. Its integration test loads the library and checks the return value directly. If integration tests were omitted when scaffolding the package, verify the greeting on screen instead.

## Build the Rust library

Flutter runs `hook/build.dart` as part of the build. The hook calls `CaliveneNativeAssetsBuilder` from `package:calivene/native_assets.dart` with `cratePath: 'rust'`. It compiles `flutter_package_native_assets` in release mode by default and bundles the library as a code asset. Its default asset name, `src/rust/calivene_generated.io.dart`, is relative to `lib/`.

For [HarmonyOS](../../website/docs/guides/miscellaneous/harmony-os.md), use a Flutter SDK that passes the OHOS target or SDK compiler to build hooks. The hook selects the ARM64 or x86-64 Rust target and bundles the resulting shared library.

## Change the API

Edit `rust/src/api/simple.rs`. For signature changes, return to the package root containing `calivene.yaml` and run the matching Calivene generator with `cargo-expand` installed.

```sh
calivene_codegen generate
```

The configuration selects `crate::api` and writes bindings under `lib/src/rust/` and in `rust/src/calivene_generated.rs`. Export any new public modules from `lib/flutter_package_native_assets.dart`. Rebuild the example to pick up native changes.
