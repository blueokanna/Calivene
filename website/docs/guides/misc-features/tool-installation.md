# Tool installation

`calivene_codegen` automatically installs missing tools when needed
(`cargo-expand` for code generation, and `wasm-pack` and `wasm-bindgen-cli` for web builds).
When `wasm-pack` is missing, `build-web` installs version `0.15.2` with its lockfile using the selected WebAssembly Rust toolchain. Set `CALIVENE_WASM_TOOLCHAIN` to use a specific nightly.

If you manage your toolchain yourself (for example, with `mise` or in Docker),
pass `--skip-tool-install` to report missing tools instead of installing them:

```shell
calivene_codegen generate --skip-tool-install
```

The flag is also available for web builds:

```shell
calivene_codegen build-web --skip-tool-install
```

Install the required tools yourself and ensure they are available on `PATH` before running these commands.
