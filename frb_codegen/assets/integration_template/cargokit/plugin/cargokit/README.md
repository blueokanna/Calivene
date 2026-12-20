# Calivene builds with CargoKit

[简体中文](README.zh-CN.md)

Build from the Flutter app that consumes the plugin. The [Gradle plugin](gradle/plugin.gradle), [CocoaPods script](build_pod.sh) and [CMake module](cmake/cargokit.cmake) pass the target platform and build mode to the [Dart build tool](build_tool/README.md). Cargo compiles the Rust crate during the Flutter build.

## Check the native library

For a CMake target, resolve the manifest directory in `apply_cargokit` relative to the calling `CMakeLists.txt`. Check that the library name matches the Rust `cdylib` output. The Flutter plugin name can differ from the library name.

On HarmonyOS, set `OHOS_SDK_HOME` to the native SDK directory containing `llvm` and `sysroot`. Build with the OHOS Flutter SDK. Check the release HAP for the Rust library under `libs/arm64-v8a/` or `libs/x86_64/`, according to the target ABI.

## Source and license

Calivene adapts [CargoKit](https://github.com/irondash/cargokit) by Matej Knopp. Retain the [license](LICENSE) when redistributing these files.
