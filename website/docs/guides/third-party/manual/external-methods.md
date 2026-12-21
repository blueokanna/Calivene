# External methods

:::info
Third-party packages can be converted automatically; only use the feature in this page when the automation is unwanted.
:::

For methods that are not defined in the `rust_input` folders in the current crate,
mark a metadata-only `impl` block with `frb: external`. Add `#[cfg(frb_expand)]` to include the block only during binding generation.

## Example

Suppose we have these in external crates:

```rust
pub struct MyExternalStruct {
    ...
}

impl MyExternalStruct {
    pub fn simple_external_method(&self) -> String {
        // ... some long implementations ...
    }
}
```

Then, we only need to repeat the function signatures in our main crate as follows:

```rust
#[cfg(frb_expand)]
#[cfg_attr(frb_expand, allow(reason = "frb: external"))]
impl MyExternalStruct {
    pub fn simple_external_method(&self) -> String {}
}
```

Remark: Just leave the function body empty (i.e. `{}`), no need to put anything there.

This feature is compatible with the [mirroring](../../types/translatable/external/diff-crate) feature as well.
