# Date and time with Tzcraft

Use qualified types from `flutter_rust_bridge::tzcraft` in bridge signatures.

| Rust | Dart |
| --- | --- |
| `tzcraft::Ticks` | `DateTime` in UTC |
| `tzcraft::CivilDateTime` | `DateTime` using UTC for the civil fields |
| `tzcraft::Date` | `DateTime` at midnight UTC |
| `tzcraft::Duration` | `Duration` |

```rust
use flutter_rust_bridge::tzcraft;

pub fn echo_time(value: Option<tzcraft::Ticks>) -> Option<tzcraft::Ticks> {
    value
}
```

Convert returned instants to local time with Dart's `toLocal()`. Include an explicit offset field if the API needs to preserve an input offset. Native codecs and SSE transfer microseconds. CST and DCO use milliseconds on Web.
