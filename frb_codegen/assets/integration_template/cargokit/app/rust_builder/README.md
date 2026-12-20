# Calivene Rust build plugin · `REPLACE_ME_RUST_CRATE_NAME`

[简体中文](README.zh-CN.md)

This plugin builds the native library for the Calivene app. The app depends on this package through the `rust_builder/` path. The `ffiPlugin` entries in [pubspec.yaml](pubspec.yaml) select the platform build scripts. For example, the [Linux configuration](linux/CMakeLists.txt) invokes CargoKit to build `REPLACE_ME_RUST_CRATE_NAME` from `REPLACE_ME_RUST_CRATE_DIR/Cargo.toml` relative to the app root. Flutter bundles the result.

## Verify the build

From this directory, move up to the Flutter app. Replace `windows` with your target ID from `flutter devices`. The default integration test checks for `Hello, Tom!` from Rust.

```sh
cd ..
flutter pub get
flutter test integration_test/simple_test.dart -d windows
```

If you skipped integration tests during setup, run `flutter run -d windows` from the app instead. After changing the Rust API, run `calivene_codegen generate` beside the app’s `calivene.yaml`, then rebuild the app. Compiling the native library and generating bindings are separate steps.
