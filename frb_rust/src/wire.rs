//! Portable bridge conversions and bounded payloads for byte-list parameters and results.
//!
//! The codecs work with `no_std` + `alloc`. A borrowed decode can reference the
//! input directly. Owned fields, escaped JSON strings and encoder scratch space
//! may still require an allocator.
#![forbid(unsafe_code)]

mod time;

use nextjson::{NsonDeserialize, NsonSerialize};
pub use rustbinary::{Error, Probe, Result};
pub use time::TimeUnit;

/// Standard RustBinary tagged format with explicit per-message decode limits.
#[derive(Clone, Copy, Debug)]
pub struct BinaryCodec(rustbinary::Config);

impl BinaryCodec {
    /// Caps bytes, collection elements, nesting depth, values and decode work.
    pub const fn new(
        bytes: u64,
        collection_elements: u64,
        nesting_depth: usize,
        values: u64,
        work: u64,
    ) -> Self {
        Self(
            rustbinary::Config::standard()
                .with_limit(bytes)
                .with_collection_limit(collection_elements)
                .with_depth_limit(nesting_depth)
                .with_value_limit(values)
                .with_decode_work_limit(work),
        )
    }

    /// Counts bytes without retaining the payload, for sizing a destination buffer.
    pub fn encoded_len<T: NsonSerialize + ?Sized>(self, value: &T) -> Result<usize> {
        usize::try_from(self.0.serialized_size(value)?)
            .map_err(|_| Error::IntegerOverflow { target: "usize" })
    }

    /// Checks one complete frame against the configured limits without building a value.
    pub fn probe(self, input: &[u8]) -> Result<Probe> {
        self.0.probe(input)
    }

    /// Writes into caller-owned storage and returns the encoded byte count.
    /// On error the output may contain a partial value.
    pub fn encode_into<T: NsonSerialize + ?Sized>(
        self,
        output: &mut [u8],
        value: &T,
    ) -> Result<usize> {
        self.0.serialize_into_slice(output, value)
    }

    /// Decodes one complete value. Borrowing types can reference `input`.
    pub fn decode<'input, T: NsonDeserialize<'input>>(self, input: &'input [u8]) -> Result<T> {
        self.0.deserialize(input)
    }
}

/// Compact NextJson text with a byte limit in both directions and a decode depth limit.
#[derive(Clone, Copy, Debug)]
pub struct JsonCodec {
    bytes: usize,
    decode_depth: u32,
}

impl JsonCodec {
    /// Limits the full document, including whitespace. Decoded allocations depend on `T`.
    pub const fn new(bytes: usize, decode_depth: u32) -> Self {
        Self {
            bytes,
            decode_depth,
        }
    }

    /// Writes JSON into caller storage. Discard any partial output on error.
    pub fn encode_into<T: NsonSerialize + ?Sized>(
        self,
        output: &mut [u8],
        value: &T,
    ) -> nextjson::Result<usize> {
        self.encode_to(output, value)
    }

    /// Streams compact JSON to a NextJson sink, checking the byte limit before each write.
    /// NextJson may still buffer individual tokens internally.
    pub fn encode_to<T: NsonSerialize + ?Sized>(
        self,
        output: impl nextjson::Write,
        value: &T,
    ) -> nextjson::Result<usize> {
        let mut writer = LimitedWriter {
            output,
            remaining: self.bytes,
        };
        nextjson::to_writer(&mut writer, value)?;
        Ok(self.bytes - writer.remaining)
    }

    /// Decodes exactly one document. Unescaped strings can borrow the input.
    pub fn decode<'input, T: NsonDeserialize<'input>>(
        self,
        input: &'input [u8],
    ) -> nextjson::Result<T> {
        if input.len() > self.bytes {
            return Err(nextjson::Error::custom("JSON byte limit exceeded"));
        }
        let config = nextjson::DecodeConfig::new().max_depth(self.decode_depth);
        let mut decoder = nextjson::Decoder::with_config(input, config);
        let value = T::nextdecode(&mut decoder)?;
        decoder.end()?;
        Ok(value)
    }
}

struct LimitedWriter<W> {
    output: W,
    remaining: usize,
}

impl<W: nextjson::Write> nextjson::Write for LimitedWriter<W> {
    fn write_all(&mut self, bytes: &[u8]) -> nextjson::Result<()> {
        if bytes.len() > self.remaining {
            return Err(nextjson::Error::custom("JSON byte limit exceeded"));
        }
        self.output.write_all(bytes)?;
        self.remaining -= bytes.len();
        Ok(())
    }

    fn flush(&mut self) -> nextjson::Result<()> {
        self.output.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::{BinaryCodec, Error, JsonCodec};

    #[test]
    fn sizes_and_probes_binary_before_allocating_owned_fields() {
        let codec = BinaryCodec::new(128, 16, 8, 16, 128);
        let value = ("sensor", [1_u32, 2, 3]);
        let mut output = [0; 64];
        let size = codec.encoded_len(&value).unwrap();
        assert!(matches!(
            codec.encode_into(&mut output[..size - 1], &value),
            Err(Error::BufferTooSmall { required, .. }) if required == size
        ));
        assert_eq!(
            codec.encode_into(&mut output[..size], &value).unwrap(),
            size
        );
        let frame = &output[..size];
        let probe = codec.probe(frame).unwrap();
        assert_eq!(probe.bytes(), size);
        assert_eq!(probe.max_collection_len(), 3);
        assert_eq!(probe.depth(), 2);
        assert_eq!(codec.decode::<(&str, [u32; 3])>(frame).unwrap(), value);
        assert!(codec.probe(&output[..size + 1]).is_err());
        assert!(codec.probe(&frame[..size - 1]).is_err());
        for restricted in [
            BinaryCodec::new(128, 2, 8, 16, 128),
            BinaryCodec::new(128, 16, 1, 16, 128),
            BinaryCodec::new(128, 16, 8, 2, 128),
            BinaryCodec::new(128, 16, 8, 16, 1),
        ] {
            assert!(restricted.probe(frame).is_err());
            assert!(restricted.decode::<(&str, [u32; 3])>(frame).is_err());
        }
    }

    #[test]
    fn json_borrows_from_a_bounded_complete_document() {
        let codec = JsonCodec::new(8, 1);
        let mut output = [0xaa; 12];
        let len = codec.encode_into(&mut output, &("ok", 7)).unwrap();
        assert_eq!(&output[..len], br#"["ok",7]"#);
        assert_eq!(&output[len..], &[0xaa; 4]);
        let (text, number): (&str, u8) = codec.decode(&output[..len]).unwrap();
        assert_eq!((text, number), ("ok", 7));
        assert_eq!(text.as_ptr(), output[2..].as_ptr());
        assert!(codec.encode_into(&mut output, &("ok", 77)).is_err());
        assert!(codec.decode::<u8>(b"1        ").is_err());
        assert!(codec.decode::<u8>(b"1 2").is_err());
        assert!(codec.decode::<[[u8; 1]; 1]>(b"[[1]]").is_err());
    }

    #[test]
    fn borrows_string_from_the_caller_buffer() {
        let codec = BinaryCodec::new(128, 16, 8, 16, 128);
        let mut output = [0u8; 32];
        let length = codec.encode_into(&mut output, "Calivene").unwrap();
        let input = &output[..length];
        let decoded: &str = codec.decode(input).unwrap();
        assert_eq!(decoded, "Calivene");
        assert_eq!(decoded.as_ptr(), input[length - decoded.len()..].as_ptr());
        assert!(codec.decode::<&str>(&output[..length + 1]).is_err());
        assert!(
            BinaryCodec::new(2, 16, 8, 16, 128)
                .decode::<&str>(input)
                .is_err()
        );
    }
}
