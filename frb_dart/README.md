# Calivene Dart runtime

`calivene` provides the Dart runtime for bindings emitted by `calivene_codegen`. Applications initialize the generated entry point and import the generated API. Keep the Rust runtime, Dart runtime, and generator on the same Calivene release.

The runtime requires Dart 3.9.2 or later. HarmonyOS applications can package the Rust shared library with CargoKit or Native Assets. Both routes support ARM64 and x86-64. CargoKit requires Dart 3.11 or later on the build host. Native Assets requires Dart 3.10 or later for the build hook and a Flutter SDK that reports the OHOS target to the hook.

[Source build and verification](../README.md) · [简体中文](README.zh-CN.md) · [HarmonyOS integration](../website/docs/guides/miscellaneous/harmony-os.md)
