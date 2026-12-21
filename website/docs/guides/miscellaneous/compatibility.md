# Compatibility and versioning

Keep the Dart `calivene` package and the Rust `calivene` package on the same release. The Rust package supplies both the runtime and, with the `codegen` feature, the `calivene_codegen` executable. Generated bindings rely on the runtime APIs for their release, so regenerate bindings after upgrading. [Single-crate migration guide](upgrade/single-crate.md)

Some APIs, especially `Handler` implementations with many generic parameters, may change in a minor release when their documentation says so.
