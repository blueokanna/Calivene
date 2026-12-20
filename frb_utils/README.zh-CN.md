# Calivene 开发工具

[English](README.md)

`calivene_utils` 提供仓库构建与测试所需的辅助功能，包括本地浏览器测试服务器。工具包要求 Dart 3.10 或更高版本。

## 浏览器测试

准备 `wasm-pack`、Chrome 和 Rust nightly，并为该工具链安装 `rust-src` 与 `wasm32-unknown-unknown` 目标。[Web 构建命令](../frb_dart/lib/src/cli/build_web/executor.dart) 优先使用 `--wasm-pack-rustup-toolchain`，其次读取 `CALIVENE_WASM_TOOLCHAIN`，默认使用 `nightly`。Web 编译器与 rustfmt 的版本分别配置。可将 `PUPPETEER_EXECUTABLE_PATH` 设为本机 Chrome 可执行文件的路径。

[最小浏览器测试](../frb_example/dart_minimal/README.zh-CN.md#浏览器测试) · [源码构建与验证](../README.zh-CN.md) · [HarmonyOS 配置](../website/docs/guides/miscellaneous/harmony-os.md)
