---
title: Introduction
hide_title: true
---

<!-- AUTO-GENERATED FILE - DO NOT EDIT -->

# Calivene

![Calivene](../static/calivene-mark.svg)

[简体中文](https://github.com/blueokanna/Calivene/blob/main/README.zh-CN.md)

Calivene 1.0.0 generates Dart bindings for Rust libraries. It provides synchronous calls, asynchronous tasks and streams, and typed data across the Dart–Rust boundary. Flutter applications can package their Rust library through CargoKit or Native Assets.

## Build from source

The Edition 2024 workspace requires Rust 1.88 or later. The Dart runtime requires Dart 3.9.2 or later. Install `cargo-expand` for binding generation. Projects using `full_dep: true` also require the `cbindgen` executable and a Clang installation usable by Dart's `ffigen`.

```sh
cargo +1.88.0 check --workspace --locked
cargo +1.88.0 install --path frb_codegen --locked
calivene_codegen --version
```

Run `calivene_codegen create my_app --local` from `frb_example` to scaffold an application against this checkout. `calivene_codegen generate` reads `calivene.yaml` and emits the Rust and Dart bindings.

## HarmonyOS

Use an OHOS-enabled Flutter distribution, DevEco Studio, and the OpenHarmony native SDK. Set `OHOS_SDK_HOME` to the SDK directory that contains `llvm` and `sysroot`. The CargoKit integration maps `arm64-v8a` and `x86_64` to their Rust OHOS targets and stages the corresponding `.so` for HAP packaging.

```sh
export RUSTUP_TOOLCHAIN=1.88.0
rustup target add aarch64-unknown-linux-ohos x86_64-unknown-linux-ohos
cd frb_example/flutter_via_create
flutter pub get
flutter build hap --release --target-platform ohos-arm64 --no-codesign --target ohos/ohos_device_smoke_main.dart
```

For x86-64, use `ohos-x64`. Build each architecture in a clean output directory and save each HAP separately. Projects using Native Assets require a Flutter SDK that exposes OHOS target information to build hooks. The hook builds and registers the Rust shared library for either ABI.

CargoKit and Native Assets both produced unsigned ARM64 and x86-64 release HAPs with Flutter `3.41.9+ohos-1.0.4`. For each HAP, the selected ABI's packaged Rust machine code matched the Rust 1.88.0 build. Running on a device requires signing and a target visible to `hdc`. [HarmonyOS setup](./guides/miscellaneous/harmony-os.md) · [Device smoke test](https://github.com/blueokanna/Calivene/blob/main/tools/manual_tests/ohos-device-smoke.md)

The [Rust UI counter](https://github.com/blueokanna/Calivene/blob/main/frb_example/rust_ui_counter/README.md) also has a verified unsigned ARM64 release build. Its integration test checks state updates and disposal. Packaging checks alone cannot establish device behavior.

## WebAssembly

Rust runs as a threaded WebAssembly module with either JavaScript or WebAssembly output from Dart. Install `wasm-pack` and a Rust nightly with `rust-src` and the `wasm32-unknown-unknown` target. Select the compiler with `CALIVENE_WASM_TOOLCHAIN`. Serve the app with cross-origin isolation enabled so the browser can share WebAssembly memory.

The [minimal browser test](https://github.com/blueokanna/Calivene/blob/main/frb_example/dart_minimal/README.md#browser-tests) covers initialization and a Rust call. The [full FFI](https://github.com/blueokanna/Calivene/blob/main/frb_example/pure_dart/README.md) and [PDE](https://github.com/blueokanna/Calivene/blob/main/frb_example/pure_dart_pde/README.md) suites cover both time and JSON conversions.

## Runtime and data contracts

| Component | Responsibility |
| --- | --- |
| `calivene_codegen` | Parses Rust interfaces and generates bindings. NextJson handles Cargo metadata, configuration, and structured diagnostics. |
| `calivene` | Rust and Dart runtimes for FFI, task execution, streams, and platform transport. |
| [`calivene_core`](https://github.com/blueokanna/Calivene/blob/main/calivene_core/README.md) | Portable Tzcraft time conversions and bounded NextJson and RustBinary payload codecs for `no_std` and `alloc`. |
| `calivene_hooks` | Dart Native Assets build integration. |

Use `calivene::tzcraft::{Ticks, Date, CivilDateTime, Duration}` for time and `calivene::nextjson::Value` for JSON. Regenerate bindings after updating the package names and Rust signatures. Dart timestamps use UTC. Apply `toLocal()` at the point of presentation.

Calivene's Cargo workspace has no Chrono or Serde dependencies. The optional C header workflow invokes cbindgen as a separate tool.

`calivene::wire::BinaryCodec` writes into caller-owned storage and supports borrowed decoding. Its limits cover bytes, collection length, nesting, value count, and decode work. `JsonCodec` bounds JSON input size and decode depth. In Dart, asynchronous SSE byte lists and aligned typed lists can share the message buffer. Synchronous results copy list data before Rust frees the FFI buffer. Unaligned typed lists use a copy where required by Dart's typed data API.

## Structured diagnostics

Run `calivene_codegen generate --dump mir,generator-spec --dump-format rustbinary` from a configured project to write binary diagnostics. In `calivene.yaml`, set `dump: [mir, generator_spec]` and `dump_format: rustbinary` for the same selection. Structured diagnostics default to JSON, and source artifacts use plain text. Diagnostic files can contain source code and local paths.

The portable crate uses `core` and `alloc`. The generator requires a host filesystem and subprocesses. The Rust runtime uses `std` for task scheduling and platform integration. Native timestamps and SSE use microseconds. Web CST and DCO use milliseconds. [Time conversion](./guides/types/translatable/detailed/tzcraft.md) · [JSON values](./guides/types/translatable/detailed/nextjson.md)

## Verification

```sh
cargo +1.88.0 install cbindgen --version 0.28.0 --locked
cargo +1.88.0 test --workspace --all-features --lib --locked
rustup target add --toolchain 1.88.0 thumbv6m-none-eabi
cargo +1.88.0 check --locked -p calivene_core --target thumbv6m-none-eabi
cd frb_dart
dart pub get
dart test
```

Calivene is distributed under the MIT license. The repository preserves upstream copyright and contributor attribution. [License](https://github.com/blueokanna/Calivene/blob/main/LICENSE) · [Contributor records](https://github.com/blueokanna/Calivene/blob/main/.all-contributorsrc) · [Individual credits](https://github.com/blueokanna/Calivene/blob/main/.all-contributors-custom.yaml)
