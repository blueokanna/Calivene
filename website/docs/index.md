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

Calivene 1.0.0 generates Dart bindings for Rust libraries. It provides synchronous calls, asynchronous tasks and streams, and typed data across the Dart–Rust boundary. Flutter applications can package their Rust library through CargoKit or Native Assets.

## Build from source

The root `calivene` crate uses Edition 2024 and requires Rust 1.88 or later. The `calivene` Dart package, including its Native Assets build hook, requires Dart 3.10.0 or later. Install `cargo-expand` for binding generation. Projects using `full_dep: true` also require the `cbindgen` executable and a Clang installation usable by Dart's `ffigen`.

CargoKit requires Dart 3.11 or later on the build host. The generator uses NextJson for JSON, YAML and TOML. CargoKit bundles [NextJson as WebAssembly](https://github.com/blueokanna/Calivene/blob/main/tools/README.md#configuration-codec) to read configuration and select precompiled libraries without installing Rust or Node.js. Building native libraries from source requires Rust.

```sh
cargo install --path . --locked --no-default-features --features codegen --bin calivene_codegen
calivene_codegen --version
```

Run `calivene_codegen create my_app --local` from `examples` to scaffold an application against this checkout. The generated app and its integration backend may require a newer Dart SDK. `calivene_codegen generate` reads `calivene.yaml` and emits the Rust and Dart bindings.

For dependency and `frb: ...` updates, see the [single-crate migration guide](guides/miscellaneous/upgrade/single-crate.md).

## HarmonyOS

Use an OHOS-enabled Flutter distribution, DevEco Studio, and the OpenHarmony native SDK. Set `OHOS_SDK_HOME` to the SDK directory that contains `llvm` and `sysroot`. The CargoKit integration maps `arm64-v8a` and `x86_64` to their Rust OHOS targets and stages the corresponding `.so` for HAP packaging.

```sh
export RUSTUP_TOOLCHAIN=1.88.0
rustup target add aarch64-unknown-linux-ohos x86_64-unknown-linux-ohos
cd examples/flutter_via_create
flutter pub get
flutter build hap --release --target-platform ohos-arm64 --no-codesign --target ohos/ohos_device_smoke_main.dart
```

For x86-64, use `ohos-x64`. Build each architecture in a clean output directory and save each HAP separately. Projects using Native Assets require a Flutter SDK that exposes OHOS target information to build hooks. The hook builds and registers the Rust shared library for either ABI.

CargoKit and Native Assets both produced unsigned ARM64 and x86-64 release HAPs with Flutter `3.41.9+ohos-1.0.4`. For each HAP, the selected ABI's packaged Rust machine code matched the Rust 1.88.0 build. Running on a device requires signing and a target visible to `hdc`. [HarmonyOS setup](./guides/miscellaneous/harmony-os.md) · [Device smoke test](https://github.com/blueokanna/Calivene/blob/main/tools/manual_tests/ohos-device-smoke.md)

The tested Native Assets configuration resolves `code_assets` 1.2.1, `hooks` 2.0.2, and `native_toolchain_rust` 1.0.4+0 with the OHOS Flutter SDK's `meta` 1.17.0 pin. Each Native Assets HAP contains the Rust library for its selected ABI. Both CargoKit HAPs also contain the other ABI's Rust library.

The [Rust UI counter](https://github.com/blueokanna/Calivene/blob/main/examples/rust_ui_counter/README.md) also has a verified unsigned ARM64 release build. Its integration test checks state updates and disposal. Packaging checks alone cannot establish device behavior.

## WebAssembly

Rust runs as a threaded WebAssembly module with either JavaScript or WebAssembly output from Dart. Install `wasm-pack` and a Rust nightly with `rust-src` and the `wasm32-unknown-unknown` target. Select the compiler with `CALIVENE_WASM_TOOLCHAIN`. Serve the app with cross-origin isolation enabled so the browser can share WebAssembly memory.

The [minimal browser test](https://github.com/blueokanna/Calivene/blob/main/examples/dart_minimal/README.md#browser-tests) covers initialization and a Rust call. The [full FFI](https://github.com/blueokanna/Calivene/blob/main/examples/pure_dart/README.md) and [PDE](https://github.com/blueokanna/Calivene/blob/main/examples/pure_dart_pde/README.md) suites cover both time and JSON conversions.

## Runtime and data contracts

| Component | Responsibility |
| --- | --- |
| `calivene` Rust crate | The default `runtime` feature provides FFI, task execution, streams, and platform transport. Enable `codegen` for the `calivene::codegen` API and the `calivene_codegen` binary. |
| [`calivene::wire`](https://github.com/blueokanna/Calivene/blob/main/runtime/WIRE.md) | Portable Tzcraft time conversions and bounded NextJson and RustBinary payload codecs for `no_std` and `alloc`, available with default features disabled. |
| [`calivene` Dart package](https://github.com/blueokanna/Calivene/blob/main/dart/README.md) | Dart runtime for generated bindings and Native Assets build hooks through `package:calivene/native_assets.dart`. |

Use `calivene::tzcraft::{Ticks, Date, CivilDateTime, Duration}` for time and `calivene::nextjson::Value` for JSON. Regenerate bindings after updating the package names and Rust signatures. Dart timestamps use UTC. Apply `toLocal()` at the point of presentation.

Calivene's Cargo workspace has no Chrono or Serde dependencies. The optional C header workflow invokes cbindgen as a separate tool.

`calivene::wire::BinaryCodec` writes into caller-owned storage and supports borrowed decoding. Its limits cover bytes, collection length, nesting, value count, and decode work. `JsonCodec` bounds JSON input size and decode depth. In Dart, asynchronous SSE byte lists and aligned typed lists can share the message buffer. Synchronous results copy list data before Rust frees the FFI buffer. Unaligned typed lists use a copy where required by Dart's typed data API. SSE writes byte-backed 64-bit lists into the outgoing buffer in one bulk copy.

A synchronous SSE benchmark on Windows with Dart 3.14.2 AOT and Rust 1.88.0 sent 128 signed and 128 unsigned lists of 1 MiB each through the bridge and back. Median time fell from 4.12 s to 0.90 s, and median peak process RSS fell from 54.0 MiB to 50.5 MiB. The comparison used three processes per implementation and seven timed samples per process.

## Structured diagnostics

Run `calivene_codegen generate --dump mir,generator-spec --dump-format rustbinary` from a configured project to write binary diagnostics. In `calivene.yaml`, set `dump: [mir, generator_spec]` and `dump_format: rustbinary` for the same selection. Structured diagnostics default to JSON, and source artifacts use plain text. Diagnostic files can contain source code and local paths.

The portable data APIs use `core` and `alloc`. The generator requires a host filesystem and subprocesses. The Rust runtime uses `std` for task scheduling and platform integration. Native timestamps and SSE use microseconds. Web CST and DCO use milliseconds. [Time conversion](./guides/types/translatable/detailed/tzcraft.md) · [JSON values](./guides/types/translatable/detailed/nextjson.md)

## Verification

```sh
cargo +1.88.0 install cbindgen --version 0.29.4 --locked
cargo test --workspace --all-features --lib --locked
rustup target add --toolchain 1.88.0 thumbv6m-none-eabi
cargo +1.88.0 check --locked --no-default-features --target thumbv6m-none-eabi
cd dart
dart pub get
dart test
```

Calivene is distributed under Apache-2.0. The repository includes the license notices for inherited code. [Apache-2.0 license](https://github.com/blueokanna/Calivene/blob/main/LICENSE)
