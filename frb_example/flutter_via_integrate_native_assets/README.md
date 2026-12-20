# Calivene · Add Rust to a Flutter app with Native Assets

[简体中文](README.zh-CN.md) · [CargoKit version](../flutter_via_integrate/README.md)

`flutter_via_integrate_native_assets` starts with a Flutter counter app. The [integration workflow](../../tools/frb_internal/lib/src/makefile_dart/generate.dart) runs `calivene_codegen integrate --local --integration-backend native-assets` inside that app under `frb_example`. The original counter is commented out in [main.dart](lib/main.dart). The checkout already contains the integrated app, so run it directly.

## Run and verify

The [app manifest](pubspec.yaml) allows Dart `^3.11.0`. The [lockfile](pubspec.lock) resolves with Dart 3.11.5 from Flutter OHOS 3.41.9. Install rustup and the native toolchain for your target. The [Rust toolchain file](rust/rust-toolchain.toml) pins Rust 1.93.1. Run from this directory in the full checkout. Replace `windows` with your native device ID from `flutter devices`. Quit the app before starting the test.

```sh
flutter pub get
flutter devices
flutter run -d windows
flutter test integration_test/simple_test.dart -d windows
```

[main.dart](lib/main.dart) awaits `RustLib.init()` and calls the synchronous [Rust function](rust/src/api/simple.rs) through `greet(name: "Tom")`. Look for `Hello, Tom!` on screen. The [integration test](integration_test/simple_test.dart) initializes Rust and checks the greeting in `MyApp`. The original [widget test](test/widget_test.dart) still expects a counter and a plus button. Use the integration test for the current screen.

## Build and regenerate

Flutter invokes [hook/build.dart](hook/build.dart). The local [`calivene_hooks`](../../frb_hooks/lib/src/native_assets_builder.dart) package supplies `CaliveneNativeAssetsBuilder`, which builds [`rust_lib_flutter_via_integrate_native_assets`](rust/Cargo.toml) from `rust/` in release mode by default and bundles it as a code asset. Flutter supplies the hook arguments.

The bindings are checked in. After changing the public Rust API, run `calivene_codegen generate` here with the [workspace generator](../README.md) and `cargo-expand` installed. [calivene.yaml](calivene.yaml) selects `crate::api` under `rust/` and writes [Dart bindings](lib/src/rust) and [Rust glue](rust/src/frb_generated.rs). Restart the app to load the rebuilt library.
