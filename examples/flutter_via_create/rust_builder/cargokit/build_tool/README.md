# CargoKit build tool for Calivene

[简体中文](README.zh-CN.md)

CargoKit invokes this Dart tool during a Flutter build. The tool resolves the Rust crate, selects a target from the platform and ABI, runs Cargo and stages the native library for packaging. Run the build from the Flutter project that contains the app or plugin.

The build host needs Dart 3.11 or later. Keep the `calivene_config` directory with the tool. Its bundled NextJson WebAssembly module reads `Cargo.toml`, `cargokit.yaml` and `cargokit_options.yaml`. It accepts up to 4 MiB of UTF-8 per document and uses at most 64 MiB of Wasm linear memory. Selecting precompiled binaries requires neither Rust nor Node.js. Local compilation requires Rust.

The launcher caches the compiled Dart runner under `CARGOKIT_TOOL_TEMP_DIR`. It checks the SDK and tool files on each run and reads project settings afresh. If the SDK cannot compile a native runner, the launcher uses a Dart kernel snapshot.

For HarmonyOS, configure the OpenHarmony native SDK and install the Rust target for each selected ABI. The supported pairs are `arm64-v8a` with `aarch64-unknown-linux-ohos` and `x86_64` with `x86_64-unknown-linux-ohos`. Verify that the HAP contains the Rust shared library in the matching ABI directory.

[Calivene platform guide](https://github.com/blueokanna/Calivene/blob/main/website/docs/guides/miscellaneous/harmony-os.md)
