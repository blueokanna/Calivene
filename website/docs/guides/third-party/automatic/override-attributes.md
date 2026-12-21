# Override attributes

If the implementations of an external component (function/method/struct/enum/etc) is good,
and we only want to add some *attributes* to it,
then we only need to write down component name and new attributes inside our first-party package like below.

The rule is that:

* Put the code inside `src/third_party/{third-party-crate-name}/{path-to-the-module}`.
* For inherent methods, write the function name. The override can omit arguments and the return type.
* On every metadata-only `impl`, add `#[cfg(calivene_expand)]` so Rust includes the declaration during generation and excludes it during ordinary builds.

## Examples

### Example 1: Struct methods

Suppose we are interested in the `some_crate::hello::world::SomeStruct::method` method in third-party crate:

```rust
// This is code in third-party crate, we cannot modify it
pub struct SomeStruct {
    ...
}

impl SomeStruct {
    pub fn method(&self, a: String, b: Vec<i32>) -> f32 {
        ...
    }
}
```

Then, we can write down the following lines to make that method has synchronous Dart code:

```rust
// src/third_party/some_crate/hello/world/mod.rs
#[cfg(calivene_expand)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: external"))]
impl SomeStruct {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))] // <-- This attribute will be auto merged to third-party code
    pub fn method() {}
}
```

### Example 2: Trait definition methods

Support `SomeTrait` is a third party trait, then again we can do something like above.

```rust
#[cfg(calivene_expand)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: external"))]
impl SomeTrait {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn method() {}
}
```

### Example 3: Trait implementation methods

Suppose we have third party `SomeTrait` and `SomeStruct` implementing it.
Then, to override the implementation method, we can do:

```rust
#[cfg(calivene_expand)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: external"))]
impl MyTrait for MyStruct {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    fn method(a: i32, b: String) -> Vec<f64> {}
}
```

Note that, currently, we have to specify the function parameters (but still no need to have a body).
This syntax may be simplified (i.e. no need to specify) in the future,
and may not follow semantics versioning.

## Remark on `pub use`

`calivene` understands syntax like `pub use something::*` and `pub use another::Thing`.
Therefore, if a struct in third party code is defined non-publicly but then re-exported as public using such `pub use` grammar,
`calivene` will consider that type to be in the latter module.
