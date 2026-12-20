# Calivene

![Calivene](website/static/calivene-mark.svg)

[English](README.md)

Calivene 为 Rust API 生成 Dart 绑定。工作区包含绑定生成器、Rust 和 Dart 运行时、Flutter 构建集成，以及用于应用数据契约的可移植 Rust 库。

## 从源码构建

工作区采用 Rust Edition 2024，最低版本为 Rust 1.88。生成绑定需要 `cargo-expand`。Flutter SDK 须支持应用的目标平台，Dart 运行时要求 Dart 3.9.2 或更高版本。

```sh
cargo +1.88.0 check --workspace --locked
cargo +1.88.0 install --path frb_codegen --locked
```

生成器模板依赖 CargoKit 文件。从 Git 检出源码时须初始化仓库声明的子模块。

在 `frb_example` 下执行 `flutter_rust_bridge_codegen create my_app --local` 可创建使用本仓库运行时的新项目。

## HarmonyOS

使用支持 OHOS 的 Flutter SDK、DevEco Studio 和 OpenHarmony 原生 SDK。将 `OHOS_SDK_HOME` 指向包含 `llvm` 和 `sysroot` 的原生 SDK 目录。CargoKit 将 `arm64-v8a` 和 `x86_64` 映射到相应的 Rust OHOS 目标，并将生成的 `.so` 放入 HAP 打包目录。

```sh
rustup target add aarch64-unknown-linux-ohos x86_64-unknown-linux-ohos
cd frb_example/flutter_via_create
flutter pub get
flutter build hap --target-platform ohos-arm64 --no-codesign
```

安装到设备时需使用本地签名的 HAP。当前工作区通过 CargoKit 集成 OHOS。Native Assets 构建钩子覆盖其上游工具支持的平台。[HarmonyOS 配置](website/docs/guides/miscellaneous/harmony-os.md) · [设备验证流程](tools/manual_tests/ohos-device-smoke.md)

## 运行时与数据契约

| 组件 | 职责 |
| --- | --- |
| `frb_codegen` | 解析 Rust API 并生成 Dart 与 Rust 绑定。通过 NextJson 解码生成配置和 `pubspec`。 |
| `frb_rust` 与 `frb_dart` | 负责 FFI 边界、任务执行、流和平台传输。 |
| `calivene_core` | 提供 Tzcraft 日历类型、NextJson 数据契约、带解码限额的 RustBinary 编解码器，可用于 `no_std` 环境。 |

Rust 构建工具和运行时沿用 `flutter_rust_bridge` 包标识。时间类型使用 `flutter_rust_bridge::tzcraft::{Ticks, Date, CivilDateTime, Duration}`，JSON 值使用 `flutter_rust_bridge::nextjson::Value`。将 Chrono 或 Serde JSON 类型换成上述类型后，请重新生成绑定。Dart 返回的时间戳采用 UTC，可通过 `toLocal()` 转换为本地时间。主机端仍在生成器诊断和 Cargo 工具依赖中使用 Serde。

`flutter_rust_bridge::wire::BinaryCodec` 支持将结构化负载编码到调用方提供的切片，并允许借用输入数据。解码限额涵盖字节数、集合长度、嵌套深度、值数量和解码工作量。异步 SSE 字节列表共享消息缓冲区。同步列表在 Rust 释放 FFI 缓冲区前完成必要的复制。多字节列表在起始地址未对齐时也会复制。

## 验证

```sh
cargo +1.88.0 test --workspace --all-features --lib --locked
rustup target add --toolchain 1.88.0 thumbv6m-none-eabi
cargo +1.88.0 check --locked -p calivene_core --target thumbv6m-none-eabi
cd frb_dart
dart pub get
dart test
```

Calivene 源自 flutter_rust_bridge，依据 MIT 许可证分发。[许可证](LICENSE) · [上游项目](https://github.com/fzyzcjy/flutter_rust_bridge)
