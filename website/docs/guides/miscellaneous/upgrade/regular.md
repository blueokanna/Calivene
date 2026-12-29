# Regular upgrades

Install the generator from the `calivene` package, then run generation from your project. Keep the generator and both runtimes on the same release.

```sh
cargo install calivene --locked --no-default-features --features codegen --bin calivene_codegen
calivene_codegen generate
```

If your project uses separate Rust packages or the old `#[calivene(...)]` macro, follow the [single-crate migration guide](single-crate.md) before regenerating.

## Migrating from 1.0.0 to 1.1.0

Build the CLI and both runtimes from the same revision. Regenerate both bindings and rebuild all native and WebAssembly artifacts, including cached worker bundles. The 1.1.0 generator calls new runtime methods for numeric vectors and list lengths. The SSE element count remains a signed 32-bit value in host byte order. Pointer-sized integers still occupy eight bytes on the wire.

Set `rust-version` to `1.89` or later and update pinned Rust toolchains before resolving dependencies. Migrate UTC instants, civil dates and times, and signed spans to their `calivene::tzcraft` equivalents. Existing `serde_json::Value` signatures can keep their application dependency and map to `Object?`. Review generated API changes for types that previously used opaque handles. [Time mappings](../../types/translatable/detailed/tzcraft.md)

Projects that disable default features must enable `wire-codecs` to use the portable payload codecs and NextJson. Test nested JSON, timestamps on both sides of the Unix epoch and idle stream cancellation. [SSE buffer ownership](../../types/translatable/zero-copy.md) · [Web stream limits](../../types/translatable/stream.md)
