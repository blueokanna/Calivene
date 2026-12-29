# NextJson values

`calivene::nextjson::Value` maps to Dart's `Object?`. Its JSON values include `null`, `bool`, `num`, `String`, `List<dynamic>`, and `Map<String, dynamic>`. Numbers crossing the bridge are limited by Dart's JSON number representation.

## Example

```rust
use calivene::nextjson;

pub fn process_json(data: nextjson::Value) -> nextjson::Value {
    data
}
```

```dart
final result = await processJson(data: {'key': 'value', 'count': 42});
print(result); // {key: value, count: 42}
```

The bridge transfers JSON text and uses `jsonDecode` and `jsonEncode` on the Dart side.

Calivene 1.1.0 also maps `serde_json::Value` to `Object?` when the application depends on `serde_json`. Use the qualified name in bridge signatures. Both JSON libraries can appear in the same generated module. JSON `null` and an absent optional JSON value both map to Dart `null`. Use a separate presence field when that distinction matters.
