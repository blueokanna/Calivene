# Calivene 示例

[English](README.md) · [Calivene](../README.zh-CN.md) · [集成模板](../frb_codegen/assets/integration_template/README.zh-CN.md)

从 [dart_minimal](dart_minimal/README.zh-CN.md) 可以了解一次 Dart 到 Rust 的调用过程。要运行 Flutter 应用，可从 [flutter_via_create](flutter_via_create/README.zh-CN.md) 开始。各项目通过本地路径引用依赖，请保留完整仓库。[根目录的 Cargo 工作区](../Cargo.toml) 排除了这些示例。请在各示例说明指定的目录中运行命令。

## 运行最小示例

准备 Dart 3.10 或更高的 3.x 版本、Rust 1.88 或更高版本、Cargo 和本机链接器。从 `frb_example/` 目录开始执行。

```sh
cd dart_minimal
dart pub get
dart run lib/main.dart
dart test test/minimal_test.dart
```

Dart 构建钩子会编译原生库。程序应输出 `Call Rust and get: 100+200 = 300`。

## 选择 Flutter 集成方式

| 使用场景 | CargoKit | Native Assets |
| --- | --- | --- |
| 创建应用 | [flutter_via_create](flutter_via_create/README.zh-CN.md) | [flutter_via_create_native_assets](flutter_via_create_native_assets/README.zh-CN.md) |
| 为现有应用接入 Rust | [flutter_via_integrate](flutter_via_integrate/README.zh-CN.md) | [flutter_via_integrate_native_assets](flutter_via_integrate_native_assets/README.zh-CN.md) |
| 提供包级 API | [flutter_package](flutter_package/README.zh-CN.md) · [调用示例](flutter_package/example/README.zh-CN.md) | [flutter_package_native_assets](flutter_package_native_assets/README.zh-CN.md) · [调用示例](flutter_package_native_assets/example/README.zh-CN.md) |

这六个项目都调用 `greet`，预期返回 `Hello, Tom!`。CargoKit 通过平台构建脚本编译原生库。Native Assets 使用 `hook/build.dart` 和 [calivene_hooks](../frb_hooks/lib/src/native_assets_builder.dart)。请先查看应用的 SDK 约束和锁文件，再选择 Flutter 版本。用 `flutter devices` 选择原生设备，并配置对应平台的工具链。对于包项目，请在 `example/` 中运行 Flutter 测试，在上一级包目录中生成绑定。

## HarmonyOS 构建

配置 [OHOS 工具链](../website/docs/guides/miscellaneous/harmony-os.md)，为所需的 ABI 安装 Rust 编译目标。在宿主应用目录执行 Flutter 命令。两个独立插件使用各自的 `example/`，计数器与待办事项列表使用 `ui/`。仅当该目录缺少 `ohos/` 工程时，才需要使用 OHOS 版 Flutter 执行第一条命令。

```sh
flutter create --platforms=ohos .
flutter pub get
flutter build hap --release --target-platform ohos-arm64 --no-codesign
```

x86-64 使用 `ohos-x64`。设备测试需要已签名的 HAP。Rust 动态库与 Flutter 宿主应用分别构建，动态库编译成功后仍需验证应用打包和设备运行。

## 按功能查找示例

| 项目 | 验证内容 |
| --- | --- |
| [dart_build_rs](dart_build_rs/README.zh-CN.md) | 通过 Cargo 构建脚本生成绑定，测试从 Rust 向 Dart 传递日志。 |
| [gallery](gallery/README.zh-CN.md) | 异步渲染曼德布罗集，调整并行任务数量。 |
| [rust_ui_counter](rust_ui_counter/README.zh-CN.md) | 跟踪一次 Rust 状态变更如何触发 Flutter 界面更新。 |
| [rust_ui_todo_list](rust_ui_todo_list/README.zh-CN.md) | 通过 Flutter 控件添加、筛选和删除 Rust 中的待办事项。 |
| [integrate_third_party](integrate_third_party/README.zh-CN.md) | 查看 `web-audio-api` 绑定和本地适配方法。测试只验证桥接层初始化。 |
| [pure_dart](pure_dart/README.zh-CN.md) 和 [pure_dart_pde](pure_dart_pde/README.zh-CN.md) | 对照完整依赖模式和 PDE 分发模式下的同一组 Dart 测试。 |
| [native_symbol_prefix](native_symbol_prefix/README.zh-CN.md) | 在两套 Dart 测试中分别从同一个宿主库加载两套绑定。 |
| [deliberate_bad](deliberate_bad/README.zh-CN.md) | 在隔离环境中检查 Sanitizer 诊断。测试会刻意触发错误。 |

## 重新生成绑定

示例中已有生成的绑定。修改公开 API 后，请使用 `cargo-expand`、rustfmt 和本仓库的生成器。在**仓库根目录**安装命令行工具。

```sh
cargo install --path . --locked --no-default-features --features codegen --bin calivene_codegen
calivene_codegen --version
```

在项目中运行 `dart pub get` 或 `flutter pub get` 解析依赖。在该项目的 `calivene.yaml` 所在目录执行 `calivene_codegen generate`，然后重新构建并运行测试。两个 Rust UI 示例将配置放在 `ui/` 中。`dart_build_rs` 已通过构建脚本调用生成器。LLVM 等额外工具和测试项目的生成顺序详见各项目说明。
