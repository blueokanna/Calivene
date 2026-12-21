# Dart dynamic linking API

[简体中文](README.zh-CN.md)

Calivene uses the [Dart SDK runtime headers](https://github.com/dart-lang/sdk/tree/main/runtime/include) in this directory. [dart_version.h](dart_version.h) specifies dynamic linking API version 2.7.

[Dart_InitializeApiDL](dart_api_dl.c) rejects a VM with a different major version. A VM with a lower minor version may omit newer symbols. Check availability before calling those functions. Keep the headers, initialization code and SDK license notices together when updating the interface.
