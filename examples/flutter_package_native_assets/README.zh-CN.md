# flutter_package_native_assets

[English](README.md)

此 Flutter 包通过 Calivene 提供 Rust 函数。在依赖此包的 Flutter 应用中导入 `package:flutter_package_native_assets/flutter_package_native_assets.dart`。首次使用前执行一次 `await RustLib.init()`，随后同步调用 `greet(name: 'Tom')` 即可得到 `Hello, Tom!`。

## 运行示例

使用支持 Native Assets 且满足包和示例应用版本要求的 Flutter SDK，并安装 rustup 和目标平台的原生构建工具。`rust/rust-toolchain.toml` 指定了 Rust 1.88.0。从包根目录开始执行，将 `windows` 换成原生设备 ID。退出应用后再运行测试。

```sh
flutter pub get
cd example
flutter pub get
flutter devices
flutter run -d windows
flutter test integration_test/simple_test.dart -d windows
```

示例通过路径依赖引用上一级目录的包。集成测试加载原生库并直接检查返回值。如果创建项目时跳过了集成测试，请在应用界面核对问候语。

## 构建 Rust 库

Flutter 在构建时执行 `hook/build.dart`。该钩子调用 `package:calivene/native_assets.dart` 中的 `CaliveneNativeAssetsBuilder`，将 `cratePath` 设为 `rust`。构建器默认以 release 模式编译 `flutter_package_native_assets`，并将原生库作为代码资源打包。默认资源名 `src/rust/calivene_generated.io.dart` 相对于 `lib/` 目录。

在 [HarmonyOS](../../website/docs/guides/miscellaneous/harmony-os.md) 上，Flutter SDK 需要向构建钩子传递 OHOS 目标或 SDK 编译器路径。钩子根据目标架构选择 ARM64 或 x86-64 Rust 工具链，并将生成的动态库打包。

## 修改 API

编辑 `rust/src/api/simple.rs`。如果改动了函数签名，安装 `cargo-expand`，回到包含 `calivene.yaml` 的包根目录，运行版本匹配的 Calivene 生成器。

```sh
calivene_codegen generate
```

配置以 `crate::api` 为输入，将绑定写入 `lib/src/rust/` 和 `rust/src/calivene_generated.rs`。如有新增的公开模块，请在 `lib/flutter_package_native_assets.dart` 中导出。重新构建示例应用以加载新编译的原生库。
