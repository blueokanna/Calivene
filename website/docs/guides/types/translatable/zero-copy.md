# Typed list ownership

The Dart VM can receive [external typed data](https://github.com/dart-lang/sdk/blob/6fcd15c1aa024bd42056487374a146be492277a2/runtime/include/dart_native_api.h#L93) through `Dart_PostCObject`. A view can avoid a copy during Dart decoding. The complete call can still allocate and copy data while encoding, transporting or constructing an owned Rust vector.

| SSE result | Storage used by Dart |
| --- | --- |
| Synchronous call | Copy before releasing native memory |
| Asynchronous field with an unaligned byte offset | Aligned copy |
| Asynchronous field at most 1/16 of a backing store of at least 64 KiB | Independent copy |
| Other aligned asynchronous fields | View into the received message |

Offsets and lengths are relative to the received view. The retention threshold uses the entire backing allocation. For example, retaining a two-byte field from a one-mebibyte message retains two bytes of typed storage after the other views are discarded. Use `Uint8List.fromList` when a consumer requires an independent mutable snapshot.
