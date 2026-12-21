# Calivene binding generation with Cargo

[简体中文](README.zh-CN.md)

This example extends the [minimal Dart example](../dart_minimal/README.md) with a [Cargo build script](rust/build.rs) and Rust-to-Dart logging. It shows how to keep bindings in sync when Cargo builds the native library.

## Run and test

Use Dart 3.13 or later in the 3.x series, Rust 1.88 or later with Cargo and rustfmt, a native linker and `cargo-expand`. Keep Dart on `PATH` during the Rust build. Run from this directory in the Calivene checkout so the [local dependencies](pubspec.yaml) resolve.

```sh
dart pub get
cargo build --release --manifest-path rust/Cargo.toml
dart run lib/main.dart
dart test test/minimal_test.dart
```

[main.dart](lib/main.dart) initializes `RustLib` and prints `Call Rust and get: 100+200 = 300`. The [tests](test/minimal_test.dart) also call `emitLogMessage` and check that Dart receives a `WARNING` from `calivene_build_rs_test`. The [Rust initializer](rust/src/api/minimal.rs) enables backtraces and leaves the logger available for `enable_calivene_rust_to_dart_logging!()`.

## How the two build steps interact

1. The [Dart hook](hook/build.dart) uses [`simpleBuild`](../../tools/dev/lib/build.dart) to invoke `cargo build --release` in `rust/`. The explicit Cargo command above lets you inspect this stage separately. Dart supplies the hook arguments automatically.
2. When Cargo runs `build.rs`, the script uses the local [`calivene` build dependency with the `codegen` feature](rust/Cargo.toml) to read `../calivene.yaml` relative to the crate. It generates [Dart bindings](lib/src/rust) and [Rust glue](rust/src/calivene_generated.rs) from [the API](rust/src/api). No separate generator invocation is needed. Check `rust/logs/` or add `-vv` to the Cargo command for details.
3. The [desktop loader](../../dart/lib/src/loader/_io.dart) tries the packaged library first and falls back to `rust/target/release/` relative to the working directory. The library stem is `calivene_example_dart_build_rs`. To prefer a different build, set `CALIVENE_DART_LOAD_EXTERNAL_LIBRARY_NATIVE_LIB_DIR` to the directory containing its `.dll`, `.so` or `.dylib`.

After editing [calivene.yaml](calivene.yaml) alone, Cargo may consider the crate up to date because the file is outside `rust/`. In that case, run `cargo run --manifest-path ../../Cargo.toml --locked --no-default-features --features codegen --bin calivene_codegen -- generate` here, then rebuild and retest. The optional `rerun-if-changed=src/api` line in `build.rs` is commented out. Enabling it would also miss changes to types defined outside that directory.
