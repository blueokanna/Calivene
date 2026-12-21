# Calivene Rust 构建插件 · `rust_lib_calivene_example_rust_ui_todo_list`

[English](README.md) · [示例说明](../../README.zh-CN.md)

[Flutter 应用](../pubspec.yaml) 通过路径依赖使用此插件。[插件清单](pubspec.yaml) 为 Android、iOS、Linux、macOS、Windows 和 [HarmonyOS](ohos/src/main/cpp/CMakeLists.txt) 声明了 `ffiPlugin`。平台构建脚本通过 CargoKit 编译并打包 [Rust crate `rust_lib_calivene_example_rust_ui_todo_list`](../../Cargo.toml)。[Linux 配置](linux/CMakeLists.txt) 展示了 crate 的相对路径和库名。

## 验证构建

从当前目录执行以下命令，将 `windows` 换成 `flutter devices` 列出的原生设备 ID。[集成测试](../integration_test/simple_test.dart) 检查任务提交、勾选、筛选、删除和 Rust 状态句柄的释放。

```sh
cd ..
flutter pub get
flutter test integration_test/simple_test.dart -d windows
```

修改公开的 Rust API 后，在上一级 Flutter 目录按 [calivene.yaml](../calivene.yaml) 的配置执行 `calivene_codegen generate`，再重新运行测试。插件只负责编译和打包原生库。
