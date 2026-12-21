# Calivene integration templates

[简体中文](README.zh-CN.md) · [Runnable examples](../../../frb_example/README.md)

`calivene_codegen create` asks Flutter to scaffold a project and then calls the [integrator](../../src/library/integration/integrator/mod.rs). `calivene_codegen integrate` starts with an existing project. The generator embeds these directories at compile time. Rebuild the CLI after editing a template.

## Choose the source files

The [overlay code](../../src/library/integration/integrator/overlay.rs) first applies [shared/shared](shared/shared/), including the Rust crate, `calivene.yaml` and bindings. It then adds either the [app](shared/app/) or the [package and example](shared/plugin/) files, followed by the selected backend.

| Template | CargoKit (default) | Native Assets |
| --- | --- | --- |
| `app` | [Local Rust build plugin](cargokit/app/rust_builder/README.md) with platform build scripts | [Shared build hook](native_assets/shared/hook/build.dart) and Rust toolchain file |
| `plugin` | [Platform scripts](cargokit/plugin/) in the package itself | The same hook and toolchain plus the [package README](native_assets/plugin/README.md) |

The [Flutter command builder](../../src/library/commands/flutter.rs) selects `plugin_ffi` for CargoKit plugins and `package_ffi` for Native Assets packages. The latter rejects `--platforms` during creation. The `cargokit` directories **inside** the builder and plugin are third-party dependencies.

`REPLACE_ME_DART_PACKAGE_NAME`, `REPLACE_ME_RUST_CRATE_NAME` and `REPLACE_ME_RUST_CRATE_DIR` are substituted in paths and file contents. The crate directory defaults to `rust`. Preserve these placeholders when documenting generated projects. Keep links in copied READMEs relative to their destination.

## Check an overlay

From the repository root, use Rust 1.88 or later and Cargo to run the test for all four template and backend combinations.

```sh
cargo test --workspace --all-features --lib --locked execute_overlay_templates_selects_each_backend_template_directory
```

To inspect a complete generated package, use a Flutter SDK with `package_ffi` support, rustup and your native platform tools. Start at the repository root with an unused `frb_example/sample_package` path.

```sh
cargo install --path . --locked --no-default-features --features codegen --bin calivene_codegen
cd frb_example
calivene_codegen create sample_package --local --template plugin --integration-backend native-assets
cd sample_package/example
flutter pub get
flutter test integration_test/simple_test.dart -d windows
```

Replace `windows` with a native device ID from `flutter devices`. The test expects `Hello, Tom!`. `--local` relies on the example’s position in the checkout and the default crate directory. For a package you already maintain, review changes on a clean working tree before using `integrate`. The overlay normally skips existing files but can comment out and replace the app or package entry point. Use `generate` to refresh bindings after an API change.
