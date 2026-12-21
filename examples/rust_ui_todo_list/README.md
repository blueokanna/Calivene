# Calivene · Todo list with Rust state

[简体中文](README.zh-CN.md) · [Examples](../README.md)

The [Rust model](src/app.rs) keeps items, the next ID, the input text and the active filter in `RustState`. The [Flutter view](ui/lib/main.dart) synchronizes the text field through `SyncTextField` and renders the result of `filteredItems()`. The `calivene: ui_mutation` implementation groups `add`, `toggle` and `remove`. Items live in memory for the lifetime of the state.

## Run and check the UI

This directory is the [Rust crate](Cargo.toml). The [Flutter project](ui/pubspec.yaml) lives in `ui/`. Use Rust 1.88 or later, Cargo and the native tools for your platform. The [lockfile](ui/pubspec.lock) requires Dart 3.11 or later in the 3.x series. For HarmonyOS, use a Flutter fork with OHOS support. Start here and replace `windows` with a native device ID.

```sh
cd ui
flutter pub get
flutter devices
flutter run -d windows
```

1. Enter two tasks, pressing Enter after each. The input should clear after each submission.
2. Check one task. Select **active** and then **completed** to see the two tasks separately.
3. Return to **all** and use the close icon to remove one item. Check that the other remains.

Quit the app and run the [integration test](ui/integration_test/simple_test.dart) from `ui/`. It submits English and Chinese text, checks that the field clears, and verifies completion, filtering and deletion. It also checks that a late toggle for a deleted item leaves the remaining task unchanged and that unmounting releases the Rust state handle.

```sh
flutter test integration_test/simple_test.dart -d windows
```

## Follow a state update

The generated [`runRustApp`](ui/lib/src/rust/calivene_generated.dart) initializes Calivene, creates `RustState` and listens for mutation notifications. The mounted widget calls `setState` when a notification arrives. The local [build plugin](ui/rust_builder/README.md) uses CargoKit to compile the crate one level above `ui/`.

After changing the public model, run `calivene_codegen generate` **inside `ui/`** with the [workspace generator](../README.md) and `cargo-expand` installed. [ui/calivene.yaml](ui/calivene.yaml) selects `crate::app` from `../`, sets `default_dart_async: false` and `type_64bit_int: true`, and writes the [Dart API](ui/lib/src/rust/app.dart) and [Rust bindings](src/calivene_generated.rs). Rebuild the app to load the changes.
