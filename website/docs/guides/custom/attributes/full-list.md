# Full list of attributes

Use these options in `#[cfg_attr(calivene_expand, allow(reason = "calivene: ..."))]`. For example, write `#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]` for a synchronous Dart function. See the [metadata syntax](comments.md) for Cargo setup and examples.

* `calivene: dart2rust(..)`: Custom encoders/decoders.
* `calivene: dart_code = ..`: Inject extra Dart code.
* `calivene: default = ..`: Set default parameters.
* `calivene: external`: Mark external methods.
* `calivene: getter`: Mark function as Dart getter.
* `calivene: ignore`: Ignore the object annotated.
* `calivene: ignore_all`: Ignore all fields on the object annotated.
* `calivene: init`: Mark function to be executed at startup.
* `calivene: init_dart_code = ..`: Inject Dart code to be executed during startup.
* `calivene: mirror`: Manually mirror external types (can use auto mode instead).
* `calivene: name`: Rename the object.
* `calivene: non_eq`: Disable generating `equals`.
* `calivene: non_hash`: Disable generating `hashCode`.
* `calivene: non_opaque`: Mark object as non-opaque.
* `calivene: non_to_string`: Disable generating `toString` for a non-freezed struct.
* `calivene: opaque`: Mark object as opaque.
* `calivene: positional`: Generate positional instead of keyword arguments.
* `calivene: proxy`: Enable proxy feature.
* `calivene: rust2dart`: Custom encoders/decoders.
* `calivene: setter`: Mark function as Dart setter.
* `calivene: serialize`: Use SSE codec.
* `calivene: stream_dart_await`: Await stream execution before returning.
* `calivene: sync`: Generate synchronous function in Dart.
* `calivene: type_64bit_int`: Change how 64-bit integers are translated.

For a up-to-date full list of supported attributes, please refer to the `CaliveneAttribute`
of [this file](https://github.com/blueokanna/Calivene/blob/main/codegen/src/library/codegen/parser/mir/parser/attribute.rs)
(except that it is pascal case instead of snake case).
To know more details of each attribute, the search bar at top-right may be useful.
