# Calivene 绑定的 Cargo 构建流程

[English](README.md)

本示例在[最小 Dart 示例](../dart_minimal/README.zh-CN.md) 的基础上加入了 [Cargo 构建脚本](rust/build.rs) 和从 Rust 到 Dart 的日志转发，展示如何在 Cargo 构建动态库时同步更新绑定。

## 运行和测试

准备 Dart 3.13 或更高的 3.x 版本、Rust 1.88 或更高版本、Cargo、rustfmt、本机链接器和 `cargo-expand`。构建 Rust 时也要能通过 `PATH` 找到 Dart。请在 Calivene 仓库的当前示例目录中执行命令，以便解析[本地依赖](pubspec.yaml)。

```sh
dart pub get
cargo build --release --manifest-path rust/Cargo.toml
dart run lib/main.dart
dart test test/minimal_test.dart
```

[main.dart](lib/main.dart) 初始化 `RustLib` 后输出 `Call Rust and get: 100+200 = 300`。[测试](test/minimal_test.dart) 还会调用 `emitLogMessage`，验证 Dart 收到来自 `calivene_build_rs_test` 的 `WARNING` 级别日志。[Rust 初始化函数](rust/src/api/minimal.rs) 启用堆栈回溯，并将日志记录器留给 `enable_calivene_rust_to_dart_logging!()` 注册。

## 两个构建步骤如何配合

1. [Dart 构建钩子](hook/build.dart) 调用 [`simpleBuild`](../../tools/dev/lib/build.dart)，在 `rust/` 中执行 `cargo build --release`。上面的 Cargo 命令便于单独检查此步骤。Dart 会自动传入钩子所需的参数。
2. Cargo 执行 `build.rs` 时，脚本通过[启用了 `codegen` feature 的本地构建依赖 `calivene`](rust/Cargo.toml) 读取相对于 crate 目录的 `../calivene.yaml`，根据 [Rust API](rust/src/api) 生成 [Dart 绑定](lib/src/rust) 和 [Rust 桥接代码](rust/src/calivene_generated.rs)。通常无需单独运行生成器。可查看 `rust/logs/` 或给 Cargo 命令加上 `-vv` 了解详情。
3. [桌面端加载器](../../dart/lib/src/loader/_io.dart) 先尝试加载打包的库，失败后再从当前工作目录下的 `rust/target/release/` 查找。动态库的基本名称为 `calivene_example_dart_build_rs`。如需优先使用其他构建产物，可将 `CALIVENE_DART_LOAD_EXTERNAL_LIBRARY_NATIVE_LIB_DIR` 设为对应 `.dll`、`.so` 或 `.dylib` 所在的目录。

如果只修改了 [calivene.yaml](calivene.yaml)，由于文件位于 `rust/` 以外，Cargo 可能跳过构建脚本。此时可在当前目录执行 `cargo run --manifest-path ../../Cargo.toml --locked --no-default-features --features codegen --bin calivene_codegen -- generate`，然后重新构建并测试。`build.rs` 中的 `rerun-if-changed=src/api` 目前已注释掉。启用后还会漏掉该目录以外的类型变更。
