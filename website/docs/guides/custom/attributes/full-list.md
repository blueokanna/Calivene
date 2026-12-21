# Full list of attributes

Use these options in `#[cfg_attr(frb_expand, allow(reason = "frb: ..."))]`. For example, write `#[cfg_attr(frb_expand, allow(reason = "frb: sync"))]` for a synchronous Dart function. See the [metadata syntax](comments.md) for Cargo setup and examples.

* `frb: dart2rust(..)`: Custom encoders/decoders.
* `frb: dart_code = ..`: Inject extra Dart code.
* `frb: default = ..`: Set default parameters.
* `frb: external`: Mark external methods.
* `frb: getter`: Mark function as Dart getter.
* `frb: ignore`: Ignore the object annotated.
* `frb: ignore_all`: Ignore all fields on the object annotated.
* `frb: init`: Mark function to be executed at startup.
* `frb: init_dart_code = ..`: Inject Dart code to be executed during startup.
* `frb: mirror`: Manually mirror external types (can use auto mode instead).
* `frb: name`: Rename the object.
* `frb: non_eq`: Disable generating `equals`.
* `frb: non_hash`: Disable generating `hashCode`.
* `frb: non_opaque`: Mark object as non-opaque.
* `frb: non_to_string`: Disable generating `toString` for a non-freezed struct.
* `frb: opaque`: Mark object as opaque.
* `frb: positional`: Generate positional instead of keyword arguments.
* `frb: proxy`: Enable proxy feature.
* `frb: rust2dart`: Custom encoders/decoders.
* `frb: setter`: Mark function as Dart setter.
* `frb: serialize`: Use SSE codec.
* `frb: stream_dart_await`: Await stream execution before returning.
* `frb: sync`: Generate synchronous function in Dart.
* `frb: type_64bit_int`: Change how 64-bit integers are translated.

For a up-to-date full list of supported attributes, please refer to the `FrbAttribute`
of [this file](https://github.com/blueokanna/Calivene/blob/main/frb_codegen/src/library/codegen/parser/mir/parser/attribute.rs)
(except that it is pascal case instead of snake case).
To know more details of each attribute, the search bar at top-right may be useful.
