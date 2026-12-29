# Measuring bridge performance

Measure a release build on the target device. Record the Calivene revision, device, SDK versions, codec, payload size and concurrency. Separate library initialization and the first call from steady-state samples. Report the median, tail latency, allocation count and peak resident memory for the same workload.

For byte buffers, benchmark synchronous and asynchronous calls separately. Verify the complete payload before timing. Distinguish a full Dart–Rust round trip from a decoder benchmark that only creates a view. Record both `lengthInBytes` and `buffer.lengthInBytes` for retained fields. Neither value measures process memory. See [typed list ownership](../types/translatable/zero-copy.md).

Calivene 1.1.0 processes fixed-width integer and floating-point vectors in bulk. Include small inputs, unaligned offsets and payloads larger than the processor cache in a benchmark. For generated code, report expansion, formatting and external tools separately when measuring changes to type analysis. A median of batch averages cannot establish individual request percentiles.

The dashboard displays available benchmark data. An empty dataset provides no evidence of throughput or memory savings.
