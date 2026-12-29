---
title: Introduction
hide_title: true
---

<!-- AUTO-GENERATED FILE - DO NOT EDIT -->

# Calivene

<picture>
  <source media="(prefers-color-scheme: dark)" srcSet={require("@site/misc/logo_dark.png").default} />
  <img src={require("@site/misc/logo.png").default} alt="Calivene" width="560" />
</picture>

[简体中文](https://github.com/blueokanna/Calivene/blob/main/README.zh-CN.md)

Calivene generates typed Dart bindings from Rust APIs for Dart and Flutter applications. The bridge supports synchronous calls, futures, and streams. Native applications load Rust through FFI. Browser applications run Rust in a threaded WebAssembly module.

## Quickstart

The CargoKit quickstart requires Git, Rust 1.88 or later, and a Flutter SDK with Dart 3.11 or later. Use `flutter doctor` to verify the toolchain and `flutter devices` to find a native target. The `calivene` Rust crate provides the `calivene_codegen` executable.

Install the CLI from source and create a Flutter app with CargoKit.

```sh
git clone https://github.com/blueokanna/Calivene.git
cd Calivene
rustup component add rustfmt
cargo install --path . --locked --no-default-features --features codegen --bin calivene_codegen
calivene_codegen --version

cd examples
calivene_codegen create my_app --local --skip-fvm-install
cd my_app
flutter run
```

Create the app directly under `Calivene/examples/` so `--local` resolves both packages from the checkout. `--skip-fvm-install` skips SDK installation through FVM. Select a native device or run `flutter run -d windows` on Windows. The application displays `Hello, Tom!`, returned by Rust.

To check the generated app on Windows, run `flutter test integration_test/simple_test.dart -d windows` from the app root.

<details>
<summary>Change the Rust greeting and rebuild</summary>

Stop the app. In `rust/src/api/simple.rs`, change `Hello, {name}!` to `Hi, {name}!`. From the app root, regenerate the bindings and run the app again.

```sh
calivene_codegen generate --skip-fvm-install
flutter run
```

The app displays `Hi, Tom!`. Update the assertion in `integration_test/simple_test.dart` before rerunning the test. Keep `await RustLib.init()` before the first Rust call. After editing a public Rust signature, regenerate the bindings from the directory containing `calivene.yaml`. The generator can install `cargo-expand` when needed. Projects with `full_dep: true` also require `cbindgen` and Clang for `ffigen`.

</details>

Add `--integration-backend native-assets` to `create` to use Native Assets. To add Calivene to an existing Flutter app directly under `Calivene/examples/`, run `calivene_codegen integrate --local --skip-fvm-install` from that app’s root. [Quickstart guide](./quickstart.md)

## Packages

| Package | Role | Minimum SDK |
| --- | --- | --- |
| [`calivene` Rust crate](https://github.com/blueokanna/Calivene/blob/main/Cargo.toml) | The single production Rust crate. Default features include the `runtime` feature for FFI, task execution, streams, and platform transport. Enable `codegen` for the `calivene::codegen` API and `calivene_codegen` CLI. | Rust 1.88, Edition 2024 |
| [`calivene` Dart package](https://github.com/blueokanna/Calivene/blob/main/dart/README.md) | Runtime for generated Dart bindings and the Native Assets builder at `package:calivene/native_assets.dart`. | Dart 3.10 |

Keep the generator, Rust crate, and Dart runtime on the same Calivene release. The example projects use path dependencies to exercise the checkout directly. [Examples](https://github.com/blueokanna/Calivene/blob/main/examples/README.md)

For **1.1.0**, rebuild the CLI from this checkout, update both runtime dependencies, run `calivene_codegen generate` from the application root and rebuild the native or WebAssembly library. Generated SSE bindings now use bulk operations for fixed-width numeric vectors. The element count and byte order are unchanged. Review the [decoding and stream limits](https://github.com/blueokanna/Calivene/blob/main/runtime/WIRE.md) before upgrading applications that send large lists of empty records or reorder events across workers.

Projects using the previous bridge symbol and file names must regenerate both bindings, update their imports and output paths, and rebuild the native and WebAssembly libraries with the Dart application. [Migration guide](./guides/miscellaneous/upgrade/single-crate.md)

## Native integration

- **Dart VM** uses the generated bindings to load a native Rust library. The minimal example builds the library with a Dart build hook, and its test calls Rust through the same bindings. [Minimal Dart example](https://github.com/blueokanna/Calivene/blob/main/examples/dart_minimal/README.md)
- **Flutter with CargoKit** uses platform build scripts to compile and bundle the Rust library. CargoKit is the default backend and needs Dart 3.11 or later on the build host. Its bundled NextJson WebAssembly module reads build configuration and selects precompiled libraries. Builds from Rust source require Cargo and the target platform toolchain. [CargoKit guide](./manual/integrate/04-cargokit.md)
- **Flutter with Native Assets** uses `hook/build.dart` to compile the Rust crate with Cargo and register the library as a code asset. Use a Flutter SDK with build-hook and code-asset support that meets the app's SDK constraint, and pin the Rust toolchain in the crate's `rust-toolchain.toml`. [Native Assets guide](./manual/integrate/03-native-assets.md)

### HarmonyOS / OpenHarmony

Both Flutter backends support ARM64 (`ohos-arm64`, `aarch64-unknown-linux-ohos`) and x86-64 (`ohos-x64`, `x86_64-unknown-linux-ohos`). Use an OHOS-enabled Flutter SDK, DevEco Studio, and the OpenHarmony native SDK. Set `OHOS_SDK_HOME` to the SDK directory containing `llvm` and `sysroot`. Native Assets also requires the Flutter SDK to pass OHOS target and compiler information to build hooks. [HarmonyOS setup](./guides/miscellaneous/harmony-os.md)

From the repository root, build an unsigned ARM64 release HAP using the CargoKit example. Use `ohos-x64` for an x86-64 build.

```sh
rustup target add aarch64-unknown-linux-ohos x86_64-unknown-linux-ohos
cd examples/flutter_via_create
flutter pub get
flutter build hap --release --target-platform ohos-arm64 --no-codesign --target ohos/ohos_device_smoke_main.dart
```

The setup guide records unsigned HAP packaging checks for both backends. To run the device smoke test, sign the HAP and use a target visible to `hdc`. [Device smoke test](https://github.com/blueokanna/Calivene/blob/main/tools/manual_tests/ohos-device-smoke.md)

## Threaded WebAssembly

Dart can compile to JavaScript or WebAssembly. Both modes load the threaded Rust WebAssembly module. Install `wasm-pack` and a Rust nightly toolchain with `rust-src` and the `wasm32-unknown-unknown` target. The build uses `nightly` by default. Set `CALIVENE_WASM_TOOLCHAIN` to select a specific nightly.

From the repository root, build the Rust web module and launch the Flutter example in Chrome. Add `--wasm` to `flutter run` to compile Dart to WebAssembly.

```sh
cd examples/flutter_via_create
flutter pub get
calivene_codegen build-web
flutter run -d chrome --web-header=Cross-Origin-Opener-Policy=same-origin --web-header=Cross-Origin-Embedder-Policy=require-corp
```

Deploy the generated JavaScript and Rust WebAssembly artifacts from the same build. Configure cross-origin isolation so workers can share WebAssembly memory. Stream events and completion are delivered in sequence for each Rust sink, including when its clones send from different workers. [Server headers](./manual/miscellaneous/02-web-cross-origin.md) · [Browser tests](https://github.com/blueokanna/Calivene/blob/main/examples/dart_minimal/README.md#browser-tests)

## Data contracts

- **Existing Rust APIs.** Qualified `serde_json::Value` and `chrono::DateTime<chrono::Utc>` signatures map to Dart `Object?` and UTC `DateTime`. The application supplies the corresponding Rust dependencies. Calivene also accepts `chrono::DateTime<Utc>` with `chrono::Utc` in scope. [Migration details](./guides/miscellaneous/upgrade/regular.md)
- **Buffer ownership.** Synchronous SSE results copy typed lists before the native allocation is released. Asynchronous results can share aligned storage. Fields occupying at most one sixteenth of a backing buffer of 64 KiB or larger are copied to release the larger allocation sooner. [Measuring performance](./guides/performance/overview.md)
- **Time.** `calivene::tzcraft::{Ticks, Date, CivilDateTime}` map to Dart `DateTime` in UTC. `Date` maps to midnight UTC and `Duration` maps to Dart `Duration`. Use `toLocal()` for display. Native codecs and SSE use microseconds, while web CST and DCO use milliseconds. [Time conversions](./guides/types/translatable/detailed/tzcraft.md)
- **JSON.** `calivene::nextjson::Value` maps to Dart `Object?`. The bridge transfers JSON text, and numbers are subject to Dart's JSON number representation. [JSON values](./guides/types/translatable/detailed/nextjson.md)
- **Portable codecs.** With default features disabled, `calivene::wire` provides time conversions and bounded codecs for `no_std` targets with `alloc`. `BinaryCodec` supports caller-owned buffers and borrowed decoding, with limits on bytes, collections, nesting, value count, and decode work. `JsonCodec` limits document size and decode depth. [Wire contracts](https://github.com/blueokanna/Calivene/blob/main/runtime/WIRE.md)

For binary generator diagnostics, run `calivene_codegen generate --dump mir,generator-spec --dump-format rustbinary` in a configured project. Structured dumps default to JSON and source artifacts use plain text. Dumps can include source code and local paths.

## Verify a checkout

Run the Rust library tests and check the portable API on a bare-metal target from the repository root. The first command installs the `cbindgen` version used by CI for generator tests.

```sh
cargo install cbindgen --version 0.29.4 --locked
cargo test --workspace --all-features --lib --locked
rustup target add --toolchain 1.88.0 thumbv6m-none-eabi
cargo +1.88.0 check --locked --no-default-features --target thumbv6m-none-eabi
```

To verify a crates.io release archive, package the crate and compile its included sources with Rust 1.88.

```sh
cargo +1.88.0 package --locked --all-features
```

From the repository root, run the Dart runtime tests with a Dart SDK that meets the test dependencies' constraints.

```sh
cd dart
dart pub get
dart test
```

For an end-to-end native check, start at the repository root with Dart 3.13 or later in the 3.x series and a native linker. The example prints `Call Rust and get: 100+200 = 300`.

```sh
cd examples/dart_minimal
dart pub get
dart run lib/main.dart
dart test test/minimal_test.dart
```

## License

Calivene is distributed under [Apache-2.0](https://github.com/blueokanna/Calivene/blob/main/LICENSE). Inherited code retains its license notices, including the MIT notices for [generator code](https://github.com/blueokanna/Calivene/blob/main/codegen/LICENSE-MIT) and [Dart runtime code](https://github.com/blueokanna/Calivene/blob/main/dart/LICENSE-MIT), the [Dart SDK notice](https://github.com/blueokanna/Calivene/blob/main/runtime/src/dart_api/LICENSE), and the [CargoKit notice](https://github.com/blueokanna/Calivene/blob/main/codegen/assets/integration_template/cargokit/app/rust_builder/cargokit/LICENSE).

## Acknowledgements

Calivene builds on [flutter_rust_bridge](https://github.com/fzyzcjy/flutter_rust_bridge). Thank you to its maintainers and contributors.
