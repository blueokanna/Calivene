# Calivene Dart tests for PDE dispatch

[简体中文](README.zh-CN.md)

This generated variant of [pure_dart](../pure_dart/README.md) runs Dart integration tests through Calivene’s PDE serialization and dispatch path. Compare the [adder test](test/api/simple_test.dart) with its [Rust implementation](rust/src/api/simple.rs). The Dart API stays the same while the native call changes.

[calivene.yaml](calivene.yaml) omits `full_dep`, so Calivene generates the native bindings directly without invoking `ffigen`. The [Dart implementation](lib/src/rust/calivene_generated.dart) serializes the two integers with `SseSerializer` and calls `pdeCallFfi` with a function ID. The [Rust dispatcher](rust/src/calivene_generated.rs) routes the call to the adder. [calivene_generated.h](calivene_generated.h) is a placeholder in this mode.

## Run on the Dart VM

Use Dart 3.13 or later in the 3.x series, Rust 1.88 or later, Cargo and a native linker. Keep the full checkout for the local [Dart](pubspec.yaml) and [Rust](rust/Cargo.toml) dependencies. From this directory, use the checked-in bindings to test the adder and serializer cleanup.

```sh
dart pub get
dart test test/api/simple_test.dart test/serializer_dispose_test.dart
```

The adder returns `142` for `42` and `100`. The [serializer tests](test/serializer_dispose_test.dart) check that encoding failures release memory once and that Dart leaves transferred buffers to Rust. Run the full suite with the [repository’s VM options](../../tools/dev/lib/src/makefile_dart/test.dart).

```sh
dart --enable-vm-service=0 --no-dds run test
```

The [VM service tests](test/with_vm_service_test.dart) need garbage collection support. Keep [concurrency](dart_test.yaml) at one because suites share a Rust logger. The [native symbol test](test/native_symbol_prefix_test.dart) runs a second bridge in the same library.

## Locate or rebuild the library

The [Dart hook](hook/build.dart) and generator both enable `internal_feature_for_testing`. To reproduce the release build manually, run the following command here.

```sh
cargo build --release --manifest-path rust/Cargo.toml --features internal_feature_for_testing
```

The library stem is `calivene_example_pure_dart_pde`. The [desktop loader](../../dart/lib/src/loader/_io.dart) tries the packaged library first, then this package’s `rust/target/release/` relative to the current directory. To prefer a custom build, set `CALIVENE_DART_LOAD_EXTERNAL_LIBRARY_NATIVE_LIB_DIR` to its containing directory. The sibling `pure_dart` build has a different API hash and exports.

## Refresh the generated cases and bindings

1. Make shared API and test changes in [pure_dart](../pure_dart/README.md). The [copy step](../../tools/dev/lib/src/calivene_example_pure_dart_generator/pde_generator.dart) rewrites package names, removes `full_dep` and excludes the benchmark driver. Changes to copied files here can be overwritten.
2. From the **repository root** in Bash, run `bash ./calivene_dev generate-internal-calivene-example-pure-dart` to regenerate the cases and test entry points for both packages. This step uses Dart 3.13 or later in the 3.x series and rustfmt for `nightly-2025-02-01`.
3. If bindings are missing, generate [native_symbol_prefix](../native_symbol_prefix/README.md) first. For the PDE bindings, return to this directory with `cargo-expand` and rustfmt available. The generator also runs `build_runner` for Freezed and JSON models.

```sh
dart pub get
cargo run --manifest-path ../../Cargo.toml --locked --no-default-features --features codegen --bin calivene_codegen -- generate
```

Rerun the native tests after generation.

## Browser tests

From the repository root in Bash, `bash ./calivene_dev test-dart-web --package examples/pure_dart_pde` runs [the browser entry point](test/dart_web_test_entrypoint.dart). Add `--wasm` to compile Dart to Wasm. The [web runner](../../tools/dev/lib/src/dart_web_test_utils/run_test.dart) builds Rust with `wasm-pack` and a nightly toolchain with `rust-src` and the `wasm32-unknown-unknown` target. Set `CALIVENE_WASM_TOOLCHAIN` to select the compiler. [CI](../../.github/workflows/ci.yaml) matches `wasm-bindgen-cli` to the version in the [Rust lockfile](rust/Cargo.lock).
