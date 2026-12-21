# Calivene

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="website/misc/logo_dark.png" />
  <img src="website/misc/logo.png" alt="Calivene" width="560" />
</picture>

[English](README.md)

Calivene 1.0.0 为 Rust 库生成 Dart 绑定，支持同步调用、异步任务、流和跨语言类型转换。Flutter 应用可通过 CargoKit 或 Native Assets 打包 Rust 原生库。

## 从源码构建

根目录的 `calivene` crate 采用 Rust Edition 2024，最低版本为 Rust 1.88。`calivene` Dart 包包含运行时和 Native Assets 构建钩子，要求 Dart 3.10.0 或更高版本。生成绑定需要 `cargo-expand`。启用 `full_dep: true` 的项目还需要 `cbindgen` 命令和可供 Dart `ffigen` 使用的 Clang 环境。

CargoKit 要求构建机使用 Dart 3.11 或更高版本。生成器通过 NextJson 解析 JSON、YAML 和 TOML。CargoKit 随附 [NextJson WebAssembly 模块](tools/README.zh-CN.md#配置编解码)，无需安装 Rust 或 Node.js 即可读取配置并选择预编译库。从源码构建原生库仍需 Rust 工具链。

```sh
cargo install --path . --locked --no-default-features --features codegen --bin calivene_codegen
calivene_codegen --version
```

在 `examples` 目录执行 `calivene_codegen create my_app --local`，可创建依赖当前检出源码的应用。生成的应用及其集成后端可能需要更新版本的 Dart SDK。`calivene_codegen generate` 读取 `calivene.yaml` 并生成 Rust 与 Dart 绑定。

旧版 Rust 依赖和 `#[frb(...)]` 标记的迁移步骤见[单一 Rust crate 迁移指南（英文）](website/docs/guides/miscellaneous/upgrade/single-crate.md)。

## HarmonyOS

使用支持 OHOS 的 Flutter SDK、DevEco Studio 和 OpenHarmony 原生 SDK。将 `OHOS_SDK_HOME` 指向包含 `llvm` 和 `sysroot` 的原生 SDK 目录。CargoKit 将 `arm64-v8a` 和 `x86_64` 映射到相应的 Rust OHOS 目标，并将生成的 `.so` 放入 HAP 打包目录。

```sh
export RUSTUP_TOOLCHAIN=1.88.0
rustup target add aarch64-unknown-linux-ohos x86_64-unknown-linux-ohos
cd examples/flutter_via_create
flutter pub get
flutter build hap --release --target-platform ohos-arm64 --no-codesign --target ohos/ohos_device_smoke_main.dart
```

x86-64 构建使用 `ohos-x64`。每种架构应使用干净的构建目录，并分别保存 HAP。使用 Native Assets 时，Flutter SDK 需要向构建钩子提供 OHOS 目标信息。钩子负责为相应架构构建并注册 Rust 共享库。

CargoKit 与 Native Assets 均已在 Flutter `3.41.9+ohos-1.0.4` 上生成 ARM64 和 x86-64 未签名发布版 HAP。每个 HAP 的目标 ABI 均已通过 Rust 1.88.0 机器码比对。设备部署需要签名，以及 `hdc` 能识别的设备。[HarmonyOS 配置](website/docs/guides/miscellaneous/harmony-os.md) · [设备验证流程](tools/manual_tests/ohos-device-smoke.md)

已验证的 Native Assets 配置使用 `code_assets` 1.2.1、`hooks` 2.0.2 和 `native_toolchain_rust` 1.0.4+0，兼容 OHOS Flutter SDK 固定使用的 `meta` 1.17.0。每个 Native Assets HAP 包含目标 ABI 的 Rust 库。两个 CargoKit HAP 均额外包含另一 ABI 的 Rust 库。

[Rust UI 计数器](examples/rust_ui_counter/README.zh-CN.md)也已通过 ARM64 未签名发布版 HAP 核验。其集成测试覆盖状态更新和句柄释放。打包验证无法确认真机上的运行表现。

## WebAssembly

Dart 可编译为 JavaScript 或 WebAssembly。两种模式都通过支持多线程的 WebAssembly 模块运行 Rust 代码。安装 `wasm-pack`，为 Rust nightly 安装 `rust-src` 和 `wasm32-unknown-unknown` 目标，使用 `CALIVENE_WASM_TOOLCHAIN` 选择编译器。部署时需启用跨源隔离，允许浏览器共享 WebAssembly 内存。

[最小浏览器测试](examples/dart_minimal/README.zh-CN.md#浏览器测试)覆盖初始化和 Rust 调用。[完整 FFI](examples/pure_dart/README.zh-CN.md) 和 [PDE](examples/pure_dart_pde/README.zh-CN.md) 两套测试均覆盖时间与 JSON 转换。

## 运行时与数据契约

| 组件 | 职责 |
| --- | --- |
| `calivene` Rust crate | 默认启用 `runtime`，提供 FFI、任务执行、流和平台传输。启用 `codegen` 后可使用 `calivene::codegen` 和 `calivene_codegen` 命令。 |
| [`calivene::wire`](runtime/WIRE.zh-CN.md) | 提供可用于 `no_std` 与 `alloc` 环境的 Tzcraft 时间转换以及带限额的 NextJson 和 RustBinary 编解码器。关闭默认 feature 后仍可使用。 |
| [`calivene` Dart 包](dart/README.zh-CN.md) | 为生成的绑定提供 Dart 运行时，并通过 `package:calivene/native_assets.dart` 提供 Native Assets 构建钩子。 |

时间类型使用 `calivene::tzcraft::{Ticks, Date, CivilDateTime, Duration}`，JSON 值使用 `calivene::nextjson::Value`。更新包名和 Rust 签名后重新生成绑定。Dart 的时间戳使用 UTC，在展示时可调用 `toLocal()`。

Calivene 的 Cargo 工作区已移除 Chrono 和 Serde 依赖。可选的 C 头文件生成流程通过独立的 cbindgen 命令运行。

`calivene::wire::BinaryCodec` 向调用方提供的缓冲区编码，并支持借用式解码。限额涵盖字节数、集合长度、嵌套深度、值数量和解码工作量。`JsonCodec` 限制 JSON 字节数和解码深度。Dart 异步 SSE 字节列表与对齐的类型化列表可共享消息缓冲区。同步结果在 Rust 释放 FFI 缓冲区前复制列表。未对齐的数据按照 Dart 类型化数据 API 的要求复制。SSE 可一次性将已有字节存储的 64 位整数列表复制到发送缓冲区。

在 Windows 上使用 Dart 3.14.2 AOT 和 Rust 1.88.0 测量同步 SSE 往返。每次样本包含 128 个有符号列表和 128 个无符号列表，每个列表为 1 MiB。耗时中位数从 4.12 秒降至 0.90 秒，进程峰值 RSS 的中位数从 54.0 MiB 降至 50.5 MiB。每种实现运行三个进程，每个进程计时七次。

## 结构化诊断

在已配置的项目目录中运行 `calivene_codegen generate --dump mir,generator-spec --dump-format rustbinary`，即可导出二进制诊断文件。也可在 `calivene.yaml` 中设置 `dump: [mir, generator_spec]` 和 `dump_format: rustbinary`。结构化诊断默认为 JSON，源码产物使用纯文本。诊断文件可能包含源码和本机路径。

可移植数据 API 依赖 `core` 和 `alloc`。生成器需要宿主机文件系统和子进程，Rust 运行时依赖 `std` 调度任务并接入平台。原生时间戳与 SSE 使用微秒，Web 的 CST 和 DCO 使用毫秒。[时间转换](website/docs/guides/types/translatable/detailed/tzcraft.md) · [JSON 值](website/docs/guides/types/translatable/detailed/nextjson.md)

## 验证

```sh
cargo +1.88.0 install cbindgen --version 0.29.4 --locked
cargo test --workspace --all-features --lib --locked
rustup target add --toolchain 1.88.0 thumbv6m-none-eabi
cargo +1.88.0 check --locked --no-default-features --target thumbv6m-none-eabi
cd dart
dart pub get
dart test
```

Calivene 依据 Apache-2.0 许可证分发。仓库保留上游代码的许可证声明。[Apache-2.0 许可证](LICENSE)
