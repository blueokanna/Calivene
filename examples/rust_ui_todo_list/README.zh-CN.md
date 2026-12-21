# Calivene · 由 Rust 管理状态的待办事项列表

[English](README.md) · [示例目录](../README.zh-CN.md)

[Rust 模型](src/app.rs) 在 `RustState` 中保存待办事项、下一个 ID、输入内容和当前筛选条件。[Flutter 界面](ui/lib/main.dart) 通过 `SyncTextField` 同步输入框，显示 `filteredItems()` 返回的列表。`add`、`toggle` 和 `remove` 位于标有 `calivene: ui_mutation` 的实现块中。列表保存在内存中，状态销毁后不会保留。

## 运行与界面验证

当前目录是 [Rust crate](Cargo.toml) 的根目录，[Flutter 项目](ui/pubspec.yaml) 位于 `ui/`。准备 Rust 1.88 或更高版本、Cargo 和目标平台的原生工具链。[锁文件](ui/pubspec.lock) 要求 Dart 3.11 至 4.0 之前的版本。构建 HarmonyOS 应用需要支持 OHOS 的 Flutter SDK。从当前目录开始执行，将 `windows` 换成原生设备 ID。

```sh
cd ui
flutter pub get
flutter devices
flutter run -d windows
```

1. 输入两条任务，每次输入后按回车键。每次提交后输入框都应清空。
2. 勾选其中一条。依次选择 **active** 和 **completed**，确认两个筛选结果分别显示对应的任务。
3. 切回 **all**，点击关闭图标移除一条任务，确认另一条仍在列表中。

退出应用后，在 `ui/` 中运行[集成测试](ui/integration_test/simple_test.dart)。测试分别提交英文和中文任务，检查输入框清空、勾选、筛选和删除。测试还会对已删除的任务再次发送勾选事件，确认剩余任务不受影响，并在卸载组件后检查 Rust 状态句柄是否已释放。

```sh
flutter test integration_test/simple_test.dart -d windows
```

## 状态更新与绑定生成

生成的 [`runRustApp`](ui/lib/src/rust/calivene_generated.dart) 初始化 Calivene，创建 `RustState` 并监听状态变更通知。收到通知后，仍挂载的组件会调用 `setState`。[本地构建插件](ui/rust_builder/README.zh-CN.md) 通过 CargoKit 编译 `ui/` 上一级的 Rust crate。

修改公开的模型接口后，安装[本仓库的生成器](../README.zh-CN.md)和 `cargo-expand`，在 **`ui/` 目录内**执行 `calivene_codegen generate`。[ui/calivene.yaml](ui/calivene.yaml) 从 `../` 读取 `crate::app`，设置了 `default_dart_async: false` 和 `type_64bit_int: true`，并生成 [Dart API](ui/lib/src/rust/app.dart) 和 [Rust 绑定](src/calivene_generated.rs)。重新构建应用以加载改动。
