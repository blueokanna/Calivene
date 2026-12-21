# Ignoring things

The `calivene: ignore` (or equivalently, `/// calivene:ignore`) can be put on things to ignore them.

To ignore a `mod` (module), we can only use the latter syntax because Rust grammar does not support the former yet.

To see extra approaches to ignore functions, please refer to [this page](../functions/ignoring).

## Example

```rust
#[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
pub struct ThisStructWillBeIgnore;

#[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
pub fn this_function_will_be_ignored() {}

/// calivene:ignore
mod this_submodule_will_be_ignored;
```
