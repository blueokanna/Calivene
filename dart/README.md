# Calivene for Dart

`calivene` provides the Dart runtime for bindings emitted by `calivene_codegen`. Applications initialize the generated entry point and import the generated API. Keep the Rust runtime, Dart runtime, and generator on the same Calivene release.

The package requires Dart 3.10.0 or later. CargoKit builds require Dart 3.11 or later on the build host.

## Native Assets

Import `package:calivene/native_assets.dart` in `hook/build.dart`. `CaliveneNativeAssetsBuilder` runs Cargo and registers the resulting library as a code asset. Set `cratePath` to your Rust crate directory and pin an exact Rust version in that directory’s `rust-toolchain.toml` so Flutter’s hook runner uses the intended compiler. [Native Assets setup](../website/docs/manual/integrate/03-native-assets.md)

On HarmonyOS, CargoKit and Native Assets both support ARM64 (`aarch64-unknown-linux-ohos`) and x86-64 (`x86_64-unknown-linux-ohos`). Native Assets requires a compatible Flutter SDK. The hook recognizes explicit OHOS targets and Linux targets paired with an OpenHarmony compiler. Other platforms use `native_toolchain_rust`.

[Source build and verification](../README.md) · [简体中文](README.zh-CN.md) · [HarmonyOS integration](../website/docs/guides/miscellaneous/harmony-os.md)
