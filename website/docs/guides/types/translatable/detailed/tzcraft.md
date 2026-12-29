# Date and time with Tzcraft

Use qualified types from `calivene::tzcraft` in bridge signatures.

| Rust | Dart |
| --- | --- |
| `tzcraft::Ticks` | `DateTime` in UTC |
| `tzcraft::CivilDateTime` | `DateTime` using UTC for the civil fields |
| `tzcraft::Date` | `DateTime` at midnight UTC |
| `tzcraft::Duration` | `Duration` |
| `chrono::DateTime<chrono::Utc>` | `DateTime` in UTC |

The Chrono conversion uses the application's dependency on `chrono`. With `chrono::Utc` imported, `chrono::DateTime<Utc>` is also supported. Use the fully qualified form to avoid ambiguity. The mapping does not preserve a named time zone or a sub-microsecond remainder.

RustSec lists `chrono` as unmaintained in [RUSTSEC-2026-0543](https://rustsec.org/advisories/RUSTSEC-2026-0543.html). Audit the application lockfile when retaining this signature. For new APIs, `calivene::tzcraft::Ticks` represents UTC instants without adding `chrono`.

```rust
use calivene::tzcraft;

pub fn echo_time(value: Option<tzcraft::Ticks>) -> Option<tzcraft::Ticks> {
    value
}
```

Convert returned instants to local time with Dart's `toLocal()`. Include an explicit offset field if the API needs to preserve an input offset. Native codecs and SSE transfer microseconds. CST and DCO use milliseconds on Web.
