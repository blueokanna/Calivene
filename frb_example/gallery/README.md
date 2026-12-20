# Calivene gallery · Mandelbrot renderer

[简体中文](README.zh-CN.md) · [Examples](../README.md)

This Flutter app uses an asynchronous Rust function to render a zoom into the Mandelbrot set. The [app entry point](lib/main.dart) initializes `RustLib` and opens the renderer. Flutter controls the zoom and displays each PNG returned by Rust.

## Run and inspect a frame

Use Rust 1.88 or later, Cargo and the native build tools for your target. The [lockfile](pubspec.lock) requires Dart 3.11 or later in the 3.x series. For HarmonyOS, use a Flutter fork with OHOS support. From this directory in the full checkout, choose a native device that supports release mode. Replace `windows` with its ID.

```sh
flutter pub get
flutter devices
flutter run --release -d windows
```

Press **Start**, adjust **Image size** and **Num threads**, then press **Stop**. `Time` measures the elapsed time around the asynchronous Dart call, including Rust computation, PNG encoding and the return trip. It excludes Flutter painting. Keep the image size constant when comparing thread settings.

Quit the app before running the [integration test](integration_test/simple_test.dart). It initializes Rust and checks that `MandelbrotPageUI` appears. Inspect the rendered image manually because the test never presses **Start**.

```sh
flutter test integration_test/simple_test.dart -d windows
```

## Trace the data flow

1. The [Flutter controller](lib/src/examples/mandelbrot.dart) rounds the side length down to a multiple of the requested thread count. This gives each horizontal band the same number of rows.
2. The [Dart binding](lib/src/rust/api/mandelbrot.dart) calls [`draw_mandelbrot`](rust/src/api/mandelbrot.rs) with the size, zoom point, scale and number of bands.
3. The [Rust renderer](rust/src/ignore_me/mandelbrot_related.rs) schedules the bands on Calivene’s thread pool, joins them and encodes a PNG. Dart receives a `Uint8List` that the [view](lib/src/ignore_me/mandelbrot_related.dart) passes to `MemoryImage`.

The [CargoKit plugin](rust_builder/README.md) builds the [`rust_lib` crate](rust/Cargo.toml). After changing public signatures, run `calivene_codegen generate` here with the [workspace generator](../README.md) and `cargo-expand` installed. [calivene.yaml](calivene.yaml) selects `rust/src/api/**/*.rs` and writes Dart bindings under [lib/src/rust](lib/src/rust). Rebuild the app after changing Rust.
