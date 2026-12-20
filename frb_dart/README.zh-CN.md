# Calivene Dart 运行时

[English](README.md)

`calivene` 为 `calivene_codegen` 生成的绑定提供 Dart 运行时。应用需导入生成的 API，并在首次调用前初始化入口类。Rust 运行时、Dart 运行时与生成器应使用同一版本。

运行时要求 Dart 3.9.2 或更高版本。HarmonyOS 应用可通过 CargoKit 或 Native Assets 打包 ARM64 与 x86-64 Rust 共享库。CargoKit 要求构建机使用 Dart 3.11 或更高版本。Native Assets 构建钩子要求 Dart 3.10 或更高版本，并依赖 Flutter SDK 提供 OHOS 目标信息。

[源码构建与验证](../README.zh-CN.md) · [HarmonyOS 配置](../website/docs/guides/miscellaneous/harmony-os.md)
