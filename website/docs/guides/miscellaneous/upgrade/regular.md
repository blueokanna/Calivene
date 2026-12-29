# Regular upgrades

Install the generator from the `calivene` package, then run generation from your project. Keep the generator and both runtimes on the same release.

```sh
cargo install calivene --locked --no-default-features --features codegen --bin calivene_codegen
calivene_codegen generate
```

If your project uses separate Rust packages or the old `#[calivene(...)]` macro, follow the [single-crate migration guide](single-crate.md) before regenerating.

## Migrating from 1.0.0 to 1.1.0

Build the CLI and both runtimes from the same revision. Regenerate both bindings and rebuild all native and WebAssembly artifacts, including cached worker bundles. The 1.1.0 generator calls new runtime methods for numeric vectors and list lengths. The SSE element count remains a signed 32-bit value in host byte order. Pointer-sized integers still occupy eight bytes on the wire.

Existing applications can retain `serde_json::Value` and `chrono::DateTime<chrono::Utc>` in public signatures. Keep these dependencies in the application crate under their standard names. The generator recognizes `chrono::DateTime<Utc>` when `chrono::Utc` is imported. Bare `Value`, bare `DateTime` and other time zones do not select these conversions. Review generated API changes if a previous version exposed those types as opaque handles.

Check the [Chrono maintenance advisory](../../types/translatable/detailed/tzcraft.md) and audit the application lockfile. Test nested JSON, timestamps on both sides of the Unix epoch and cancellation while a stream is idle. The [SSE ownership rules](../../types/translatable/zero-copy.md) and [Web stream limits](../../types/translatable/stream.md) describe when storage is copied or released.
