# Calivene sanitizer fixture

[简体中文](README.zh-CN.md)

**This fixture contains deliberate memory errors and data races.** Use an isolated test environment for the sanitizer suite. Some child processes are expected to fail. The [ordinary Dart test](test/dummy_test.dart) is empty and cannot validate sanitizer coverage.

## Check the two control cases

Use the full checkout with Rust 1.88 or later, Cargo and a native linker. For Dart, the [local tools dependency](../../tools/dev/pubspec.yaml) requires Dart 3.13 or later in the 3.x series. From this directory, run the two `Good` cases to check the entry points without triggering a deliberate fault.

```sh
cargo run --manifest-path rust/Cargo.toml --bin calivene_example_deliberate_bad_bin -- RustOnly_Good
dart pub get
cargo build --release --manifest-path rust/Cargo.toml --lib
dart run bin/calivene_example_deliberate_bad.dart DartOnly_Good
```

The [Rust executable](rust/src/main.rs) prints `This is good code`. The [Dart driver](bin/calivene_example_deliberate_bad.dart) calls `RustLib.init()` before selecting a case, so even `DartOnly_Good` needs the [shared library](rust/Cargo.toml). It prints `I am good Dart code` after initialization.

There is a root [build.dart](build.dart) but no `hook/build.dart`. Build the library explicitly. The [desktop loader](../../dart/lib/src/loader/_io.dart) tries a packaged `calivene_example_deliberate_bad` library, then `rust/target/release/` relative to the current directory. `CALIVENE_DART_LOAD_EXTERNAL_LIBRARY_NATIVE_LIB_DIR` can select another directory first.

## Run the sanitizer checks

Use the [CI setup](../../.github/workflows/ci.yaml) on x86-64 Linux with Rust nightly, `rust-src`, LLVM’s symbolizer and access to the [instrumented Dart SDK](../../tools/dev/lib/src/misc/dart_sanitizer_tester/dart_sdk.dart). The runner downloads and verifies the SDK by default. From the **repository root** in Bash, select a sanitizer.

```bash
bash ./calivene_dev test-dart-sanitizer --package examples/deliberate_bad --sanitizer asan
```

The [runner](../../tools/dev/lib/src/misc/dart_sanitizer_tester/runner.dart) checks exit status and diagnostics for Rust-only, Dart-only and Dart-to-Rust cases. It builds for `x86_64-unknown-linux-gnu`, copies `libcalivene_example_deliberate_bad.so` into `rust/target/release/` and sets the loader override. Rebuild the ordinary library before returning to unsanitized runs.

| Option | What the runner checks |
| --- | --- |
| `asan` | Use after free and stack buffer overflow. The runner currently expects `DartCallRust_StackBufferOverflow` to exit successfully because ASan misses that case. |
| `msan` | Reads of uninitialized memory in Rust |
| `lsan` | Memory leaks |
| `tsan` | Data races in Rust |

## Update the bridge

The [Rust API](rust/src/api/simple.rs) supplies the `DartCallRust_*` cases. After changing its signatures, run `dart pub get` and `cargo run --manifest-path ../../Cargo.toml --locked --no-default-features --features codegen --bin calivene_codegen -- generate` from this example with `cargo-expand` available. [calivene.yaml](calivene.yaml) drives generation of [Dart bindings](lib/src/rust) and [Rust glue](rust/src/calivene_generated.rs). Rebuild the library before running the Dart driver again.
