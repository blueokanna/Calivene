# Calivene Rust 构建插件 · `REPLACE_ME_RUST_CRATE_NAME`

[English](README.md)

该插件为 Calivene 应用构建原生库。应用通过 `rust_builder/` 路径依赖此包。[pubspec.yaml](pubspec.yaml) 中的 `ffiPlugin` 声明决定了哪些平台会调用构建脚本。以 [Linux 配置](linux/CMakeLists.txt) 为例，CargoKit 从应用根目录下的 `REPLACE_ME_RUST_CRATE_DIR/Cargo.toml` 构建 `REPLACE_ME_RUST_CRATE_NAME`，再由 Flutter 将其打包。

## 验证构建

从当前目录切换到上一级 Flutter 应用目录。请将 `windows` 换成 `flutter devices` 列出的目标设备 ID。默认示例的集成测试会检查 Rust 返回的 `Hello, Tom!`。

```sh
cd ..
flutter pub get
flutter test integration_test/simple_test.dart -d windows
```

如果集成时跳过了测试，可在应用目录运行 `flutter run -d windows`。修改 Rust API 后，在包含 `calivene.yaml` 的应用目录执行 `calivene_codegen generate`，再重新构建应用。原生库的编译与绑定生成是两个独立步骤。
