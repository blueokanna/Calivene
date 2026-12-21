# Calivene 第三方 Rust crate 绑定示例

[English](README.md) · [示例目录](../README.zh-CN.md)

此项目同时为 `web-audio-api` 和本地 Rust API 生成 Dart 绑定。[crate 清单](rust/Cargo.toml) 禁用了该依赖的默认特性。[Flutter 入口](lib/main.dart) 为空。请用集成测试加载编译好的原生库，并通过测试源码了解生成的 API。

## 检查绑定

使用完整仓库，准备 Rust 1.88 或更高版本、Cargo 和目标平台的原生工具链。CargoKit 构建工具要求 Flutter SDK 包含 Dart 3.11 或更高版本。在当前目录执行以下命令，将 `windows` 换成原生设备 ID。

```sh
flutter pub get
flutter devices
flutter test integration_test/simple_test.dart -d windows
```

[CargoKit 构建插件](rust_builder/README.zh-CN.md) 负责编译 Rust 库。[集成测试](integration_test/simple_test.dart) 使用空媒体流，分别以默认选项和显式 WAV 选项创建 `web-audio-api` 1.8 录制器。传入不支持的 MIME 类型时，Dart 应收到 `AnyhowException`，原媒体流仍应可用。测试不录制或播放音频，无需音频设备。

## 查看与修改接口

- [calivene.yaml](calivene.yaml) 将 `rust_input` 设为 `crate::api,web-audio-api`，同时扫描[本地 API](rust/src/api) 和 Cargo 依赖，并开启常量解析、`type_64bit_int` 和诊断信息输出。
- [外部类型声明](rust/src/third_party/web_audio_api/mod.rs) 用 `#[cfg(calivene_expand)]` 将声明限定在生成阶段，并用 `calivene: external` 和 `calivene: ignore` 元数据控制导出的方法。[扩展方法](rust/src/api/override_web_audio_api.rs) 用于适配函数签名。例如，`calivene_override_decode_audio_data_sync` 会根据 Dart 传入的路径打开文件。
- [Rust 不透明类型](rust/src/api/media_element.rs) 持有 `Mutex<web_audio_api::MediaElement>`。通过 `dart_type_rename` 映射，`MyMediaElement` 在 Dart 中公开为 [`MediaElement`](lib/src/rust/api/media_element.dart)。可与[生成的第三方类型](lib/src/rust/third_party/web_audio_api) 对照阅读。

修改接口后，安装[本仓库的生成器](../README.zh-CN.md)和 `cargo-expand`。在当前目录获取依赖源码、重新生成绑定并再次运行测试。启用 `dump_all: true` 后，生成器会将中间结果写到 `rust/target/calivene_dump/`。

```sh
cargo fetch --manifest-path rust/Cargo.toml
calivene_codegen generate
flutter test integration_test/simple_test.dart -d windows
```
