# CargoKit build tool for Calivene

[简体中文](README.zh-CN.md)

CargoKit invokes this Dart tool during a Flutter build. The tool resolves the Rust crate, selects a target from the platform and ABI, runs Cargo and stages the native library for packaging. Run the build from the Flutter project that contains the app or plugin.

For HarmonyOS, configure the OpenHarmony native SDK and install the Rust target for each selected ABI. The supported pairs are `arm64-v8a` with `aarch64-unknown-linux-ohos` and `x86_64` with `x86_64-unknown-linux-ohos`. Verify that the HAP contains the Rust shared library in the matching ABI directory.

[Calivene platform guide](https://github.com/blueokanna/Calivene/blob/main/website/docs/guides/miscellaneous/harmony-os.md)
