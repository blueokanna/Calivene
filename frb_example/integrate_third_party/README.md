# Calivene bindings for a third-party Rust crate

[简体中文](README.zh-CN.md) · [Examples](../README.md)

This fixture generates Dart bindings for `web-audio-api` alongside a local Rust API. The [crate manifest](rust/Cargo.toml) disables the dependency’s default features. The [Flutter entry point](lib/main.dart) is empty. Use the integration test to load the compiled bridge and the source examples to inspect the generated API.

## Check the bindings

Use the full checkout, Rust 1.88 or later, Cargo and the native tools for the chosen target. Use a Flutter SDK with Dart 3.9.2 or later in the 3.x series for the [locked dependencies](pubspec.lock). Run from this directory and replace `windows` with a native device ID.

```sh
flutter pub get
flutter devices
flutter test integration_test/simple_test.dart -d windows
```

The [CargoKit plugin](rust_builder/README.md) builds the Rust library. The [tests](integration_test/simple_test.dart) construct `web-audio-api` 1.8 recorders with default and explicit WAV options on an empty media stream. An unsupported MIME type must return `AnyhowException` and leave the stream usable. The tests do not record or play audio and require no audio device.

## Inspect or change the interface

- [calivene.yaml](calivene.yaml) sets `rust_input: crate::api,web-audio-api`. This scans both the [local API](rust/src/api) and the Cargo dependency. It also enables constant parsing, `type_64bit_int` and diagnostic dumps.
- [External declarations](rust/src/third_party/web_audio_api/mod.rs) use `#[cfg(frb_expand)]` on metadata-only declarations and `frb: external` and `frb: ignore` metadata to control which methods appear. The [extension methods](rust/src/api/override_web_audio_api.rs) adapt signatures. For example, `frb_override_decode_audio_data_sync` opens a path supplied by Dart.
- The [opaque Rust wrapper](rust/src/api/media_element.rs) holds a `Mutex<web_audio_api::MediaElement>`. The `dart_type_rename` mapping exposes `MyMediaElement` as [`MediaElement`](lib/src/rust/api/media_element.dart). Compare it with [the generated third-party types](lib/src/rust/third_party/web_audio_api).

After changes, install the [workspace generator](../README.md) and `cargo-expand`. From this directory, fetch the dependency sources, regenerate the bindings and rerun the test. With `dump_all: true`, intermediate generator output goes under `rust/target/frb_dump/`.

```sh
cargo fetch --manifest-path rust/Cargo.toml
calivene_codegen generate
flutter test integration_test/simple_test.dart -d windows
```
