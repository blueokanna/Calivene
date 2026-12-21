# Run in build.rs

There are basically two approaches to execute the code generator.
The first and most evident approach is to directly execute the `calivene_codegen` in command line.

You can also call the generator from your project's `build.rs` so Cargo runs it with the build script. Add `calivene` as a build dependency with the `codegen` feature. Keep your bridge runtime dependency in `[dependencies]`.

```toml
[build-dependencies]
calivene = { version = "1", default-features = false, features = ["codegen"] }
```

Use `calivene::codegen` from the build script. To configure generator logging, import `calivene::utils::logs::configure_opinionated_logging`. [Build script example](https://github.com/blueokanna/Calivene/blob/main/frb_example/dart_build_rs/rust/build.rs)
