# Calivene Dart integration suite

[简体中文](README.zh-CN.md)

This package exercises Calivene from the Dart VM without a Flutter app. Start with the [Rust adder](rust/src/api/simple.rs), its [Dart binding](lib/src/rust/api/simple.dart) and the [test](test/api/simple_test.dart). The wider suite covers callbacks, streams, opaque values, lifetimes and library initialization. For a small executable, see [dart_minimal](../dart_minimal/README.md).

## Run the native tests

Use Dart 3.13 or later in the 3.x series, Rust 1.88 or later, Cargo and a native linker. Run from this directory in the full checkout. The [Dart package](pubspec.yaml) uses local dependencies and the [Rust crate](rust/Cargo.toml) links [a second bridge](../native_symbol_prefix/README.md) on native targets. Generated bindings are checked in.

```sh
dart pub get
dart test test/api/simple_test.dart
```

The test initializes `RustLib` and checks that `simpleAdderTwinNormal` returns `142` for `42` and `100`. For the full suite, use the [repository runner’s VM options](../../tools/dev/lib/src/makefile_dart/test.dart).

```sh
dart --enable-vm-service=0 --no-dds run test
```

The [memory tests](test/with_vm_service_test.dart) need VM service access for garbage collection. Keep [test concurrency](dart_test.yaml) at one because suites share a Rust logger. The [test configuration](test/.test_config.dart) disposes `RustLib` after each suite.

## Build and load the library

The [Dart hook](hook/build.dart) builds the release `cdylib` with `internal_feature_for_testing`. The generator uses the same feature so [feature-gated calls](test/api/misc_no_twin_example_a_test.dart) are available. To build manually, run the following command here.

```sh
cargo build --release --manifest-path rust/Cargo.toml --features internal_feature_for_testing
```

The [desktop loader](../../dart/lib/src/loader/_io.dart) tries a packaged `calivene_example_pure_dart` library first, then `rust/target/release/` relative to the working directory. Set `CALIVENE_DART_LOAD_EXTERNAL_LIBRARY_NATIVE_LIB_DIR` to the directory containing a custom build to prefer it. If the content hash differs, check that directory and rebuild with the current bindings.

## Change the API or test cases

[calivene.yaml](calivene.yaml) enables `full_dep`, constant parsing and lifetime support. For the adder, [generated Dart code](lib/src/rust/calivene_generated.dart) encodes arguments with CST, calls a dedicated FFI function and decodes the result with DCO. Compare the same call in [pure_dart_pde](../pure_dart_pde/README.md).

1. Edit the source cases in [rust/src/api](rust/src/api) or [test/api](test/api). For changes that affect generated variants, run `bash ./calivene_dev generate-internal-calivene-example-pure-dart` from the **repository root** in Bash. The [fixture generator](../../tools/dev/lib/src/calivene_example_pure_dart_generator/generator.dart) refreshes both packages and their test entry points. It needs Dart 3.13 or later in the 3.x series and rustfmt for `nightly-2025-02-01`.
2. When starting without bindings, generate [native_symbol_prefix](../native_symbol_prefix/README.md) first. Return here and run the commands below with `cargo-expand`, rustfmt and LLVM/libclang available. The local generator uses `ffigen` and runs `build_runner` for Freezed and JSON models. The example uses Freezed 4 so its generated constructors compile on Dart 3.13 and later.

```sh
dart pub get
cargo run --manifest-path ../../Cargo.toml --locked --no-default-features --features codegen --bin calivene_codegen -- generate
```

Rerun the tests. Regenerate the [PDE bindings](../pure_dart_pde/README.md) separately if the PDE API changed. The generator writes [lib/src/rust](lib/src/rust), [rust/src/calivene_generated.rs](rust/src/calivene_generated.rs) and [calivene_generated.h](calivene_generated.h).

## Benchmarks and browser tests

Run `dart test test/protobuf_benchmark_test.dart` to verify that recursive messages and byte fields survive a round trip between Rust and Dart.

After editing the [benchmark schema](benchmark/protobuf/protobuf_for_benchmark.proto), run `just generate` in [benchmark/protobuf](benchmark/protobuf/justfile) with `protoc`, `protoc-gen-rs` and `protoc-gen-dart` on `PATH`. Install the Rust plugin with `cargo install protobuf-codegen --version 3.7.2 --locked` to match the [Rust runtime](rust/Cargo.toml). The Dart plugin comes from `protoc_plugin`. The recipe regenerates the Dart messages and both Rust modules, preserving each package’s existing [module declarations](rust/src/auxiliary/mod.rs).

Run `dart run bin/simple_benchmark.dart benchmark results.json PrimeNumber` here to time the matching benchmarks. The [benchmark driver](benchmark/src/simple_benchmark_main.dart) takes a mode, an output path and an optional regular expression. It overwrites the specified JSON file.

From the repository root in Bash, `bash ./calivene_dev test-dart-web --package examples/pure_dart` runs the [browser entry point](test/dart_web_test_entrypoint.dart). Add `--wasm` to compile Dart to Wasm. The [web runner](../../tools/dev/lib/src/dart_web_test_utils/run_test.dart) builds Rust with `wasm-pack` and a nightly toolchain with `rust-src` and the `wasm32-unknown-unknown` target. Set `CALIVENE_WASM_TOOLCHAIN` to select the compiler. [CI](../../.github/workflows/ci.yaml) matches `wasm-bindgen-cli` to the version in the [Rust lockfile](rust/Cargo.lock).

<!--
// CALIVENE_INTERNAL_GENERATOR: {"skipPde":true}
-->
