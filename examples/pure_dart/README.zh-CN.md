# Calivene Dart 集成测试套件

[English](README.md)

本包直接在 Dart VM 中测试 Calivene，无需 Flutter 应用。可以先看 [Rust 加法函数](rust/src/api/simple.rs)、对应的 [Dart 绑定](lib/src/rust/api/simple.dart) 和[测试](test/api/simple_test.dart)。完整套件还覆盖回调、流、不透明类型、生命周期和动态库初始化。如果想运行一个小程序，可从 [dart_minimal](../dart_minimal/README.zh-CN.md) 开始。

## 运行原生测试

准备 Dart 3.13 或更高的 3.x 版本、Rust 1.88 或更高版本、Cargo 和本机链接器。在完整仓库的当前示例目录中执行命令。[Dart 包](pubspec.yaml) 使用本地依赖，[Rust crate](rust/Cargo.toml) 在原生平台上还会链接[第二套绑定](../native_symbol_prefix/README.zh-CN.md)。仓库已包含生成的绑定。

```sh
dart pub get
dart test test/api/simple_test.dart
```

测试初始化 `RustLib`，并检查 `simpleAdderTwinNormal` 对 `42` 和 `100` 求和后是否返回 `142`。运行完整套件时，请使用[仓库测试工具的 VM 参数](../../tools/dev/lib/src/makefile_dart/test.dart)。

```sh
dart --enable-vm-service=0 --no-dds run test
```

[内存测试](test/with_vm_service_test.dart) 需要通过 VM 服务触发垃圾回收。各测试套件共用 Rust 日志记录器，请保持[测试并发数](dart_test.yaml) 为 1。[测试配置](test/.test_config.dart) 会在每个套件结束后释放 `RustLib`。

## 构建和加载动态库

[Dart 构建钩子](hook/build.dart) 启用 `internal_feature_for_testing`，以 release 模式构建 `cdylib`。生成器启用同一特性，以便调用[受特性开关控制的接口](test/api/misc_no_twin_example_a_test.dart)。如需手动构建，请在当前目录执行以下命令。

```sh
cargo build --release --manifest-path rust/Cargo.toml --features internal_feature_for_testing
```

[桌面端加载器](../../dart/lib/src/loader/_io.dart) 先尝试加载打包的 `calivene_example_pure_dart` 库，失败后再从当前工作目录下的 `rust/target/release/` 查找。如需优先使用自定义构建产物，可将 `CALIVENE_DART_LOAD_EXTERNAL_LIBRARY_NATIVE_LIB_DIR` 设为动态库所在目录。如果内容哈希不匹配，请检查该目录，并使用当前绑定重新构建。

## 修改 API 或测试用例

[calivene.yaml](calivene.yaml) 启用了 `full_dep`、常量解析和生命周期支持。以加法函数为例，[生成的 Dart 代码](lib/src/rust/calivene_generated.dart) 使用 CST 编码参数，调用专用的 FFI 函数，再用 DCO 解码结果。可与 [pure_dart_pde](../pure_dart_pde/README.zh-CN.md) 中的同一调用对照。

1. 在 [rust/src/api](rust/src/api) 或 [test/api](test/api) 中修改原始用例。如果改动影响自动生成的变体，请在**仓库根目录**通过 Bash 运行 `bash ./calivene_dev generate-internal-calivene-example-pure-dart`。[用例生成器](../../tools/dev/lib/src/calivene_example_pure_dart_generator/generator.dart) 会更新两个包和各自的测试入口。它需要 Dart 3.13 或更高的 3.x 版本，以及 `nightly-2025-02-01` 工具链的 rustfmt。
2. 如果从头生成绑定，请先生成 [native_symbol_prefix](../native_symbol_prefix/README.zh-CN.md) 的绑定。准备好 `cargo-expand`、rustfmt 和 LLVM/libclang 后，回到当前目录执行以下命令。仓库内的生成器会调用 `ffigen`，并通过 `build_runner` 生成 Freezed 和 JSON 模型代码。示例使用 Freezed 4，确保生成的构造器能在 Dart 3.13 及更高版本编译。

```sh
dart pub get
cargo run --manifest-path ../../Cargo.toml --locked --no-default-features --features codegen --bin calivene_codegen -- generate
```

重新运行测试。如果 PDE 包的 API 也有变化，请单独更新 [PDE 绑定](../pure_dart_pde/README.zh-CN.md)。[lib/src/rust](lib/src/rust)、[rust/src/calivene_generated.rs](rust/src/calivene_generated.rs) 和 [calivene_generated.h](calivene_generated.h) 由生成器维护。

## 基准测试和浏览器测试

运行 `dart test test/protobuf_benchmark_test.dart`，验证递归消息和字节字段在 Rust 与 Dart 之间往返后是否保持一致。

修改[基准测试协议](benchmark/protobuf/protobuf_for_benchmark.proto)后，在 [benchmark/protobuf](benchmark/protobuf/justfile) 目录运行 `just generate`。请确保 `PATH` 中包含 `protoc`、`protoc-gen-rs` 和 `protoc-gen-dart`。使用 `cargo install protobuf-codegen --version 3.7.2 --locked` 安装与 [Rust 运行时](rust/Cargo.toml) 版本一致的插件。Dart 插件由 `protoc_plugin` 提供。生成命令会更新 Dart 消息和两个 Rust 包的消息代码，并保留各包原有的[模块声明](rust/src/auxiliary/mod.rs)。

在当前目录执行 `dart run bin/simple_benchmark.dart benchmark results.json PrimeNumber`，可测量名称匹配的基准用例。[基准测试程序](benchmark/src/simple_benchmark_main.dart) 依次接收模式、输出路径和可选的正则表达式，并会覆盖指定的 JSON 文件。

在仓库根目录通过 Bash 执行 `bash ./calivene_dev test-dart-web --package examples/pure_dart`，即可运行[浏览器测试入口](test/dart_web_test_entrypoint.dart)。加上 `--wasm` 可将 Dart 编译为 Wasm。[Web 测试工具](../../tools/dev/lib/src/dart_web_test_utils/run_test.dart) 使用 `wasm-pack` 和安装了 `rust-src`、`wasm32-unknown-unknown` 目标的 Rust nightly 编译原生代码。可通过 `CALIVENE_WASM_TOOLCHAIN` 选择编译器。[CI](../../.github/workflows/ci.yaml) 根据 [Rust 锁文件](rust/Cargo.lock) 中的 `wasm-bindgen` 版本安装匹配的 `wasm-bindgen-cli`。

<!--
// CALIVENE_INTERNAL_GENERATOR: {"skipPde":true}
-->
