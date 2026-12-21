# Regular upgrades

Install the generator from the `calivene` package, then run generation from your project. Keep the generator and both runtimes on the same release.

```sh
cargo install calivene --locked --no-default-features --features codegen --bin calivene_codegen
calivene_codegen generate
```

If your project uses separate Rust packages or the old `#[calivene(...)]` macro, follow the [single-crate migration guide](single-crate.md) before regenerating.
