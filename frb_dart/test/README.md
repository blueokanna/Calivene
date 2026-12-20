# Calivene runtime tests

[简体中文](README.zh-CN.md)

Run `dart pub get` and `dart test` from the [runtime package](../). To check serialization and native buffer lifetimes in isolation, run `dart test test/codec_sse_test.dart test/codec_dco_test.dart`. Browser tests require a browser supported by the Dart test runner. Native application packaging is covered by the [HarmonyOS device procedure](../../tools/manual_tests/ohos-device-smoke.md).
