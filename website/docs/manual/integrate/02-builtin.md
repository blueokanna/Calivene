# calivene_codegen create/integrate command

As is seen in the [overview](overview) and [quickstart](../../quickstart),
this command automatically adds the selected integration backend and calivene-needed code into any Flutter project you specify.

Remark: Currently, the Cargokit source code has to be copied into the target repository,
as is [suggested officially](https://matejknopp.com/post/flutter_plugin_in_rust_with_no_prebuilt_binaries/).

## Integration backend

The `create` and `integrate` commands accept `--integration-backend <BACKEND>`.
The default backend is `cargokit`.
The `native-assets` backend uses Dart/Flutter build hooks and `package:calivene/native_assets.dart` to build Rust as a bundled code asset.
For the source checkout, run one of the following from `Calivene/examples/`.

```bash
calivene_codegen create my_app --local --skip-fvm-install --integration-backend cargokit
calivene_codegen create my_app --local --skip-fvm-install --integration-backend native-assets
```

For an existing Flutter app directly under `Calivene/examples/`, run the command from the app root.

```bash
calivene_codegen integrate --local --skip-fvm-install --integration-backend native-assets
```

CargoKit requires Dart 3.11 or later on the build host. Native Assets requires Dart 3.10.0 or later and a Flutter/Dart SDK that supports build hooks and code assets. Check the SDK constraints of the generated project as well.

## Platform selection

The `create` and `integrate` commands accept `--platforms <PLATFORMS>` to control which Flutter platforms should receive scaffold. When `--platforms` is omitted, calivene follows the current Flutter toolchain: ordinary upstream Flutter projects do not receive HarmonyOS/OHOS scaffold, while OHOS-enabled Flutter toolchains may receive OHOS scaffold automatically.

To force OHOS scaffold even when generating on a non-OHOS Flutter toolchain, pass a platform list containing `ohos`, for example `--platforms android,ios,linux,macos,windows,ohos`.

:::info
The `native-assets` backend is available through `--integration-backend native-assets`.
:::
