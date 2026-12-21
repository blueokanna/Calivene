# Calivene · 由 Rust 管理状态的计数器

[English](README.md) · [示例目录](../README.zh-CN.md)

[Rust 模型](src/app.rs) 用 `calivene: ui_state` 元数据标记 `RustState`，并定义 `base_state` 字段和 `set_base_state` 方法。构造时将 `count` 设为 `100`。[Flutter 界面](ui/lib/main.dart) 读取 `state.count`，并将 **+1** 按钮直接绑定到 `state.increment`。`increment` 上的 `calivene: ui_mutation` 让生成的适配层在状态变化后通知 Flutter 更新界面。

## HarmonyOS

在 `ui/` 中按[应用构建说明](../README.zh-CN.md#harmonyos-构建)创建 OHOS 宿主。[插件的 CMake 配置](ui/rust_builder/ohos/src/main/cpp/CMakeLists.txt) 从 `ui/` 的上级目录编译 Rust crate。已验证 ARM64 未签名发布版 HAP 中包含 `librust_lib_calivene_example_rust_ui_counter.so`，其机器码与 Rust 1.88.0 的构建结果一致。真机验证还需要签名，并检查点击按钮后计数是否更新。

## 运行与界面验证

当前目录是 [Rust crate](Cargo.toml) 的根目录，[Flutter 项目](ui/pubspec.yaml) 位于 `ui/`。准备 Rust 1.88 或更高版本、Cargo 和目标平台的原生工具链。[锁文件](ui/pubspec.lock) 要求 Dart 3.11 至 4.0 之前的版本。构建 HarmonyOS 应用需要支持 OHOS 的 Flutter SDK。从当前目录开始执行，将 `windows` 换成原生设备 ID。

```sh
cd ui
flutter pub get
flutter devices
flutter run -d windows
```

首次启动时应显示 `Count: 100`。点击两次 **+1**，确认数字依次增加到 `Count: 102`。重新启动应用会创建新的 Rust 状态。如需了解列表和筛选逻辑，请参阅[待办事项示例](../rust_ui_todo_list/README.zh-CN.md)。

退出应用后，在 `ui/` 中运行[集成测试](ui/integration_test/simple_test.dart)。测试加载 Rust 动态库，检查初始值和两次递增后的计数，再卸载组件，确认 Rust 状态句柄已释放。

```sh
flutter test integration_test/simple_test.dart -d windows
```

## 状态更新与绑定生成

生成的 [`runRustApp`](ui/lib/src/rust/calivene_generated.dart) 初始化 Calivene，创建 `RustState` 并监听状态变更通知。收到通知后，仍挂载的组件会调用 `setState`。[本地构建插件](ui/rust_builder/README.zh-CN.md) 通过 CargoKit 编译 `ui/` 上一级的 Rust crate。

修改公开的模型接口后，安装[本仓库的生成器](../README.zh-CN.md)和 `cargo-expand`，在 **`ui/` 目录内**执行 `calivene_codegen generate`。[ui/calivene.yaml](ui/calivene.yaml) 从 `../` 读取 `crate::app`，设置了 `default_dart_async: false` 和 `type_64bit_int: true`，并生成 [Dart API](ui/lib/src/rust/app.dart) 和 [Rust 绑定](src/calivene_generated.rs)。重新构建应用以加载改动。
