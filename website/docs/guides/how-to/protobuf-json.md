# JSON and binary payloads

Use `flutter_rust_bridge::nextjson::Value` to pass JSON values directly through generated bindings. The Dart type is `Object?`, and the binding handles the JSON encoding and decoding. [NextJson values](../types/translatable/detailed/serde_json)

Use `String` when the application needs to preserve the incoming JSON text. Use `Vec<u8>` for binary formats such as Protobuf. Rust code can use `flutter_rust_bridge::wire::BinaryCodec` to encode typed RustBinary payloads into caller-provided buffers and decode them with explicit resource limits.
