# Pure Dart

The `calivene` runtime supports Dart without Flutter and requires Dart 3.10.0 or later. To try a working bridge, clone the repository and run the [minimal example](https://github.com/blueokanna/Calivene/tree/main/examples/dart_minimal). The checkout example requires Dart 3.13 or later for its development tooling.

```sh
cd examples/dart_minimal
dart pub get
dart run lib/main.dart
```

The [pure Dart test suite](https://github.com/blueokanna/Calivene/tree/main/examples/pure_dart) also runs without Flutter. These examples use the unpublished `calivene_internal` helpers from `tools/dev`. For a project that uses Dart build hooks, the published `calivene` package exposes `CaliveneNativeAssetsBuilder` through `package:calivene/native_assets.dart`. [Native Assets setup](../../manual/integrate/03-native-assets.md)
