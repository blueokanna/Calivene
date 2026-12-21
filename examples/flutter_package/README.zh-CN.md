# Calivene Flutter FFI 插件 · `flutter_package`

[English](README.md) · [Native Assets 版本](../flutter_package_native_assets/README.zh-CN.md)

此包演示如何用 Flutter 插件向应用提供 Rust API。[公开入口](lib/flutter_package.dart) 导出 `RustLib` 和[生成的 API](lib/src/rust/api/simple.dart)。[示例应用](example/README.zh-CN.md) 通过路径依赖引用当前目录，并导入 `package:flutter_package/flutter_package.dart`。

## 运行使用插件的应用

准备 Rust 1.88 或更高版本、Cargo 和目标平台的原生构建工具。[插件](pubspec.yaml) 要求 Dart `^3.11.0`。[示例应用的锁文件](example/pubspec.lock) 要求 Dart 3.11 至 4.0 之前的版本。构建 HarmonyOS 应用需要支持 OHOS 的 Flutter SDK。在完整仓库的插件目录中开始执行，将 `windows` 换成原生设备 ID。退出应用后再运行测试。

```sh
flutter pub get
cd example
flutter pub get
flutter devices
flutter run -d windows
flutter test integration_test/simple_test.dart -d windows
```

[集成测试](example/integration_test/simple_test.dart) 等待 `RustLib.init()` 完成后，同步调用 `greet(name: 'Tom')`，并检查返回值是否为 `Hello, Tom!`。

## 插件构建流程

插件为 Android、iOS、Linux、macOS、Windows 和 [HarmonyOS](ohos/src/main/cpp/CMakeLists.txt) 声明了 `ffiPlugin: true`。各平台的构建脚本直接调用插件目录下的 CargoKit。[Gradle](android/build.gradle)、[iOS podspec](ios/flutter_package.podspec) 和 [CMake](linux/CMakeLists.txt) 配置展示了如何定位 [Rust crate](rust/Cargo.toml) 及其 `flutter_package` 库。

修改 [Rust API](rust/src/api/simple.rs) 后，回到插件根目录，安装 [Calivene 生成器](../README.zh-CN.md)和 `cargo-expand`，执行 `calivene_codegen generate`。[calivene.yaml](calivene.yaml) 从 `rust/` 读取 `crate::api`，将 Dart 绑定写入 [lib/src/rust](lib/src/rust)，将 Rust 桥接代码写入 [calivene_generated.rs](rust/src/calivene_generated.rs)。在公开入口导出新增模块后，重新构建示例应用。
