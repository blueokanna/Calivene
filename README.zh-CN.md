# Calivene

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="website/misc/logo_dark.png" />
  <img src="website/misc/logo.png" alt="Calivene" width="560" />
</picture>

[English](README.md)

Calivene 从 Rust API 生成类型化的 Dart 绑定，供 Dart 和 Flutter 应用使用。桥接层支持同步调用、Future 和流。原生应用通过 FFI 加载 Rust 库，浏览器则以多线程 WebAssembly 运行 Rust 代码。

## 快速入门

CargoKit 快速入门需要 Git、Rust 1.89 或更高版本，以及内置 Dart 3.11 或更高版本的 Flutter SDK。使用 `flutter doctor` 检查工具链，再用 `flutter devices` 查看原生设备。`calivene` Rust crate 提供 `calivene_codegen` 命令行工具。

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

在 `Calivene/examples/` 下直接创建应用，`--local` 会从当前检出解析 Rust 和 Dart 依赖。`--skip-fvm-install` 跳过通过 FVM 安装 SDK 的步骤。选择一个原生设备，或在 Windows 上执行 `flutter run -d windows`。应用会显示 Rust 返回的 `Hello, Tom!`。

在 Windows 上，可从应用根目录运行 `flutter test integration_test/simple_test.dart -d windows`，验证生成的应用。

<details>
<summary>修改 Rust 问候语并重新构建</summary>

先停止应用。在 `rust/src/api/simple.rs` 中，把 `Hello, {name}!` 改成 `Hi, {name}!`，然后在应用根目录执行以下命令。

```sh
calivene_codegen generate --skip-fvm-install
flutter run
```

应用会显示 `Hi, Tom!`。重新测试前，同步更新 `integration_test/simple_test.dart` 中的断言。首次调用 Rust 前须执行 `await RustLib.init()`。修改公开 Rust 函数签名后，在包含 `calivene.yaml` 的目录重新生成两侧绑定。生成器可按需安装 `cargo-expand`。启用 `full_dep: true` 的项目还需要 `cbindgen` 和供 `ffigen` 使用的 Clang。

</details>

为 `create` 添加 `--integration-backend native-assets` 可选择 Native Assets。对于直接放在 `Calivene/examples/` 下的现有 Flutter 应用，可在应用根目录运行 `calivene_codegen integrate --local --skip-fvm-install`。[快速入门指南](website/docs/quickstart.md)

## 项目组成

| 包 | 职责 | 最低 SDK 要求 |
| --- | --- | --- |
| [`calivene` Rust crate](Cargo.toml) | 唯一的生产 Rust crate。默认启用的功能包含 `runtime`，提供 FFI、任务执行、流和平台传输。启用 `codegen` 可使用 `calivene::codegen` API 和 `calivene_codegen` 命令行工具。 | Rust 1.89，Edition 2024 |
| [`calivene` Dart 包](dart/README.zh-CN.md) | 为生成的 Dart 绑定提供运行时，并通过 `package:calivene/native_assets.dart` 提供 Native Assets 构建器。 | Dart 3.10 |

生成器、Rust crate 和 Dart 运行时须使用同一 Calivene 版本。示例项目通过路径依赖直接使用当前检出的源码。[示例](examples/README.zh-CN.md)

升级到 **1.1.0** 时，请从当前源码重新构建 CLI，更新两端运行时依赖，在应用根目录执行 `calivene_codegen generate`，然后重新构建原生库或 WebAssembly 模块。新生成的 SSE 绑定批量读写固定宽度数值向量，元素计数和字节序保持不变。应用如需传输大量空记录或跨工作线程重排事件，请先核对[解码和流重排限制](runtime/WIRE.zh-CN.md)。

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

部署时使用同一次构建产出的 JavaScript 和 Rust WebAssembly 文件，并配置跨源隔离，让浏览器工作线程能够共享 WebAssembly 内存。同一 Rust 流的多个副本即使从不同 worker 发送消息，Dart 也会按序交付数据和结束信号。[服务器响应头](website/docs/manual/miscellaneous/02-web-cross-origin.md) · [浏览器测试](examples/dart_minimal/README.zh-CN.md#浏览器测试)

## 数据契约

- **时间。** Rust 接口使用 `calivene::tzcraft::{Ticks, CivilDateTime, Date, Duration}`。时刻映射为 UTC `DateTime`，民用日期时间按 UTC 解释，日期映射到 UTC 零时，时间间隔映射为 Dart `Duration`。SSE 和原生 CST/DCO 使用微秒，Web CST/DCO 使用毫秒。启用 `wall-clock` 后可通过 `calivene::wire::utc_now` 读取平台时钟。[时间约定](runtime/WIRE.zh-CN.md)
- **缓冲区所有权。** 同步 SSE 调用在释放原生内存前复制类型化列表。异步结果可以共享对齐的存储。当底层缓冲区至少为 64 KiB，且字段长度不超过其容量的十六分之一时，解码器会单独复制该字段，缩短大缓冲区的保留时间。[性能测量](runtime/WIRE.zh-CN.md)
- **JSON。** `calivene::nextjson::Value` 和显式限定路径的 `serde_json::Value` 映射为 Dart `Object?`。使用后者的应用需自行声明 `serde_json`。序列化后的 JSON 数值受 Dart 的 JSON 数字表示限制。[JSON 值](website/docs/guides/types/translatable/detailed/nextjson.md)
- **`no_std`。** 关闭默认功能后，`calivene::tzcraft` 和 `calivene::wire::TimeUnit` 无需全局分配器。启用 `wire-codecs` 可在具有 `alloc` 的目标上使用有界 JSON 和 RustBinary 编解码。FFI 运行时和生成器依赖 `std`，并启用这些载荷编解码器。[传输格式约定](runtime/WIRE.zh-CN.md)

在已配置的项目中运行 `calivene_codegen generate --dump mir,generator-spec --dump-format rustbinary` 可导出二进制诊断信息。结构化诊断默认为 JSON，源码产物使用纯文本。诊断文件可能包含源码和本机路径。

## 验证源码检出

从仓库根目录运行 Rust 库测试，在裸机目标上链接无需全局分配器的时间层，并编译载荷编解码器。生成器测试使用 cbindgen 0.29.4。

```sh
cargo install cbindgen --version 0.29.4 --locked
cargo test --workspace --all-features --lib --locked
rustup target add --toolchain 1.89.0 thumbv6m-none-eabi
cargo +1.89.0 build --locked --release --target thumbv6m-none-eabi --manifest-path tools/dev/integration_test/fixtures/no_std_time/Cargo.toml
cargo +1.89.0 check --locked --no-default-features --features wire-codecs --target thumbv6m-none-eabi
```

在发布到 crates.io 前，打包并用 Rust 1.89 编译归档中的源码。

```sh
cargo +1.89.0 package --locked --all-features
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
