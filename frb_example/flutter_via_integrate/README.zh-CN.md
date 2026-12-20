# Calivene · 通过 CargoKit 为现有 Flutter 应用接入 Rust

[English](README.md) · [Native Assets 版本](../flutter_via_integrate_native_assets/README.zh-CN.md)

`flutter_via_integrate` 以 Flutter 计数器应用为基础。[集成流程](../../tools/frb_internal/lib/src/makefile_dart/generate.dart) 在 `frb_example` 下的应用目录内执行 `calivene_codegen integrate --local`，并将 [main.dart](lib/main.dart) 中原来的计数器代码注释掉。仓库中的应用已完成集成，可直接运行。

## 运行与验证

按 [pubspec.yaml](pubspec.yaml) 的要求，使用包含 Dart `^3.11.0` 的 Flutter SDK，并准备 Rust 1.88 或更高版本、Cargo 和目标平台的原生工具链。请在完整仓库的当前目录执行以下命令。将 `windows` 换成 `flutter devices` 列出的原生设备 ID，退出应用后再运行测试。

```sh
flutter pub get
flutter devices
flutter run -d windows
flutter test integration_test/simple_test.dart -d windows
```

[main.dart](lib/main.dart) 等待 `RustLib.init()` 完成后，通过 `greet(name: "Tom")` 调用[同步 Rust 函数](rust/src/api/simple.rs)。页面应显示 `Hello, Tom!`。[集成测试](integration_test/simple_test.dart) 会初始化 Rust 并检查 `MyApp` 显示的问候语。保留的 [Widget 测试](test/widget_test.dart) 仍在查找计数器和加号按钮。请使用集成测试验证当前界面。

## 构建与重新生成绑定

Flutter 从 `rust_builder/` 加载本地插件 [`rust_lib_flutter_via_integrate`](rust_builder/README.zh-CN.md)。插件通过各平台的构建脚本调用 CargoKit，编译并打包 [Rust crate](rust/Cargo.toml)。

仓库已包含生成的绑定。修改公开的 Rust API 后，安装[本仓库的生成器](../README.zh-CN.md)和 `cargo-expand`，在当前目录运行 `calivene_codegen generate`。[calivene.yaml](calivene.yaml) 指定 `rust/` 下的 `crate::api` 为输入，生成 [Dart 绑定](lib/src/rust)和 [Rust 桥接代码](rust/src/frb_generated.rs)。重新启动应用以加载新编译的原生库。

如需在 HarmonyOS 上运行，请使用支持 OHOS 的 Flutter SDK，并按[平台指南](../../website/docs/guides/miscellaneous/harmony-os.md)配置环境。[真机冒烟测试入口](ohos/ohos_device_smoke_main.dart) 在问候语符合预期时输出 `FRB_OHOS_SMOKE_RESULT=PASS`。
