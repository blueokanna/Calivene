# Calivene 图形示例 · 曼德布罗集渲染器

[English](README.md) · [示例目录](../README.zh-CN.md)

此 Flutter 应用通过异步 Rust 函数渲染曼德布罗集的缩放过程。[应用入口](lib/main.dart) 初始化 `RustLib` 并打开渲染页面。Flutter 控制缩放，逐帧显示 Rust 返回的 PNG 图像。

## 运行与检查画面

准备 Rust 1.88 或更高版本、Cargo 和目标平台的原生构建工具。[锁文件](pubspec.lock) 要求 Dart 3.11 至 4.0 之前的版本。构建 HarmonyOS 应用需要支持 OHOS 的 Flutter SDK。请在完整仓库的当前目录执行以下命令，选择支持 release 模式的原生设备，并将 `windows` 换成该设备的 ID。

```sh
flutter pub get
flutter devices
flutter run --release -d windows
```

点击 **Start**，调整 **Image size** 和 **Num threads**，最后点击 **Stop**。`Time` 记录 Dart 异步调用的耗时，包括 Rust 计算、PNG 编码和结果传输，不含 Flutter 绘制时间。比较不同线程设置时，请保持图像尺寸一致。

退出应用后再运行[集成测试](integration_test/simple_test.dart)。测试检查 `MandelbrotPageUI` 是否显示，并比较请求 1、3、16 个工作线程渲染同一幅 17 × 11 图像时返回的 PNG 字节。实际分区数受图像行数和可用并行度限制。

```sh
flutter test integration_test/simple_test.dart -d windows
```

## 数据流

1. [Flutter 控制逻辑](lib/src/examples/mandelbrot.dart) 将图像边长四舍五入到整数像素。Rust 将无法均分的余行依次分配给前几个分区，切换线程数时图像尺寸保持不变。
2. [Dart 绑定](lib/src/rust/api/mandelbrot.dart) 调用 [`draw_mandelbrot`](rust/src/api/mandelbrot.rs)，传入图像尺寸、缩放中心、比例和分区数量。
3. [Rust 渲染器](rust/src/ignore_me/mandelbrot_related.rs) 为每个像素计算一个调色板索引，再按行序将各分区流式写入索引色 PNG。索引缓冲区总量上限为 64 MiB。Dart 收到 `Uint8List` 后，[界面组件](lib/src/ignore_me/mandelbrot_related.dart) 将其传给 `MemoryImage`。

[CargoKit 构建插件](rust_builder/README.zh-CN.md) 负责编译 [`rust_lib` crate](rust/Cargo.toml)。修改公开函数签名后，安装[本仓库的生成器](../README.zh-CN.md)和 `cargo-expand`，在此目录执行 `calivene_codegen generate`。[calivene.yaml](calivene.yaml) 选取 `rust/src/api/**/*.rs`，将 Dart 绑定写入 [lib/src/rust](lib/src/rust)。修改 Rust 代码后请重新构建应用。
