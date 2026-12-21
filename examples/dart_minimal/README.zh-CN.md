# Calivene 最小 Dart 示例

[English](README.md)

从 [Dart 入口](lib/main.dart) 跟踪一次对 [Rust 函数](rust/src/api/minimal.rs) 的调用。`await RustLib.init()` 加载动态库并执行 `init_app`。生成的 [`minimalAdder`](lib/src/rust/api/minimal.dart) 将两个 Rust `i32` 的和以 `Future<int>` 返回给 Dart。

## 在 Dart VM 上运行

使用 Dart 3.13 或更高的 3.x 版本、Rust 1.88 或更高版本、Cargo 和本机链接器。[Dart](pubspec.yaml) 和 [Rust](rust/Cargo.toml) 都通过相对路径依赖仓库内的包。请在 Calivene 仓库的当前示例目录中执行以下命令。

```sh
dart pub get
dart run lib/main.dart
dart test test/minimal_test.dart
```

程序会输出 `Call Rust and get: 100+200 = 300`。[测试](test/minimal_test.dart) 通过同一套绑定验证计算结果。

## 构建和加载动态库

仓库已包含生成的绑定。[Dart 构建钩子](hook/build.dart) 调用 [`simpleBuild`](../../tools/dev/lib/build.dart)，以 release 模式构建 Rust `cdylib`。如需手动构建，可执行 `cargo build --release --manifest-path rust/Cargo.toml`。

[桌面端加载器](../../dart/lib/src/loader/_io.dart) 先尝试加载打包的库，失败后再从当前工作目录下的 `rust/target/release/` 查找。Windows 上的文件名为 `calivene_example_dart_minimal.dll`，Linux 上为 `libcalivene_example_dart_minimal.so`，macOS 上为 `libcalivene_example_dart_minimal.dylib`。如果使用自定义构建目录，可将 `CALIVENE_DART_LOAD_EXTERNAL_LIBRARY_NATIVE_LIB_DIR` 设为动态库所在目录，加载器会优先使用该目录。

## 修改 API

修改 Rust 函数签名后，准备好 `cargo-expand`，在当前目录运行[仓库内的生成器](../../Cargo.toml)，然后重新执行测试。

```sh
cargo run --manifest-path ../../Cargo.toml --locked --no-default-features --features codegen --bin calivene_codegen -- generate
```

[calivene.yaml](calivene.yaml) 选择 `rust/src/api/**/*.rs`，将绑定写入 [lib/src/rust](lib/src/rust) 和 [rust/src/calivene_generated.rs](rust/src/calivene_generated.rs)。默认分发模式下，[calivene_generated.h](calivene_generated.h) 仅作占位。`dump_all` 将诊断信息写入 `rust/target/calivene_dump/`。

## 浏览器测试

[仓库测试工具](../../tools/dev/lib/src/makefile_dart/test.dart) 要求 [Dart 3.13 或更高的 3.x 版本](../../tools/dev/pubspec.yaml)，会编译[独立的测试入口](test/dart_web_test_entrypoint.dart)。在仓库根目录通过 Bash 执行 `bash ./calivene_dev test-dart-web --package examples/dart_minimal`。加上 `--wasm` 可将 Dart 编译为 Wasm。[Web 测试工具](../../tools/dev/lib/src/dart_web_test_utils/run_test.dart) 使用 `wasm-pack` 和安装了 `rust-src`、`wasm32-unknown-unknown` 目标的 Rust nightly 编译原生代码。可通过 `CALIVENE_WASM_TOOLCHAIN` 选择编译器。[CI](../../.github/workflows/ci.yaml) 根据 [Rust 锁文件](rust/Cargo.lock) 中的 `wasm-bindgen` 版本安装匹配的 `wasm-bindgen-cli`。
