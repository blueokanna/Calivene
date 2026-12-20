# NextJson values

`flutter_rust_bridge::nextjson::Value` maps to Dart's `Object?`. Its JSON values include `null`, `bool`, `num`, `String`, `List<dynamic>`, and `Map<String, dynamic>`. Numbers crossing the bridge are limited by Dart's JSON number representation.

## Example

```rust
use flutter_rust_bridge::nextjson;

pub fn process_json(data: nextjson::Value) -> nextjson::Value {
    data
}
```

```dart
final result = await processJson(data: {'key': 'value', 'count': 42});
print(result); // {key: value, count: 42}
```

The bridge transfers JSON text and uses `jsonDecode` and `jsonEncode` on the Dart side.
