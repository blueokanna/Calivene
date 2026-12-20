# Calivene 的 CargoKit 构建工具

[English](README.md)

Flutter 构建期间，CargoKit 调用此 Dart 工具定位 Rust 包，根据平台与 ABI 选择编译目标，运行 Cargo，并将原生库放入打包目录。请从包含应用或插件的 Flutter 工程启动构建。

构建 HarmonyOS 应用前，需配置 OpenHarmony 原生 SDK 并安装所选架构的 Rust 目标。`arm64-v8a` 对应 `aarch64-unknown-linux-ohos`，`x86_64` 对应 `x86_64-unknown-linux-ohos`。构建完成后，检查 HAP 内相应 ABI 目录是否包含 Rust 共享库。

[Calivene 平台指南](https://github.com/blueokanna/Calivene/blob/main/website/docs/guides/miscellaneous/harmony-os.md)
