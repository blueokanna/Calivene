# Measuring bridge performance

Measure a release build on the target device. Record the Calivene revision, device, SDK versions, codec, payload size and concurrency. Separate library initialization and the first call from steady-state samples. Report the median, tail latency, allocation count and peak resident memory for the same workload.

For byte buffers, benchmark synchronous and asynchronous calls separately. An asynchronous view may retain its backing buffer. Copying a small slice can reduce retained memory when a large message would otherwise stay live.

The dashboard displays available benchmark data. An empty dataset provides no evidence of throughput or memory savings.
