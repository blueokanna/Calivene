# Calivene native symbol prefix fixture

[简体中文](README.zh-CN.md)

This package supplies a second Calivene bridge inside one native library. Its [Rust crate](rust/Cargo.toml) builds an `rlib` that [pure_dart](../pure_dart/rust/Cargo.toml) and [pure_dart_pde](../pure_dart_pde/rust/Cargo.toml) link into their own `cdylib` on non-Wasm targets. It has no standalone application, shared library or test suite.

## Run the integration tests

Use the full checkout with Dart 3.10 or later in the 3.x series, Rust 1.88 or later, Cargo and a native linker. Start in this directory. Each host builds its own release library through its Dart hook. The tests import this package’s checked-in Dart bindings by relative path.

```sh
cd ../pure_dart
dart pub get
dart test test/native_symbol_prefix_test.dart
cd ../pure_dart_pde
dart pub get
dart test test/native_symbol_prefix_test.dart
```

The [pure_dart test](../pure_dart/test/native_symbol_prefix_test.dart) and [PDE test](../pure_dart_pde/test/native_symbol_prefix_test.dart) load the host library once and pass the **same** `ExternalLibrary` to both `RustLib.init` calls. They check distinct content hashes, asynchronous addition (`50`), synchronous addition (`90`), and a Dart callback (`123`), then exercise the host again.

The [desktop loader](../../dart/lib/src/loader/_io.dart) tries the packaged host library, then the host’s `rust/target/release/`. For a custom build, point `CALIVENE_DART_LOAD_EXTERNAL_LIBRARY_NATIVE_LIB_DIR` at the directory containing the **host** library. Calling this package’s `RustLib.init()` without the handle would look for a separate `calivene_example_native_symbol_prefix` library that the `rlib` build never produces.

## How the bridges coexist

[calivene.yaml](calivene.yaml) selects `crate::api` in `rust/`, disables web output and sets `native_symbol_prefix` to `example_2nd_pkg_`. The [Dart runtime](../../dart/lib/src/generalized_calivene_rust_binding/_io.dart) adds that prefix to four package-specific symbols. [link_bridge()](rust/src/lib.rs) keeps references to those exports so the linker retains them.

- `calivene_get_rust_content_hash` identifies the generated API.
- `calivene_pde_ffi_dispatcher_primary` and `calivene_pde_ffi_dispatcher_sync` dispatch calls.
- `calivene_dart_fn_deliver_output` delivers callback results.

For example, the second hash lookup uses `example_2nd_pkg_calivene_get_rust_content_hash`. Both hosts call `link_bridge()` during initialization, as shown in [pure_dart](../pure_dart/rust/src/api/customization.rs) and [pure_dart_pde](../pure_dart_pde/rust/src/api/customization.rs).

## Regenerate after an API or prefix change

With `cargo-expand` available, return to this directory and run the [local generator](../../Cargo.toml). The [package](pubspec.yaml) and both host suites need Dart 3.10.0 or later in the 3.x series because they use the local `calivene` runtime.

```sh
dart pub get
cargo run --manifest-path ../../Cargo.toml --locked --no-default-features --features codegen --bin calivene_codegen -- generate
```

Generate this [API](rust/src/api.rs) **before** either host if rebuilding bindings from scratch. Cargo expands each host with this crate as a dependency. Rebuild each host from its directory with `cargo build --release --manifest-path rust/Cargo.toml --features internal_feature_for_testing`, then rerun its test. If the prefix changes, update the explicit symbol lookup in the source [host test](../pure_dart/test/native_symbol_prefix_test.dart) and refresh the PDE copy.
