# Rust-GUI-via-Flutter Utilities

If you want to use Flutter as GUI of Rust,
please refer to the article in https://cjycode.com/posts/rust-ui-flutter/,
which contains background, pros, cons, tutorial, examples, etc.

Firstly, this is just one of the infinitely many approaches to let Flutter be the GUI of Rust,
and you are free to choose whatever other approaches that suits your need.

The article uses an earlier annotation syntax. In current Calivene, mark the state struct with `calivene: ui_state` and mutating methods with `calivene: ui_mutation`. You can put `calivene: ui_mutation` on an `impl` block to mark all methods in that block. Calls through the generated bindings notify Flutter so it can refresh the UI. These utilities are experimental and may change in a minor release.

Declare the `base_state` field and the public `set_base_state` method in your own Rust code. Initialize `base_state` when constructing the state.

```rust
#[cfg_attr(calivene_expand, allow(reason = "calivene: ui_state"))]
pub struct Counter {
    pub count: i32,
    pub(crate) base_state: crate::calivene_generated::BaseRustState,
}

impl Counter {
    pub fn new() -> Self {
        Self {
            count: 0,
            base_state: Default::default(),
        }
    }

    pub fn set_base_state(&mut self, base_state: crate::calivene_generated::BaseRustState) {
        self.base_state = base_state;
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: ui_mutation"))]
    pub fn increment(&mut self) {
        self.count += 1;
    }
}
```

See the [Rust UI counter](https://github.com/blueokanna/Calivene/tree/main/examples/rust_ui_counter) for the complete example.
