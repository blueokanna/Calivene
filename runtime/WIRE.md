# Calivene wire contracts

[简体中文](WIRE.zh-CN.md)

The minimum compiler is Rust 1.89. Cargo features determine which capabilities are available.

| Features with defaults disabled | Capabilities | Requirements |
| --- | --- | --- |
| None | Tzcraft time types, calendar arithmetic and `wire::TimeUnit` conversions | `core` |
| `wire-codecs` | `BinaryCodec`, `JsonCodec` and the NextJson re-export | `core` and `alloc` |
| `wall-clock` | `wire::utc_now` on native and browser targets | A platform clock and `std` |
| `runtime` or `codegen` | FFI runtime or generator, including the payload codecs | `std` |

Owned fields, escaped JSON strings and temporary encoder storage can allocate. On bare metal, construct `Ticks` from the time supplied by the board or application.

## Payload limits

`BinaryCodec` uses the RustBinary tagged format. Configure the byte, collection, nesting, value and decode work limits for the message type. Use `encoded_len` to size caller-owned storage and `probe` to validate a complete frame before decoding it.

`JsonCodec` limits the document size in both directions and checks nesting depth during decoding. Its byte limit includes whitespace. Borrowed output must not outlive the input buffer. After either codec reports an encoding error, discard any partial output.

## Time precision

`TimeUnit` converts Tzcraft values to signed integers. Native CST, DCO and all SSE timestamps use microseconds. Web CST and DCO use milliseconds. Timestamps round down to the wire precision, including before the Unix epoch. Durations truncate toward zero. Civil fields are interpreted as UTC and a date maps to midnight UTC. Calendar values outside Dart's inclusive range of ±100,000,000 days from the Unix epoch are rejected at wire precision. SSE preserves separate milliseconds and microsecond remainders on Dart2JS when an epoch's microseconds exceed the exact integer range of a JavaScript number.

Use `Ticks` for UTC instants, `CivilDateTime` for calendar fields, `Date` for a calendar day and `Duration` for a signed elapsed span. Store named zone identifiers separately when the application needs to reconstruct a Tzcraft `Zoned` value. The Dart `DateTime` mapping carries the instant. OS scheduling APIs that take unsigned intervals accept `core::time::Duration` through `tzcraft::Duration::to_std()`. A wall-clock instant can move with system clock adjustments. Use the platform monotonic clock for deadlines and latency measurements.

## Generated bindings in 1.1.0

The following rules apply to generated bridges with the `runtime` feature. The portable codecs above have separate budgets.

| Contract | Behavior |
| --- | --- |
| Numeric SSE vectors | A native-endian signed 32-bit element count precedes the payload. Fixed-width integers and floats use contiguous bytes. `usize` and `isize` occupy eight bytes per element on all targets. |
| General SSE lists | Each count is bounded by the remaining payload bytes plus 65,536. The sum of counts is bounded by the input length in bytes plus 65,536. Rust reserves at most 64 KiB of element storage initially and grows as decoding proceeds. |
| Typed SSE fields | Synchronous calls copy results. Asynchronous decoding copies unaligned fields and fields at most 1/16 of a backing allocation of at least 64 KiB. Other aligned fields may share storage. |
| Ordered Web streams | Each port tracks up to 1,024 producers and queues at most 4,096 out-of-order frames. Queued payloads share a budget of 1,048,576 values and 64 MiB. Each typed view counts its full backing store and each string costs two bytes per UTF-16 code unit. The maximum nesting depth is 128. |

Large lists of zero-byte records can exceed the new decoding budget. Split them across messages or send the count explicitly. Stream limit violations report `FormatException` and close the port. Browser event queues, object overhead and paused consumers are outside the reorder budget.

Dropping the Rust future for a Dart callback removes its pending response from the default handler. Dart code already running may still finish. A rejected post raises a transport panic in the invoking task. A successful post does not guarantee a reply. Applications that need a deadline must apply one to the future.

### Migration and measurement

The generator diagnoses cycles in local type aliases. When resolving an alias, the parser limits substitution to 64 steps per path and 65,536 copied type nodes across the expansion. A copied subtree may contain at most 64 nested type levels. Replace deeply nested compositions with named records if they exceed these limits.

Migrate public Rust time signatures to qualified Tzcraft types before regenerating. To preserve subsecond precision when importing existing timestamps, use signed epoch seconds and a nonnegative nanosecond remainder with `Ticks::from_timestamp`. For portability with default features disabled, enable `wire-codecs` if the application uses `BinaryCodec`, `JsonCodec` or the NextJson re-export. Regenerate both sides with the matching CLI and rebuild the application.

Existing `serde_json::Value` signatures use the application's `serde_json` dependency. `calivene::nextjson::Value` remains available alongside it. JSON `null` and an absent optional JSON value both map to Dart `null`.

For performance measurements, verify all returned bytes before timing, warm up the bridge and measure synchronous and asynchronous calls separately. Report batch size, number of independent processes, compiler versions and target. Track view length and backing storage separately. A decoder-only measurement omits transport and scheduling costs.

## Verification

Run from the workspace root with the target installed.

```sh
cargo +1.89.0 test --locked --no-default-features --features wire-codecs --lib
cargo +1.89.0 build --locked --release --target thumbv6m-none-eabi --manifest-path tools/dev/integration_test/fixtures/no_std_time/Cargo.toml
cargo +1.89.0 check --locked --no-default-features --features wire-codecs --target thumbv6m-none-eabi
```
