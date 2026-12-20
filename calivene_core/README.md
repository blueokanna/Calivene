# Calivene portable core

[简体中文](README.zh-CN.md)

`calivene_core` provides the payload codecs and time conversions shared by Calivene runtimes. It builds with `no_std` and `alloc` on Rust 1.88 or later. Owned fields, escaped JSON strings and temporary encoder storage can require an allocator.

## Payload limits

`BinaryCodec` uses the RustBinary tagged format. Configure the byte, collection, nesting, value and decode work limits for the message type. Use `encoded_len` to size caller-owned storage and `probe` to validate a complete frame before decoding it.

`JsonCodec` limits the document size in both directions and checks nesting depth during decoding. Its byte limit includes whitespace. Borrowed output must not outlive the input buffer. After either codec reports an encoding error, discard any partial output.

## Time precision

`TimeUnit` converts Tzcraft values to signed integers. Native CST, DCO and all SSE timestamps use microseconds. Web CST and DCO use milliseconds. Timestamps round down to the wire precision, including before the Unix epoch. Durations truncate toward zero. Civil fields are interpreted as UTC and a date maps to midnight UTC.

## Verification

Run from the workspace root with the target installed.

```sh
cargo +1.88.0 test --locked -p calivene_core
cargo +1.88.0 check --locked -p calivene_core --target thumbv6m-none-eabi
```
