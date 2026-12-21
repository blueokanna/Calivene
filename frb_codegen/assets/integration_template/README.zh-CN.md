# Calivene 集成模板

[English](README.md) · [可运行示例](../../../frb_example/README.zh-CN.md)

`calivene_codegen create` 先调用 Flutter 创建项目骨架，再调用[集成器](../../src/library/integration/integrator/mod.rs)。`calivene_codegen integrate` 从已有项目开始。生成器在编译时嵌入这些目录，修改模板后请重新构建命令行工具。

## 选择模板源文件

[模板合并逻辑](../../src/library/integration/integrator/overlay.rs) 先应用 [shared/shared](shared/shared/) 中的 Rust crate、`calivene.yaml` 和绑定，再添加[应用](shared/app/)或[包及其示例](shared/plugin/)的文件，最后添加所选构建后端的文件。

| 模板 | CargoKit（默认） | Native Assets |
| --- | --- | --- |
| `app` | 带平台构建脚本的[本地 Rust 构建插件](cargokit/app/rust_builder/README.zh-CN.md) | [共用构建钩子](native_assets/shared/hook/build.dart) 和 Rust 工具链文件 |
| `plugin` | 包目录内的[平台脚本](cargokit/plugin/) | 相同的钩子和工具链文件，另加[包说明](native_assets/plugin/README.zh-CN.md) |

[Flutter 命令构造逻辑](../../src/library/commands/flutter.rs) 为 CargoKit 插件选择 `plugin_ffi`，为 Native Assets 包选择 `package_ffi`。创建后者时不接受 `--platforms` 参数。构建插件和包模板**内部**的 `cargokit` 目录属于第三方依赖。

生成器会在路径和文件内容中替换 `REPLACE_ME_DART_PACKAGE_NAME`、`REPLACE_ME_RUST_CRATE_NAME` 和 `REPLACE_ME_RUST_CRATE_DIR`。crate 目录默认为 `rust`。编写面向生成项目的说明时请保留这些占位符。会复制到项目中的 README 应以目标目录为基准使用相对链接。

## 验证模板合并结果

准备 Rust 1.88 或更高版本和 Cargo，在仓库根目录运行覆盖四种模板与后端组合的测试。

```sh
cargo test --workspace --all-features --lib --locked execute_overlay_templates_selects_each_backend_template_directory
```

如需检查完整生成的包，请使用支持 `package_ffi` 的 Flutter SDK、rustup 和目标平台的原生工具链。以下命令从仓库根目录开始执行，要求 `frb_example/sample_package` 路径尚未被占用。

```sh
cargo install --path . --locked --no-default-features --features codegen --bin calivene_codegen
cd frb_example
calivene_codegen create sample_package --local --template plugin --integration-backend native-assets
cd sample_package/example
flutter pub get
flutter test integration_test/simple_test.dart -d windows
```

将 `windows` 换成 `flutter devices` 列出的原生设备 ID。测试预期返回 `Hello, Tom!`。`--local` 依赖示例在仓库中的相对位置和默认的 crate 目录。对已有项目执行 `integrate` 前，请先确保工作区干净，便于检查改动。合并模板时通常会跳过已有文件，但应用或包的入口代码可能会被注释并替换。修改 API 后使用 `generate` 更新绑定。
