# Calivene Dart PDE 分发测试

[English](README.md)

本包由 [pure_dart](../pure_dart/README.zh-CN.md) 生成，用于测试 Calivene 的 PDE 序列化与调用分发。对照[加法测试](test/api/simple_test.dart) 和 [Rust 实现](rust/src/api/simple.rs)，可以看到 Dart 接口保持不变，底层的原生调用方式发生了变化。

[calivene.yaml](calivene.yaml) 省略了 `full_dep`，因此 Calivene 直接生成原生绑定，无需调用 `ffigen`。[Dart 实现](lib/src/rust/calivene_generated.dart) 用 `SseSerializer` 序列化两个整数，再将函数 ID 传给 `pdeCallFfi`。[Rust 分发器](rust/src/calivene_generated.rs) 根据 ID 调用加法函数。此模式下的 [calivene_generated.h](calivene_generated.h) 仅作占位。

## 在 Dart VM 上运行

准备 Dart 3.13 或更高的 3.x 版本、Rust 1.88 或更高版本、Cargo 和本机链接器。请保留完整仓库，以便解析 [Dart](pubspec.yaml) 和 [Rust](rust/Cargo.toml) 的本地依赖。在当前目录使用仓库已有的绑定测试加法和序列化器的资源释放。

```sh
dart pub get
dart test test/api/simple_test.dart test/serializer_dispose_test.dart
```

加法函数对 `42` 和 `100` 求和后返回 `142`。[序列化器测试](test/serializer_dispose_test.dart) 会验证编码失败时内存只释放一次，以及缓冲区所有权转移后由 Rust 负责释放。运行完整套件时，请使用[仓库测试工具的 VM 参数](../../tools/dev/lib/src/makefile_dart/test.dart)。

```sh
dart --enable-vm-service=0 --no-dds run test
```

[VM 服务测试](test/with_vm_service_test.dart) 需要触发垃圾回收。各套件共用 Rust 日志记录器，请保持[测试并发数](dart_test.yaml) 为 1。[原生符号测试](test/native_symbol_prefix_test.dart) 还会在同一个动态库中运行第二套绑定。

## 查找或重新构建动态库

[Dart 构建钩子](hook/build.dart) 和生成器都会启用 `internal_feature_for_testing`。如需手动构建 release 动态库，请在当前目录执行以下命令。

```sh
cargo build --release --manifest-path rust/Cargo.toml --features internal_feature_for_testing
```

动态库的基本名称为 `calivene_example_pure_dart_pde`。[桌面端加载器](../../dart/lib/src/loader/_io.dart) 先尝试加载打包的库，失败后再从当前工作目录下的 `rust/target/release/` 查找。如需优先使用自定义构建产物，可将 `CALIVENE_DART_LOAD_EXTERNAL_LIBRARY_NATIVE_LIB_DIR` 设为动态库所在目录。相邻的 `pure_dart` 包生成的库具有不同的 API 哈希和导出符号。

## 更新自动生成的用例和绑定

1. 在 [pure_dart](../pure_dart/README.zh-CN.md) 中修改共用 API 和测试。[复制脚本](../../tools/dev/lib/src/calivene_example_pure_dart_generator/pde_generator.dart) 会改写包名、移除 `full_dep` 并排除基准测试程序。直接修改本包中复制来的文件可能会被覆盖。
2. 在**仓库根目录**通过 Bash 执行 `bash ./calivene_dev generate-internal-calivene-example-pure-dart`，重新生成两个包的用例和测试入口。此步骤需要 Dart 3.13 或更高的 3.x 版本，以及 `nightly-2025-02-01` 工具链的 rustfmt。
3. 如果绑定缺失，请先生成 [native_symbol_prefix](../native_symbol_prefix/README.zh-CN.md) 的绑定。准备好 `cargo-expand` 和 rustfmt 后，回到当前目录执行以下命令，生成 PDE 绑定。生成器还会通过 `build_runner` 生成 Freezed 和 JSON 模型代码。

```sh
dart pub get
cargo run --manifest-path ../../Cargo.toml --locked --no-default-features --features codegen --bin calivene_codegen -- generate
```

生成后重新执行原生测试。

## 浏览器测试

在仓库根目录通过 Bash 执行 `bash ./calivene_dev test-dart-web --package examples/pure_dart_pde`，即可运行[浏览器测试入口](test/dart_web_test_entrypoint.dart)。加上 `--wasm` 可将 Dart 编译为 Wasm。[Web 测试工具](../../tools/dev/lib/src/dart_web_test_utils/run_test.dart) 使用 `wasm-pack` 和安装了 `rust-src`、`wasm32-unknown-unknown` 目标的 Rust nightly 编译原生代码。可通过 `CALIVENE_WASM_TOOLCHAIN` 选择编译器。[CI](../../.github/workflows/ci.yaml) 根据 [Rust 锁文件](rust/Cargo.lock) 中的 `wasm-bindgen` 版本安装匹配的 `wasm-bindgen-cli`。
