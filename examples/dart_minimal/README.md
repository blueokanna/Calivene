# Calivene minimal Dart example

[简体中文](README.zh-CN.md)

Follow one call from [Dart](lib/main.dart) to [Rust](rust/src/api/minimal.rs). `await RustLib.init()` loads the library and runs `init_app`. The generated [`minimalAdder`](lib/src/rust/api/minimal.dart) returns a `Future<int>` for the sum of two Rust `i32` values.

## Run on the Dart VM

Use Dart 3.13 or later in the 3.x series, Rust 1.88 or later, Cargo and a native linker. Run from this directory in the Calivene checkout. Both [Dart](pubspec.yaml) and [Rust](rust/Cargo.toml) use local path dependencies.

```sh
dart pub get
dart run lib/main.dart
dart test test/minimal_test.dart
```

The program prints `Call Rust and get: 100+200 = 300`. The [test](test/minimal_test.dart) checks the result through the same bindings.

## Build and load the library

The bindings are checked in. The [Dart build hook](hook/build.dart) calls [`simpleBuild`](../../tools/dev/lib/build.dart) to run a release build of the Rust `cdylib`. To reproduce that build manually, run `cargo build --release --manifest-path rust/Cargo.toml`.

The [desktop loader](../../dart/lib/src/loader/_io.dart) tries the packaged library first, then resolves `rust/target/release/` from the working directory. Look for `calivene_example_dart_minimal.dll` on Windows, `libcalivene_example_dart_minimal.so` on Linux or `libcalivene_example_dart_minimal.dylib` on macOS. For a custom target directory, set `CALIVENE_DART_LOAD_EXTERNAL_LIBRARY_NATIVE_LIB_DIR` to the directory containing the library. This override takes priority.

## Change the API

After changing a Rust signature, use `cargo-expand` and the [local generator](../../Cargo.toml) from this directory, then rerun the test.

```sh
cargo run --manifest-path ../../Cargo.toml --locked --no-default-features --features codegen --bin calivene_codegen -- generate
```

[calivene.yaml](calivene.yaml) selects `rust/src/api/**/*.rs` and writes bindings to [lib/src/rust](lib/src/rust) and [rust/src/calivene_generated.rs](rust/src/calivene_generated.rs). With the default dispatch mode, [calivene_generated.h](calivene_generated.h) is a placeholder. `dump_all` writes diagnostics under `rust/target/calivene_dump/`.

## Browser tests

The [repository runner](../../tools/dev/lib/src/makefile_dart/test.dart) requires [Dart 3.13 or later in the 3.x series](../../tools/dev/pubspec.yaml) and compiles [a separate entry point](test/dart_web_test_entrypoint.dart). From the repository root in Bash, run `bash ./calivene_dev test-dart-web --package examples/dart_minimal`. Add `--wasm` for Dart-to-Wasm compilation. The [web runner](../../tools/dev/lib/src/dart_web_test_utils/run_test.dart) builds Rust with `wasm-pack` and a nightly toolchain with `rust-src` and the `wasm32-unknown-unknown` target. Set `CALIVENE_WASM_TOOLCHAIN` to select the compiler. [CI](../../.github/workflows/ci.yaml) matches `wasm-bindgen-cli` to the version in the [Rust lockfile](rust/Cargo.lock).
