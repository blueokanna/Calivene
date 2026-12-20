# Calivene · `flutter_package_example`

[简体中文](README.zh-CN.md) · [Package guide](../README.md)

This Flutter app consumes [`flutter_package`](../lib/flutter_package.dart) via the `../` dependency in [pubspec.yaml](pubspec.yaml). [main.dart](lib/main.dart) imports the package’s public library, awaits `RustLib.init()` and displays `Hello, Tom!` from [Rust](../rust/src/api/simple.rs).

## Run and test

Use the full checkout and a Flutter SDK with Dart 3.11 or later in the 3.x series to match the [lockfile](pubspec.lock). The [plugin manifest](../pubspec.yaml) connects Flutter to CargoKit, which builds the [Rust library](../rust/Cargo.toml). Install Rust 1.88 or later and Cargo. Configure the native tools for your target. From this `example/` directory, replace `windows` with the device ID and quit the app before running the test.

```sh
flutter pub get
flutter devices
flutter run -d windows
flutter test integration_test/simple_test.dart -d windows
```

The [integration test](integration_test/simple_test.dart) checks the return value of `greet(name: 'Tom')` directly. To change the API, run `calivene_codegen generate` in the **parent package** with [calivene.yaml](../calivene.yaml), then rebuild this app. Keep the generated bindings in the package.
