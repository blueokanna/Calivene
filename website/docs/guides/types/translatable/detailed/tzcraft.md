# Date and time with Tzcraft

Use qualified types from `calivene::tzcraft` in bridge signatures.

| Rust | Dart |
| --- | --- |
| `tzcraft::Ticks` | `DateTime` in UTC |
| `tzcraft::CivilDateTime` | `DateTime` using UTC for the civil fields |
| `tzcraft::Date` | `DateTime` at midnight UTC |
| `tzcraft::Duration` | `Duration` |

Use `Ticks::from_timestamp(seconds, nanos)` when importing timestamps from an existing API. Pass signed Unix seconds and a nanosecond remainder between 0 and 999,999,999. Preserve a zone identifier separately when the application needs the original zone's rules. An offset alone identifies the local time for that instant.

```rust
use calivene::tzcraft;

pub fn echo_time(value: Option<tzcraft::Ticks>) -> Option<tzcraft::Ticks> {
    value
}
```

Convert returned instants for display with Dart's `toLocal()`. SSE and native CST/DCO transfer microseconds. Web CST/DCO transfers milliseconds. Timestamps round down and durations truncate toward zero at the selected wire precision. Dart2JS SSE transports the microsecond remainder even outside the exact integer range of a JavaScript number.

With default features disabled, Tzcraft's core operations and Calivene's wire time conversions require no global allocator. Enable `wall-clock` to call `calivene::wire::utc_now()` on native platforms and in browsers. Embedded callers provide time from their own clock. Pass unsigned intervals to OS scheduling APIs using `tzcraft::Duration::to_std()`.
