# Native assets

Native Assets are the Dart/Flutter build hooks mechanism for building and bundling native code assets.
In calivene, this is a compilation backend: it controls how the Rust library is built and packaged.
It does not replace the core bridge code generator.

:::info
The calivene Native Assets backend is available through `--integration-backend native-assets`.
Install the generator as shown in the [quickstart](../../quickstart.md). The `calivene` Dart package requires Dart 3.10.0 or later. Use a Flutter/Dart SDK that supports build hooks and code assets and meets your project’s SDK constraint.
:::

## Usage

Generate a project with:

```bash
calivene_codegen create my_app --integration-backend native-assets
```

Or integrate into an existing project with:

```bash
calivene_codegen integrate --integration-backend native-assets
```

The generated `hook/build.dart` imports `package:calivene/native_assets.dart` and uses `CaliveneNativeAssetsBuilder` from the `calivene` Dart package. The builder compiles the Rust crate with Cargo and registers the result as a Dart/Flutter code asset. On platforms supported by [`native_toolchain_rust`](https://pub.dev/packages/native_toolchain_rust), it delegates compilation to that toolchain.

If the project already has `hook/build.dart`, `integrate` preserves it and prints a warning. Add `CaliveneNativeAssetsBuilder` to the existing hook using the generated hook from a new Native Assets project as a reference. To migrate a hook that already uses `calivene_hooks`, replace its import with `package:calivene/native_assets.dart` and remove `calivene_hooks` from `pubspec.yaml`. Keep the `calivene` dependency.

For existing projects that already use Cargokit, see [Migrate from Cargokit to Native Assets](migrate-cargokit-to-native-assets).

## Rust crate requirements

The Rust crate must be buildable by Cargo for the requested target platform.
For `native_toolchain_rust`, the crate needs a library target that can produce both static and dynamic artifacts:

```text
[lib]
crate-type = ["staticlib", "cdylib"]
```

The crate also needs a `rust-toolchain.toml` that pins a concrete Rust toolchain and lists the supported targets.
Do not rely on a floating `stable`, `beta`, or `nightly` channel for reproducible build hooks.
