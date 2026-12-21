# REPLACE_ME_DART_PACKAGE_NAME

[简体中文](README.zh-CN.md)

This Flutter package exposes Rust functions through Calivene. Import `package:REPLACE_ME_DART_PACKAGE_NAME/REPLACE_ME_DART_PACKAGE_NAME.dart` from a Flutter app that depends on the package. Call `await RustLib.init()` once before using `greet(name: 'Tom')`. The synchronous call returns `Hello, Tom!`.

## Run the example

Use a Flutter SDK that supports Native Assets and satisfies the package and example SDK constraints. Install rustup and the native build tools for your target. `REPLACE_ME_RUST_CRATE_DIR/rust-toolchain.toml` pins Rust 1.88.0. Start in the package root, replace `windows` with a native device ID and quit the app before running the test.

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

Flutter runs `hook/build.dart` as part of the build. The hook calls `CaliveneNativeAssetsBuilder` from `package:calivene/native_assets.dart` with `cratePath: 'REPLACE_ME_RUST_CRATE_DIR'`. It compiles `REPLACE_ME_RUST_CRATE_NAME` in release mode by default and bundles the library as a code asset. Its default asset name, `src/rust/calivene_generated.io.dart`, is relative to `lib/`.

## Change the API

Edit `REPLACE_ME_RUST_CRATE_DIR/src/api/simple.rs`. For signature changes, return to the package root containing `calivene.yaml` and run the matching Calivene generator with `cargo-expand` installed.

```sh
calivene_codegen generate
```

The configuration selects `crate::api` and writes bindings under `lib/src/rust/` and in `REPLACE_ME_RUST_CRATE_DIR/src/calivene_generated.rs`. Export any new public modules from `lib/REPLACE_ME_DART_PACKAGE_NAME.dart`. Rebuild the example to pick up native changes.
