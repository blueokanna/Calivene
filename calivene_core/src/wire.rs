//! Typed binary payloads for Rust APIs that exchange bytes through the bridge.
//!
//! The application selects its own resource limits. This payload format can be
//! carried by a bridge byte-list parameter or result.

use nextjson::{NsonDeserialize, NsonSerialize};
pub use rustbinary::{Error, Result};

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

    /// Writes into caller-owned storage and returns the encoded byte count.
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

#[cfg(test)]
mod tests {
    use super::BinaryCodec;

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
