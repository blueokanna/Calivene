# Calivene Native Assets hooks

`calivene_hooks` runs Cargo from a Dart Native Assets build hook and registers the resulting native library with the application. It requires Dart 3.10 or later.

On HarmonyOS, the hook selects `aarch64-unknown-linux-ohos` or `x86_64-unknown-linux-ohos` and registers the resulting shared library for bundling. It recognizes both the OHOS target and the Linux alias sent by compatible OHOS Flutter SDKs with an OpenHarmony compiler. Other platforms use `native_toolchain_rust`.

Pin an exact compiler version in `rust-toolchain.toml` in the Rust crate directory. Flutter's hook runner may filter environment variables before invoking the hook, so a shell-level toolchain selection can differ from the hook's selection.

[Calivene documentation](../README.md) · [简体中文](README.zh-CN.md)
