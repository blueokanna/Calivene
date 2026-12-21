# Trait implementations

The `impl A for B` is supported, and is translated to a `class B implements A`.
In addition, the methods inside this `impl` block will also be converted automatically.

## Unignore a function

Some trait implementations are ignored by default to avoid generating meaningless things to Dart side such as `clone` and `deref`.
To include an ignored method, annotate it with `#[cfg_attr(calivene_expand, allow(reason = "calivene: unignore"))]`. Other Calivene metadata, such as `calivene: sync`, also marks the method for generation.

## Example

For example, suppose we write down:

```rust
impl MyTrait for MyStruct {
    fn f(&self, a: String) -> i32 { ... }
}
```

Then, the generated `MyStruct` class will be like:

```dart
class MyStruct implements MyTrait {
    ...
    int f(String a) => ...;
}
```

Therefore, the trait can act as an "interface" or an "abstract class" in the Dart world.
