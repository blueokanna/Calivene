# Calivene development utilities

`calivene_utils` provides build and test utilities used by this repository, including the local browser test server. It requires Dart 3.10 or later. The package is maintained as repository tooling.

## Browser tests

Use `wasm-pack`, Chrome and a Rust nightly with `rust-src` and `wasm32-unknown-unknown` installed. The [Web build command](../frb_dart/lib/src/cli/build_web/executor.dart) uses `--wasm-pack-rustup-toolchain` first, then `CALIVENE_WASM_TOOLCHAIN`, then `nightly`. The compiler for Web builds is independent of the rustfmt pin. Set `PUPPETEER_EXECUTABLE_PATH` to an existing Chrome executable to use that browser.

[Minimal browser test](../frb_example/dart_minimal/README.md#browser-tests) · [Calivene documentation](../README.md) · [简体中文](README.zh-CN.md)
