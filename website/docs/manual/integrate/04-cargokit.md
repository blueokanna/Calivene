# Cargokit

calivene uses Cargokit for seamless integration of cargo build
with flutter applications and packages.

CargoKit is the default backend for `calivene_codegen create` and `calivene_codegen integrate`. Its build tool requires Dart 3.11 or later on the build host.
The [Native Assets](native-assets) backend is available through `--integration-backend native-assets`.

## Cargokit Details

Please refer to its documentation for how to use it.
The original GitHub repository is https://github.com/irondash/cargokit.
That repository has been archived; calivene now uses the fork maintained by the calivene team for template and submodule updates.
In addition, it has a companion blog about how to integrate it at https://matejknopp.com/post/flutter_plugin_in_rust_with_no_prebuilt_binaries/.

The following links may also be useful for customizations:

* Configuration: https://github.com/irondash/cargokit/blob/main/docs/architecture.md#configuring-cargokit
* Use precompiled binaries (instead of default compile-on-the-fly): https://github.com/irondash/cargokit/blob/main/docs/precompiled_binaries.md

For new projects that can require a recent Flutter/Dart SDK, consider the [Native Assets](native-assets) backend.
For existing projects, see [Migrate from Cargokit to Native Assets](migrate-cargokit-to-native-assets).
