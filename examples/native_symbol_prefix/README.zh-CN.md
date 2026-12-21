# Calivene 原生符号前缀测试包

[English](README.md)

这个包为同一个原生动态库提供第二套 Calivene 绑定。[Rust crate](rust/Cargo.toml) 生成 `rlib`，由 [pure_dart](../pure_dart/rust/Cargo.toml) 和 [pure_dart_pde](../pure_dart_pde/rust/Cargo.toml) 在非 Wasm 目标上链接进各自的 `cdylib`。本包没有独立应用、动态库或测试套件。

## 运行集成测试

使用完整仓库，准备 Dart 3.10 或更高的 3.x 版本、Rust 1.88 或更高版本、Cargo 和本机链接器。从当前目录开始执行以下命令。两个宿主包各自通过 Dart 构建钩子生成 release 动态库。测试通过相对路径导入本包已提交的 Dart 绑定。

```sh
cd ../pure_dart
dart pub get
dart test test/native_symbol_prefix_test.dart
cd ../pure_dart_pde
dart pub get
dart test test/native_symbol_prefix_test.dart
```

[pure_dart 测试](../pure_dart/test/native_symbol_prefix_test.dart) 和 [PDE 测试](../pure_dart_pde/test/native_symbol_prefix_test.dart) 各自只加载一次宿主动态库，并将**同一个** `ExternalLibrary` 传给两次 `RustLib.init` 调用。测试验证两套绑定的内容哈希不同，检查异步加法结果 `50`、同步加法结果 `90` 和 Dart 回调结果 `123`，然后再次调用宿主 API。

[桌面端加载器](../../dart/lib/src/loader/_io.dart) 先尝试加载打包的宿主库，失败后再从宿主的 `rust/target/release/` 查找。如果使用自定义构建目录，可将 `CALIVENE_DART_LOAD_EXTERNAL_LIBRARY_NATIVE_LIB_DIR` 设为**宿主动态库**所在目录。调用本包的 `RustLib.init()` 时如果省略库句柄，加载器会查找名为 `calivene_example_native_symbol_prefix` 的独立动态库，而 `rlib` 构建不会生成该文件。

## 两套绑定如何共存

[calivene.yaml](calivene.yaml) 选择 `rust/` 下的 `crate::api`，禁用 Web 输出，并将 `native_symbol_prefix` 设为 `example_2nd_pkg_`。[Dart 运行时](../../dart/lib/src/generalized_calivene_rust_binding/_io.dart) 为以下四个包级符号添加前缀。[link_bridge()](rust/src/lib.rs) 引用这些导出符号，防止链接器将它们移除。

- `calivene_get_rust_content_hash` 标识生成的 API。
- `calivene_pde_ffi_dispatcher_primary` 和 `calivene_pde_ffi_dispatcher_sync` 负责分发调用。
- `calivene_dart_fn_deliver_output` 负责传递回调结果。

例如，第二套绑定会查找 `example_2nd_pkg_calivene_get_rust_content_hash`。[pure_dart](../pure_dart/rust/src/api/customization.rs) 和 [pure_dart_pde](../pure_dart_pde/rust/src/api/customization.rs) 都在初始化时调用 `link_bridge()`。

## 修改 API 或前缀后重新生成

准备好 `cargo-expand`，回到本目录运行[仓库内的生成器](../../Cargo.toml)。[本包](pubspec.yaml)及两个宿主包的测试均依赖本地 `calivene` 运行时，需要 Dart 3.10.0 或更高的 3.x 版本。

```sh
dart pub get
cargo run --manifest-path ../../Cargo.toml --locked --no-default-features --features codegen --bin calivene_codegen -- generate
```

从头生成绑定时，请**先为本包的 [Rust API](rust/src/api.rs) 生成绑定**，再生成两个宿主包的绑定。Cargo 展开宿主代码时会把本包作为依赖项编译。分别在两个宿主目录中运行 `cargo build --release --manifest-path rust/Cargo.toml --features internal_feature_for_testing`，再重新执行测试。如果修改了前缀，还需更新[宿主测试源文件](../pure_dart/test/native_symbol_prefix_test.dart) 中显式查找的符号名，并重新生成 PDE 副本。
