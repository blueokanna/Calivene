# Specify attributes and comments

Add `#[cfg_attr(frb_expand, allow(reason = "frb: ..."))]` to an item, field, or parameter to customize its bindings. Calivene enables `frb_expand` during Rust expansion. Declare the cfg in your [Cargo lint settings](../../miscellaneous/upgrade/single-crate.md#migrate-annotations).

```rust
#[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
pub fn get_count() -> u32 {
    42
}
```

For options that can be written as a doc comment, use `/// calivene:...`. This form also works on module declarations.

```rust
/// calivene:ignore
pub fn f() {}
```

Metadata-only external declarations also need `#[cfg(frb_expand)]`. State marked with `frb: ui_state` needs an explicit base field and setter. [External methods](../../third-party/manual/external-methods.md) · [Rust UI utilities](../../misc-features/rust-ui-utilities.md)

