# Calivene Sanitizer 测试用例

[English](README.md)

**本目录有意包含内存错误和数据竞争。** 请在隔离的测试环境中运行 Sanitizer 测试。部分子进程按预期会失败。[普通 Dart 测试](test/dummy_test.dart) 只有一个空用例，无法验证检测工具是否生效。

## 检查两个正常用例

使用完整仓库，准备 Rust 1.88 或更高版本、Cargo 和本机链接器。[本地工具依赖](../../tools/dev/pubspec.yaml) 要求 Dart 3.13 或更高的 3.x 版本。在当前示例目录中运行两个 `Good` 用例，即可检查入口并避开故意设置的错误。

```sh
cargo run --manifest-path rust/Cargo.toml --bin calivene_example_deliberate_bad_bin -- RustOnly_Good
dart pub get
cargo build --release --manifest-path rust/Cargo.toml --lib
dart run bin/calivene_example_deliberate_bad.dart DartOnly_Good
```

[Rust 可执行程序](rust/src/main.rs) 输出 `This is good code`。[Dart 程序](bin/calivene_example_deliberate_bad.dart) 在选择用例前就会调用 `RustLib.init()`，因此 `DartOnly_Good` 也依赖 [Rust 动态库](rust/Cargo.toml)。初始化完成后会输出 `I am good Dart code`。

示例根目录有 [build.dart](build.dart)，但没有 `hook/build.dart`，需要显式构建动态库。[桌面端加载器](../../dart/lib/src/loader/_io.dart) 先尝试加载打包的 `calivene_example_deliberate_bad` 库，失败后再从当前工作目录下的 `rust/target/release/` 查找。可通过 `CALIVENE_DART_LOAD_EXTERNAL_LIBRARY_NATIVE_LIB_DIR` 指定优先查找的目录。

## 运行 Sanitizer 检查

参照 [CI 配置](../../.github/workflows/ci.yaml)，在 x86-64 Linux 上准备 Rust nightly、`rust-src` 和 LLVM 符号化工具，并确保能获取[带检测功能的 Dart SDK](../../tools/dev/lib/src/misc/dart_sanitizer_tester/dart_sdk.dart)。测试工具默认会下载并校验该 SDK。请在**仓库根目录**通过 Bash 选择检测工具。

```bash
bash ./calivene_dev test-dart-sanitizer --package examples/deliberate_bad --sanitizer asan
```

[测试工具](../../tools/dev/lib/src/misc/dart_sanitizer_tester/runner.dart) 核对纯 Rust、纯 Dart 和 Dart 调用 Rust 三类用例的退出状态及诊断信息。它为 `x86_64-unknown-linux-gnu` 构建动态库，将 `libcalivene_example_deliberate_bad.so` 复制到 `rust/target/release/`，并设置加载目录。恢复普通测试前请重新构建常规版本的动态库。

| 选项 | 检查内容 |
| --- | --- |
| `asan` | 释放后访问和栈缓冲区溢出。由于 ASan 未检测到 `DartCallRust_StackBufferOverflow`，测试工具目前预期该用例正常退出。 |
| `msan` | Rust 读取未初始化的内存 |
| `lsan` | 内存泄漏 |
| `tsan` | Rust 数据竞争 |

## 更新桥接代码

`DartCallRust_*` 用例调用 [Rust API](rust/src/api/simple.rs)。修改函数签名后，准备好 `cargo-expand`，在当前示例目录中依次执行 `dart pub get` 和 `cargo run --manifest-path ../../Cargo.toml --locked --no-default-features --features codegen --bin calivene_codegen -- generate`。生成器根据 [calivene.yaml](calivene.yaml) 更新 [Dart 绑定](lib/src/rust) 和 [Rust 桥接代码](rust/src/calivene_generated.rs)。再次运行 Dart 程序前请重新构建动态库。
