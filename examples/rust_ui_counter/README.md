# Calivene · Counter with Rust state

[简体中文](README.zh-CN.md) · [Examples](../README.md)

The [Rust model](src/app.rs) declares `RustState` with `calivene: ui_state` metadata and defines its `base_state` field and `set_base_state` method. Its constructor sets `count` to `100`. The [Flutter view](ui/lib/main.dart) reads `state.count` and binds **+1** directly to `state.increment`. The `calivene: ui_mutation` annotation on `increment` lets the generated adapter notify Flutter after the change.

## HarmonyOS

Follow the [app build instructions](../README.md#harmonyos-builds) in `ui/` to create the OHOS runner. The [plugin CMake configuration](ui/rust_builder/ohos/src/main/cpp/CMakeLists.txt) builds the Rust crate one directory above `ui/`. The unsigned ARM64 release HAP contained `librust_lib_calivene_example_rust_ui_counter.so` with the same machine code as the Rust 1.88.0 build. Device verification requires signing the app and checking that the button updates the count.

## Run and check the UI

This directory is the [Rust crate](Cargo.toml). The [Flutter project](ui/pubspec.yaml) lives in `ui/`. Use Rust 1.88 or later, Cargo and the native tools for your platform. The [lockfile](ui/pubspec.lock) requires Dart 3.11 or later in the 3.x series. For HarmonyOS, use a Flutter fork with OHOS support. Start here and replace `windows` with a native device ID.

```sh
cd ui
flutter pub get
flutter devices
flutter run -d windows
```

On a fresh launch, check for `Count: 100`. Tap **+1** twice and verify that the label advances to `Count: 102`. Restart the app to create a new Rust state. For a model with lists and filters, see the [todo example](../rust_ui_todo_list/README.md).

Quit the app and run the [integration test](ui/integration_test/simple_test.dart) from `ui/`. It loads the Rust library, checks the initial count and both increments, then removes the widget and checks that the Rust state handle has been disposed.

```sh
flutter test integration_test/simple_test.dart -d windows
```

## Follow a state update

The generated [`runRustApp`](ui/lib/src/rust/calivene_generated.dart) initializes Calivene, creates `RustState` and listens for mutation notifications. The mounted widget calls `setState` when a notification arrives. The local [build plugin](ui/rust_builder/README.md) uses CargoKit to compile the crate one level above `ui/`.

After changing the public model, run `calivene_codegen generate` **inside `ui/`** with the [workspace generator](../README.md) and `cargo-expand` installed. [ui/calivene.yaml](ui/calivene.yaml) selects `crate::app` from `../`, sets `default_dart_async: false` and `type_64bit_int: true`, and writes the [Dart API](ui/lib/src/rust/app.dart) and [Rust bindings](src/calivene_generated.rs). Rebuild the app to load the changes.
