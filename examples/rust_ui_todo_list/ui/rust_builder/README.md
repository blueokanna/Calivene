# Calivene Rust build plugin · `rust_lib_calivene_example_rust_ui_todo_list`

[简体中文](README.zh-CN.md) · [Example guide](../../README.md)

The [Flutter app](../pubspec.yaml) uses this local path dependency. Its [plugin manifest](pubspec.yaml) declares `ffiPlugin` for Android, iOS, Linux, macOS, Windows and [HarmonyOS](ohos/src/main/cpp/CMakeLists.txt). The platform scripts use CargoKit to build and bundle the [Rust crate `rust_lib_calivene_example_rust_ui_todo_list`](../../Cargo.toml). See the [Linux configuration](linux/CMakeLists.txt) for the relative crate path and library name.

## Verify the build

Start here and replace `windows` with a native device ID from `flutter devices`. The [integration test](../integration_test/simple_test.dart) checks task submission, completion, filtering, deletion and release of the Rust state handle.

```sh
cd ..
flutter pub get
flutter test integration_test/simple_test.dart -d windows
```

After changing the public Rust API, run `calivene_codegen generate` in the parent Flutter directory using [calivene.yaml](../calivene.yaml), then rerun the test. The plugin handles only native compilation and packaging.
