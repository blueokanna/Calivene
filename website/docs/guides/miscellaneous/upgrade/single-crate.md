# Migrate to the single Rust crate

Calivene's production Rust package is `calivene`, defined by the repository's root `Cargo.toml`. The `runtime` and `codegen` directories hold source and assets. Sample applications and test fixtures retain their own manifests.

## Update Cargo dependencies

- For an ordinary Dart–Rust bridge, depend on `calivene`. Its defaults enable `runtime` and the existing default runtime features.
- If your bridge already uses `default-features = false`, add `runtime` to its feature list and keep any other features your project enables.
- For portable data code, replace `calivene_core` with `calivene` and set `default-features = false`. Use `calivene::tzcraft` and `calivene::wire::TimeUnit` with `core`. Add `features = ["wire-codecs"]` to use the payload codecs and the NextJson re-export with `alloc`.
- Replace the `calivene_codegen` build dependency with `calivene` and enable `codegen`. Import the API from `calivene::codegen` and logging helpers from `calivene::utils::logs`.
- Remove the old procedural macro dependency and its attribute imports when you migrate the annotations. Update any local Rust dependency paths to point to the checkout root.

For example, this manifest enables a minimal bridge at runtime and uses the generator during the build.

```toml
[dependencies]
calivene = { version = "1", default-features = false, features = ["runtime"] }

[build-dependencies]
calivene = { version = "1", default-features = false, features = ["codegen"] }
```

## Install the generator

The executable is still named `calivene_codegen`. To install the release from crates.io, run the following command.

```sh
cargo install calivene --locked --no-default-features --features codegen --bin calivene_codegen
```

To install from a local checkout, run this command from the repository root.

```sh
cargo install --path . --locked --no-default-features --features codegen --bin calivene_codegen
```

## Update Dart dependencies

The `calivene` Dart package includes the runtime and the Native Assets build hook. It requires Dart 3.10.0 or later. If your project depends on `calivene_hooks`, remove that dependency and import `package:calivene/native_assets.dart` from `hook/build.dart`. In local checkouts, point Dart path dependencies for `calivene` to `dart/`. CargoKit builds require Dart 3.11 or later on the build host.

Regenerate both the Rust and Dart bindings with the matching `calivene_codegen` executable. Update application imports, Rust module declarations, configured output paths, and any Native Assets paths that refer to the earlier output names. Current defaults use `calivene_generated.*`. Rebuild the native libraries and Rust WebAssembly bundle together with the Dart application because exported bridge symbols changed. Once the new application builds, remove the earlier generated files and libraries from the build inputs.

## Migrate annotations

Replace the previous bridge attributes on each item, field, or parameter with `#[cfg_attr(calivene_expand, allow(reason = "calivene: ..."))]`. Put the former arguments after `calivene:` and use a raw string when the arguments contain quotes. For a bare marker, use `allow(reason = "calivene:")` inside the same `cfg_attr`. A field or parameter can carry its own metadata without an enclosing annotation.

```rust
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn greet(
    #[cfg_attr(calivene_expand, allow(reason = r#"calivene: default = "world""#))]
    name: String,
) -> String {
    format!("Hello, {name}!")
}
```

Declare `calivene_expand` as an expected configuration in the Cargo manifest of each crate that contains the attributes. Calivene sets this cfg when it expands Rust for binding generation.

```toml
[lints.rust]
unexpected_cfgs = { level = "warn", check-cfg = ['cfg(calivene_expand)'] }
```

Add `#[cfg(calivene_expand)]` as well as the `calivene: external` annotation to metadata-only external declarations. The cfg excludes these declarations from normal Rust builds. For a type marked with `calivene: ui_state`, add the `base_state` field of type `crate::calivene_generated::BaseRustState`, initialize it in constructors, and provide a public `set_base_state` method. The previous macro supplied the field and setter. [External methods](../../third-party/manual/external-methods.md) · [Rust UI utilities](../../misc-features/rust-ui-utilities.md)

Run `calivene_codegen generate` in the directory containing `calivene.yaml` and rebuild the application. Keep the generator and both the Rust and Dart runtimes on the same Calivene release.

## Verify the Calivene checkout

Use these commands from the repository root. Install `cbindgen` for tests that exercise C header generation.

```sh
cargo test --workspace --all-features --lib --locked
rustup target add --toolchain 1.89.0 thumbv6m-none-eabi
cargo +1.89.0 check --locked --no-default-features --features wire-codecs --target thumbv6m-none-eabi
```
