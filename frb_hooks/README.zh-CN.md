# Calivene Native Assets 构建钩子

[English](README.md)

`calivene_hooks` 在 Dart Native Assets 构建阶段运行 Cargo，并将生成的原生库注册为应用资源。最低要求为 Dart 3.10。

在 HarmonyOS 上，钩子根据目标架构选择 `aarch64-unknown-linux-ohos` 或 `x86_64-unknown-linux-ohos`。钩子支持显式 OHOS 目标，也能识别兼容版 Flutter SDK 同时传入的 Linux 目标和 OpenHarmony 编译器。其他平台使用 `native_toolchain_rust`。

在 Rust 包目录的 `rust-toolchain.toml` 中指定编译器版本。Flutter 可能会过滤传给钩子的环境变量，终端中选用的工具链与构建时的工具链可能不同。

[Calivene 文档](../README.zh-CN.md) · [HarmonyOS 配置](../website/docs/guides/miscellaneous/harmony-os.md)
