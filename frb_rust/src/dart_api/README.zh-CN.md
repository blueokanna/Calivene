# Dart 动态链接 API

[English](README.md)

Calivene 使用本目录中的 [Dart SDK 运行时头文件](https://github.com/dart-lang/sdk/tree/main/runtime/include)。[dart_version.h](dart_version.h) 声明的动态链接 API 版本为 2.7。

[Dart_InitializeApiDL](dart_api_dl.c) 会拒绝主版本不同的虚拟机。次版本较低的虚拟机可能缺少部分新符号，调用前需确认这些符号可用。升级接口时请同步更新头文件与初始化代码，并保留 SDK 许可声明。
