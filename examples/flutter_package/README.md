# Calivene Flutter FFI plugin · `flutter_package`

[简体中文](README.zh-CN.md) · [Native Assets version](../flutter_package_native_assets/README.md)

This package shows how to distribute a Rust API through a Flutter plugin. The [public library](lib/flutter_package.dart) exports `RustLib` and the [generated API](lib/src/rust/api/simple.dart). The [example app](example/README.md) depends on this directory by path and imports `package:flutter_package/flutter_package.dart`.

## Run the consumer app

Use Rust 1.88 or later, Cargo and the native build tools for your target. The [package](pubspec.yaml) requires Dart `^3.11.0`. The [example lockfile](example/pubspec.lock) requires Dart 3.11 or later in the 3.x series. For HarmonyOS, use a Flutter fork with OHOS support. Start in this package directory in the full checkout. Replace `windows` with a native device ID and quit the app before starting the test.

```sh
flutter pub get
cd example
flutter pub get
flutter devices
flutter run -d windows
flutter test integration_test/simple_test.dart -d windows
```

After `await RustLib.init()`, the [test](example/integration_test/simple_test.dart) calls `greet(name: 'Tom')` synchronously and expects `Hello, Tom!`.

## How the plugin builds

The package declares `ffiPlugin: true` for Android, iOS, Linux, macOS, Windows and [HarmonyOS](ohos/src/main/cpp/CMakeLists.txt). The platform scripts invoke CargoKit directly from the plugin. See [Gradle](android/build.gradle), the [iOS podspec](ios/flutter_package.podspec) and [CMake](linux/CMakeLists.txt) for how they locate the [Rust crate](rust/Cargo.toml) and its `flutter_package` library.

After changing [the Rust API](rust/src/api/simple.rs), return to the package root. With [the Calivene generator](../README.md) and `cargo-expand` installed, run `calivene_codegen generate`. [calivene.yaml](calivene.yaml) selects `crate::api` in `rust/` and writes Dart bindings under [lib/src/rust](lib/src/rust) and Rust glue in [calivene_generated.rs](rust/src/calivene_generated.rs). Export new modules through the public library and rebuild the consumer app.
