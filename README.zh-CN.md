# Calivene

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="website/misc/logo_dark.png" />
  <img src="website/misc/logo.png" alt="Calivene" width="560" />
</picture>

[English](README.md)

Calivene 为 Dart 和 Flutter 应用使用的 Rust 库生成 Dart 绑定。生成的 API 支持同步调用、异步调用、流以及 Dart 与 Rust 之间的类型转换。原生构建使用 FFI，浏览器构建以多线程 WebAssembly 模块加载 Rust 代码。

## 快速入门

安装 Git、Rust 1.88 或更高版本，以及自带 Dart 3.11 或更高版本的 Flutter。配置一个 Flutter 原生目标，并用 `flutter doctor` 和 `flutter devices` 检查环境。Rust crate 和 Dart 包都叫 `calivene`，创建项目、生成绑定的命令行工具叫 `calivene_codegen`。

从源码安装命令行工具，再创建使用 CargoKit 的 Flutter 应用。

```sh
git clone https://github.com/blueokanna/Calivene.git
cd Calivene
rustup component add rustfmt
cargo install --path . --locked --no-default-features --features codegen --bin calivene_codegen
calivene_codegen --version

cd examples
calivene_codegen create my_app --local --skip-fvm-install
cd my_app
flutter run
```

`--local` 让应用依赖当前检出的 Rust 和 Dart 源码。按此方式创建的应用应直接放在 `Calivene/examples/` 下。`--skip-fvm-install` 跳过通过 FVM 安装 SDK 的步骤。Flutter 提示选择设备时，选择一个原生目标。在 Windows 上也可以运行 `flutter run -d windows`。应用会调用 Rust 并显示 `Hello, Tom!`。

在 Windows 上，可从应用根目录运行 `flutter test integration_test/simple_test.dart -d windows`，验证生成的应用。

<details>
<summary>修改 Rust 问候语并重新构建</summary>

先停止应用。在 `rust/src/api/simple.rs` 中，把 `Hello, {name}!` 改成 `Hi, {name}!`，然后在应用根目录执行以下命令。

```sh
calivene_codegen generate --skip-fvm-install
flutter run
```

应用会显示 `Hi, Tom!`。重新测试时，同步修改 `integration_test/simple_test.dart` 中的预期问候语。在 `lib/main.dart` 中调用 Rust 前，先执行 `RustLib.init()`。新增或修改公开 Rust API 后，在包含 `calivene.yaml` 的目录重新运行 `generate`，更新两侧绑定。代码生成使用 `cargo-expand`，缺少时可以自动安装。启用 `full_dep: true` 的项目还需要 `cbindgen` 和支持 `ffigen` 的 Clang。

</details>

为 `create` 添加 `--integration-backend native-assets` 可选择 Native Assets。对于直接放在 `Calivene/examples/` 下的现有 Flutter 应用，可在应用根目录运行 `calivene_codegen integrate --local --skip-fvm-install`。[快速入门指南](website/docs/quickstart.md)

## 项目组成

| 包 | 职责 | 最低 SDK 要求 |
| --- | --- | --- |
| [`calivene` Rust crate](Cargo.toml) | 唯一的生产 Rust crate。默认启用的功能包含 `runtime`，提供 FFI、任务执行、流和平台传输。启用 `codegen` 可使用 `calivene::codegen` API 和 `calivene_codegen` 命令行工具。 | Rust 1.88，Edition 2024 |
| [`calivene` Dart 包](dart/README.zh-CN.md) | 为生成的 Dart 绑定提供运行时，并通过 `package:calivene/native_assets.dart` 提供 Native Assets 构建器。 | Dart 3.10 |

生成器和两个运行时应使用同一 Calivene 版本。[示例](examples/README.zh-CN.md)是独立项目，通过本地路径依赖当前检出的源码。

从旧版桥接符号和文件名迁移时，需要重新生成 Rust 和 Dart 两侧绑定，更新导入和输出路径，并随 Dart 应用重新构建原生库和 WebAssembly 模块。[迁移指南](website/docs/guides/miscellaneous/upgrade/single-crate.md)

## 原生集成

- **Dart VM** 通过生成的绑定加载 Rust 原生库。最小示例使用 Dart 构建钩子编译原生库，测试通过同一套绑定调用 Rust。[最小 Dart 示例](examples/dart_minimal/README.zh-CN.md)
- **Flutter 与 CargoKit** 通过平台构建脚本编译并打包 Rust 库。CargoKit 是默认后端，要求构建机使用 Dart 3.11 或更高版本。随附的 NextJson WebAssembly 模块读取构建配置并选择预编译库。从 Rust 源码构建需要 Cargo 和目标平台工具链。[CargoKit 指南](website/docs/manual/integrate/04-cargokit.md)
- **Flutter 与 Native Assets** 通过 `hook/build.dart` 调用 Cargo 编译 Rust crate，并将原生库注册为代码资产。Flutter SDK 须支持构建钩子和代码资产，并满足应用的 SDK 约束。在 Rust crate 的 `rust-toolchain.toml` 中固定工具链版本。[Native Assets 指南](website/docs/manual/integrate/03-native-assets.md)

### HarmonyOS / OpenHarmony

两种 Flutter 后端均支持 ARM64（`ohos-arm64`、`aarch64-unknown-linux-ohos`）和 x86-64（`ohos-x64`、`x86_64-unknown-linux-ohos`）。使用支持 OHOS 的 Flutter SDK、DevEco Studio 和 OpenHarmony 原生 SDK。将 `OHOS_SDK_HOME` 指向包含 `llvm` 和 `sysroot` 的 SDK 目录。使用 Native Assets 时，Flutter SDK 还须向构建钩子传递 OHOS 目标和编译器信息。[HarmonyOS 配置](website/docs/guides/miscellaneous/harmony-os.md)

从仓库根目录使用 CargoKit 示例构建未签名的 ARM64 发布版 HAP。构建 x86-64 时使用 `ohos-x64`。

```sh
rustup target add aarch64-unknown-linux-ohos x86_64-unknown-linux-ohos
cd examples/flutter_via_create
flutter pub get
flutter build hap --release --target-platform ohos-arm64 --no-codesign --target ohos/ohos_device_smoke_main.dart
```

配置指南记录了两种后端的未签名 HAP 打包验证结果。运行真机冒烟测试时，需要签署 HAP 并使用 `hdc` 能识别的设备。[真机冒烟测试](tools/manual_tests/ohos-device-smoke.md)

## 多线程 WebAssembly

Dart 可编译为 JavaScript 或 WebAssembly。两种模式都会加载多线程 Rust WebAssembly 模块。安装 `wasm-pack`，并安装带 `rust-src` 组件和 `wasm32-unknown-unknown` 目标的 Rust nightly 工具链。构建默认使用 `nightly`，可通过 `CALIVENE_WASM_TOOLCHAIN` 选择指定版本。

从仓库根目录构建 Rust Web 模块，再在 Chrome 中启动 Flutter 示例。为 `flutter run` 添加 `--wasm` 可将 Dart 编译为 WebAssembly。

```sh
cd examples/flutter_via_create
flutter pub get
calivene_codegen build-web
flutter run -d chrome --web-header=Cross-Origin-Opener-Policy=same-origin --web-header=Cross-Origin-Embedder-Policy=require-corp
```

部署时启用跨源隔离，使浏览器工作线程能够共享 WebAssembly 内存。[服务器响应头](website/docs/manual/miscellaneous/02-web-cross-origin.md) · [浏览器测试](examples/dart_minimal/README.zh-CN.md#浏览器测试)

## 数据契约

- **时间。** `calivene::tzcraft::{Ticks, Date, CivilDateTime}` 映射为 UTC 的 Dart `DateTime`。`Date` 对应 UTC 午夜，`Duration` 对应 Dart 的 `Duration`。以本地时间展示时可调用 `toLocal()`。原生编解码器及 SSE 使用微秒，Web 上的 CST 和 DCO 使用毫秒。[时间转换](website/docs/guides/types/translatable/detailed/tzcraft.md)
- **JSON。** `calivene::nextjson::Value` 映射为 Dart 的 `Object?`。桥接层传输 JSON 文本，数值受 Dart 的 JSON 数字表示范围和精度约束。[JSON 值](website/docs/guides/types/translatable/detailed/nextjson.md)
- **可移植编解码器。** 关闭默认功能后，`calivene::wire` 仍可在支持 `alloc` 的 `no_std` 目标上进行时间转换，并提供带限额的编解码器。`BinaryCodec` 支持由调用方提供缓冲区和借用式解码，可限制字节数、集合长度、嵌套深度、值数量和解码工作量。`JsonCodec` 限制文档大小和解码深度。[传输格式约定](runtime/WIRE.zh-CN.md)

在已配置的项目中运行 `calivene_codegen generate --dump mir,generator-spec --dump-format rustbinary` 可导出二进制诊断信息。结构化诊断默认为 JSON，源码产物使用纯文本。诊断文件可能包含源码和本机路径。

## 验证源码检出

从仓库根目录运行 Rust 库测试，并在裸机目标上检查可移植 API。第一条命令安装 CI 运行生成器测试时使用的 `cbindgen` 版本。

```sh
cargo install cbindgen --version 0.29.4 --locked
cargo test --workspace --all-features --lib --locked
rustup target add --toolchain 1.88.0 thumbv6m-none-eabi
cargo +1.88.0 check --locked --no-default-features --target thumbv6m-none-eabi
```

从仓库根目录开始，使用满足测试依赖版本约束的 Dart SDK 运行 Dart 运行时测试。

```sh
cd dart
dart pub get
dart test
```

从仓库根目录开始，使用 Dart 3.13 或更高的 3.x 版本和原生链接器进行端到端验证。示例会输出 `Call Rust and get: 100+200 = 300`。

```sh
cd examples/dart_minimal
dart pub get
dart run lib/main.dart
dart test test/minimal_test.dart
```

## 许可证

Calivene 依据 [Apache-2.0](LICENSE) 分发。继承的代码保留原有许可证声明，包括[生成器代码](codegen/LICENSE-MIT)和 [Dart 运行时代码](dart/LICENSE-MIT)的 MIT 声明、[Dart SDK 声明](runtime/src/dart_api/LICENSE)以及 [CargoKit 声明](codegen/assets/integration_template/cargokit/app/rust_builder/cargokit/LICENSE)。

## 致谢

Calivene 源自 [flutter_rust_bridge](https://github.com/fzyzcjy/flutter_rust_bridge)。感谢上游项目的维护者和贡献者。
