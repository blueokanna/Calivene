# Calivene · Add Rust to a Flutter app with CargoKit

[简体中文](README.zh-CN.md) · [Native Assets version](../flutter_via_integrate_native_assets/README.md)

`flutter_via_integrate` starts with a Flutter counter app. The [integration workflow](../../tools/frb_internal/lib/src/makefile_dart/generate.dart) runs `calivene_codegen integrate --local` inside that app under `frb_example`. The original counter is commented out in [main.dart](lib/main.dart). The checkout already contains the integrated app, so run it directly.

## Run and verify

Use a Flutter SDK with Dart `^3.11.0` as specified in [pubspec.yaml](pubspec.yaml), Rust 1.88 or later, Cargo and the native toolchain for your target. Run from this directory in the full checkout. Replace `windows` with your native device ID from `flutter devices`. Quit the app before starting the test.

```sh
flutter pub get
flutter devices
flutter run -d windows
flutter test integration_test/simple_test.dart -d windows
```

[main.dart](lib/main.dart) awaits `RustLib.init()` and calls the synchronous [Rust function](rust/src/api/simple.rs) through `greet(name: "Tom")`. Look for `Hello, Tom!` on screen. The [integration test](integration_test/simple_test.dart) initializes Rust and checks the greeting in `MyApp`. The original [widget test](test/widget_test.dart) still expects a counter and a plus button. Use the integration test for the current screen.

## Build and regenerate

Flutter resolves the local [`rust_lib_flutter_via_integrate` plugin](rust_builder/README.md) from `rust_builder/`. Its platform build scripts use CargoKit to compile and bundle the [Rust crate](rust/Cargo.toml).

The bindings are checked in. After changing the public Rust API, run `calivene_codegen generate` here with the [workspace generator](../README.md) and `cargo-expand` installed. [calivene.yaml](calivene.yaml) selects `crate::api` under `rust/` and writes [Dart bindings](lib/src/rust) and [Rust glue](rust/src/frb_generated.rs). Restart the app to load the rebuilt library.

For HarmonyOS, use an OHOS-enabled Flutter SDK and follow the [platform setup](../../website/docs/guides/miscellaneous/harmony-os.md). The [device smoke entry point](ohos/ohos_device_smoke_main.dart) logs `FRB_OHOS_SMOKE_RESULT=PASS` when the greeting matches.
