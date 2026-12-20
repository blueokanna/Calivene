import 'package:calivene_hooks/calivene_hooks.dart';

void main() {
  const builder = CaliveneNativeAssetsBuilder(
    assetName: 'src/rust/frb_generated.io.dart',
    cratePath: 'rust',
    buildMode: CaliveneBuildMode.release,
    features: <String>[],
    assetRouting: <AssetRouting>[ToAppBundle()],
  );

  assert(builder.assetName.isNotEmpty);
}
