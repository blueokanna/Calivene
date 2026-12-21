# 使用 CargoKit 构建 Calivene 原生库

[English](README.md)

从使用插件的 Flutter 应用启动构建。[Gradle 插件](gradle/plugin.gradle)、[CocoaPods 脚本](build_pod.sh)和 [CMake 模块](cmake/cargokit.cmake)将目标平台与构建模式传给 [Dart 构建工具](build_tool/README.zh-CN.md)。Cargo 在 Flutter 构建过程中编译 Rust 包。

## 核对原生库

使用 CMake 时，`apply_cargokit` 中的清单目录相对于调用它的 `CMakeLists.txt` 解析。库名应与 Rust 的 `cdylib` 产物一致，可以与 Flutter 插件名不同。

构建 HarmonyOS 应用时，将 `OHOS_SDK_HOME` 指向包含 `llvm` 和 `sysroot` 的原生 SDK 目录，使用支持 OHOS 的 Flutter SDK 构建发布版 HAP。按目标 ABI 检查 `libs/arm64-v8a/` 或 `libs/x86_64/` 下是否包含对应的 Rust 共享库。

## 来源与许可

Calivene 基于 Matej Knopp 开发的 [CargoKit](https://github.com/irondash/cargokit) 进行适配。再分发这些文件时请保留[许可声明](LICENSE)。
