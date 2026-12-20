# Calivene 运行时测试

[English](README.md)

在[运行时包目录](../)执行 `dart pub get` 和 `dart test`。单独验证序列化与原生缓冲区的生命周期时，执行 `dart test test/codec_sse_test.dart test/codec_dco_test.dart`。

浏览器测试需要 Dart 测试框架支持的浏览器。HarmonyOS 应用的签名、安装和调用验证见[设备测试流程](../../tools/manual_tests/ohos-device-smoke.md)。
