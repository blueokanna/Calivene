# Calivene · `flutter_package_native_assets_example`

[简体中文](README.zh-CN.md) · [Package guide](../README.md)

This Flutter app consumes [`flutter_package_native_assets`](../lib/flutter_package_native_assets.dart) via the `../` dependency in [pubspec.yaml](pubspec.yaml). [main.dart](lib/main.dart) imports the package’s public library, awaits `RustLib.init()` and displays `Hello, Tom!` from [Rust](../rust/src/api/simple.rs).

## Run and test

Use the full checkout and a Flutter SDK with Dart 3.11 or later in the 3.x series to match the [lockfile](pubspec.lock). The [package hook](../hook/build.dart) uses `package:calivene/native_assets.dart` to bundle the Rust library as a Native Asset. Install rustup for the [pinned Rust 1.88.0 toolchain](../rust/rust-toolchain.toml). Configure the native tools for your target. From this `example/` directory, replace `windows` with the device ID and quit the app before running the test.

```sh
flutter pub get
flutter devices
flutter run -d windows
flutter test integration_test/simple_test.dart -d windows
```

The [integration test](integration_test/simple_test.dart) checks the return value of `greet(name: 'Tom')` directly. To change the API, run `calivene_codegen generate` in the **parent package** with [calivene.yaml](../calivene.yaml), then rebuild this app. Keep the generated bindings in the package.
