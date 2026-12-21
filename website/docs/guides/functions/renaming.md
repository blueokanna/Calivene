# Renaming functions

To customize the name on Dart side to be different from the name on Rust side, the `calivene: name = ...` can be used.

## Example

For example,

```rust
#[cfg_attr(calivene_expand, allow(reason = r#"calivene: name = "g""#))]
pub fn f() {}
```

will generate function named `g` on Dart side.
