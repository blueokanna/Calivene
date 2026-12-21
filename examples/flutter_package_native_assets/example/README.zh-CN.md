# Calivene · `flutter_package_native_assets_example`

[English](README.md) · [包使用指南](../README.zh-CN.md)

此 Flutter 应用通过 [pubspec.yaml](pubspec.yaml) 中的 `../` 路径依赖引入 [`flutter_package_native_assets`](../lib/flutter_package_native_assets.dart)。[main.dart](lib/main.dart) 导入包的公开入口，等待 `RustLib.init()` 完成后，显示 [Rust 函数](../rust/src/api/simple.rs) 返回的 `Hello, Tom!`。

## 运行与测试

使用完整仓库，并按[锁文件](pubspec.lock)选择包含 Dart 3.11 或更高 3.x 版本的 Flutter SDK。[包的构建钩子](../hook/build.dart) 使用 `package:calivene/native_assets.dart` 将 Rust 库作为原生资源打包。请安装 rustup 以使用[指定的 Rust 1.88.0 工具链](../rust/rust-toolchain.toml)。配置目标平台的原生工具链。在当前 `example/` 目录执行以下命令，将 `windows` 换成设备 ID。退出应用后再运行测试。

```sh
flutter pub get
flutter devices
flutter run -d windows
flutter test integration_test/simple_test.dart -d windows
```

[集成测试](integration_test/simple_test.dart) 直接检查 `greet(name: 'Tom')` 的返回值。修改 API 后，在包含 [calivene.yaml](../calivene.yaml) 的**上一级包目录**执行 `calivene_codegen generate`，再重新构建此应用。生成的绑定由上一级包统一管理。
