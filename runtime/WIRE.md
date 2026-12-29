# Calivene wire contracts

[简体中文](WIRE.zh-CN.md)

`calivene::wire` provides payload codecs and time conversions. With default features disabled, `calivene::wire`, `calivene::nextjson`, and `calivene::tzcraft` are available with `no_std` and `alloc` on Rust 1.88 or later. Owned fields, escaped JSON strings and temporary encoder storage can require an allocator.

## Payload limits

`BinaryCodec` uses the RustBinary tagged format. Configure the byte, collection, nesting, value and decode work limits for the message type. Use `encoded_len` to size caller-owned storage and `probe` to validate a complete frame before decoding it.

`JsonCodec` limits the document size in both directions and checks nesting depth during decoding. Its byte limit includes whitespace. Borrowed output must not outlive the input buffer. After either codec reports an encoding error, discard any partial output.

## Time precision

`TimeUnit` converts Tzcraft values to signed integers. Native CST, DCO and all SSE timestamps use microseconds. Web CST and DCO use milliseconds. Timestamps round down to the wire precision, including before the Unix epoch. Durations truncate toward zero. Civil fields are interpreted as UTC and a date maps to midnight UTC.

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

Regenerate Rust and Dart bindings with the matching CLI and rebuild the application. Existing applications can use `serde_json::Value` alongside `calivene::nextjson::Value` and `chrono::DateTime<chrono::Utc>` alongside `calivene::tzcraft::Ticks`. The application supplies `serde_json` and `chrono` under their standard crate names. An imported `chrono::Utc` permits `chrono::DateTime<Utc>`. Bare `Value`, bare `DateTime` and other zones do not select these conversions. JSON `null` and an absent optional JSON value both map to Dart `null`.

RustSec lists `chrono` as unmaintained in [RUSTSEC-2026-0543](https://rustsec.org/advisories/RUSTSEC-2026-0543.html). The mapping supports migration of existing signatures. Check the application lockfile independently. The generated Rust code requires `DateTime::from_timestamp_micros` for SSE and `DateTime::from_timestamp` for CST. New APIs can use `calivene::tzcraft::Ticks` for UTC instants without adding `chrono`.

For performance measurements, verify all returned bytes before timing, warm up the bridge and measure synchronous and asynchronous calls separately. Report batch size, number of independent processes, compiler versions and target. Track view length and backing storage separately. A decoder-only measurement omits transport and scheduling costs.

## Verification

Run from the workspace root with the target installed.

```sh
cargo test --locked --no-default-features --lib
cargo +1.88.0 check --locked --no-default-features --target thumbv6m-none-eabi
```
