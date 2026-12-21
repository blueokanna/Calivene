# Expanding macros

This library automatically handles macros inside your code. For example, support you calls a macro that will generate a struct, then even if that struct is not in the code directly, this library can understand it.

The implementation is as follows: To produce code for types or functions that are generated through macros, it is necessary to first expand the code before it is parsed. This is done by invoking [cargo-expand](https://crates.io/crates/cargo-expand), a tool that expands all macros, resulting in code that can then be parsed.

Calivene enables `calivene_expand` for this step so it can read conditional [Calivene metadata](../custom/attributes/comments.md) and external declarations.

When `build.rs` calls the generator, `cargo-expand` can invoke a nested Cargo build. Calivene skips repeat generation inside that nested build. Set up the generator as a build dependency to use this workflow. [Run in build.rs](../misc-features/build-rs.md)
