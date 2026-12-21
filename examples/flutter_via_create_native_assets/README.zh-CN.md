# Calivene · 使用 Native Assets 创建 Flutter 应用

[English](README.md) · [CargoKit 版本](../flutter_via_create/README.zh-CN.md)

`flutter_via_create_native_assets` 展示了 `create` 命令生成的应用。如需另建项目，可在 [examples](../README.zh-CN.md) 下执行 `calivene_codegen create my_app --local --integration-backend native-assets`，其中 `my_app` 必须是新目录。直接运行本示例时可跳过此步。

## 运行与验证

[应用清单](pubspec.yaml) 允许 Dart `^3.11.0`。[锁文件](pubspec.lock)已使用 Flutter OHOS 3.41.9 所带的 Dart 3.11.5 解析。安装 rustup 和目标平台的原生工具链。[Rust 工具链文件](rust/rust-toolchain.toml) 指定了 Rust 1.88.0。请在完整仓库的当前目录执行以下命令。将 `windows` 换成 `flutter devices` 列出的原生设备 ID，退出应用后再运行测试。

```sh
flutter pub get
flutter devices
flutter run -d windows
flutter test integration_test/simple_test.dart -d windows
```

[main.dart](lib/main.dart) 等待 `RustLib.init()` 完成后，通过 `greet(name: "Tom")` 调用[同步 Rust 函数](rust/src/api/simple.rs)。页面应显示 `Hello, Tom!`。[集成测试](integration_test/simple_test.dart) 会初始化 Rust、构建 `MyApp`，并检查页面是否显示问候语。

## 构建与重新生成绑定

Flutter 会调用 [hook/build.dart](hook/build.dart)。入口 [`package:calivene/native_assets.dart`](../../dart/lib/native_assets.dart) 提供的 `CaliveneNativeAssetsBuilder` 默认以 release 模式编译 `rust/` 下的 [`rust_lib_flutter_via_create_native_assets`](rust/Cargo.toml)，并将原生库作为代码资源打包。钩子的参数由 Flutter 提供。

仓库已包含生成的绑定。修改公开的 Rust API 后，安装[本仓库的生成器](../README.zh-CN.md)和 `cargo-expand`，在当前目录运行 `calivene_codegen generate`。[calivene.yaml](calivene.yaml) 指定 `rust/` 下的 `crate::api` 为输入，生成 [Dart 绑定](lib/src/rust)和 [Rust 桥接代码](rust/src/calivene_generated.rs)。重新启动应用以加载新编译的原生库。
