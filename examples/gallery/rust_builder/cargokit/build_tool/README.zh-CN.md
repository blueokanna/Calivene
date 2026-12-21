# Calivene 的 CargoKit 构建工具

[English](README.md)

Flutter 构建期间，CargoKit 调用此 Dart 工具定位 Rust 包，根据平台与 ABI 选择编译目标，运行 Cargo，并将原生库放入打包目录。请从包含应用或插件的 Flutter 工程启动构建。

构建机需要 Dart 3.11 或更高版本。请保留工具随附的 `calivene_config` 目录。其内置的 NextJson WebAssembly 模块读取 `Cargo.toml`、`cargokit.yaml` 和 `cargokit_options.yaml`，每份 UTF-8 文档上限为 4 MiB，Wasm 线性内存上限为 64 MiB。选择预编译库无需安装 Rust 或 Node.js。在本地编译原生库需要 Rust 工具链。

启动脚本将编译后的 Dart 程序缓存在 `CARGOKIT_TOOL_TEMP_DIR` 下。每次启动都会检查 SDK 和工具文件，重新读取项目配置。如果 SDK 无法编译原生可执行文件，启动脚本会改用 Dart 内核快照。

构建 HarmonyOS 应用前，需配置 OpenHarmony 原生 SDK 并安装所选架构的 Rust 目标。`arm64-v8a` 对应 `aarch64-unknown-linux-ohos`，`x86_64` 对应 `x86_64-unknown-linux-ohos`。构建完成后，检查 HAP 内相应 ABI 目录是否包含 Rust 共享库。

[Calivene 平台指南](https://github.com/blueokanna/Calivene/blob/main/website/docs/guides/miscellaneous/harmony-os.md)
