import 'package:calivene/native_assets.dart';

void main() {
  const builder = CaliveneNativeAssetsBuilder(
    assetName: 'src/rust/calivene_generated.io.dart',
    cratePath: 'rust',
    buildMode: CaliveneBuildMode.release,
    features: <String>[],
    assetRouting: <AssetRouting>[ToAppBundle()],
  );

  assert(builder.assetName.isNotEmpty);
}
