# Calivene Dart 包

[English](README.md)

`calivene` 为 `calivene_codegen` 生成的绑定提供 Dart 运行时。应用需导入生成的 API，并在首次调用前初始化入口类。Rust 运行时、Dart 运行时与生成器应使用同一版本。

此包要求 Dart 3.10.0 或更高版本。CargoKit 要求构建机使用 Dart 3.11 或更高版本。

## 升级至 1.1.0

使用 Rust 1.89 或更高版本和 `calivene_codegen` 1.1.0 重新生成两端绑定，再构建 Rust 库。Rust 接口使用 `calivene::tzcraft` 时间类型。`Ticks` 映射为 UTC `DateTime`，有符号时间间隔映射为 Dart `Duration`。已有 `serde_json::Value` 接口仍映射为 `Object?`，依赖由应用提供。[迁移与精度](../runtime/WIRE.zh-CN.md)

异步 SSE 列表可以共享接收消息的存储。解码器会复制未对齐的字段。底层缓冲区至少为 64 KiB 时，长度不超过缓冲区容量十六分之一的字段也会单独复制。同步结果拥有独立存储。Web 流的重排缓冲区超过限制时，流会报告 `FormatException` 并关闭。[传输约定和资源限制](../runtime/WIRE.zh-CN.md)

## Native Assets

在 `hook/build.dart` 中导入 `package:calivene/native_assets.dart`。`CaliveneNativeAssetsBuilder` 调用 Cargo，并将生成的库注册为代码资源。将 `cratePath` 设为 Rust 包目录，并在该目录的 `rust-toolchain.toml` 中固定确切的 Rust 版本，以便 Flutter 的构建钩子使用指定的编译器。[Native Assets 配置](../website/docs/manual/integrate/03-native-assets.md)

在 HarmonyOS 上，CargoKit 与 Native Assets 都支持 ARM64（`aarch64-unknown-linux-ohos`）和 x86-64（`x86_64-unknown-linux-ohos`）。Native Assets 需要兼容的 Flutter SDK。钩子既能识别显式 OHOS 目标，也能识别搭配 OpenHarmony 编译器的 Linux 目标。其他平台使用 `native_toolchain_rust`。

[源码构建与验证](../README.zh-CN.md) · [HarmonyOS 配置](../website/docs/guides/miscellaneous/harmony-os.md)
