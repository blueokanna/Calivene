use super::{BaseCodec, Rust2DartMessageTrait};
use crate::generalized_isolate::IntoDart;
use crate::handler::error::error_to_string;
use crate::platform_types::{DartAbi, PlatformGeneralizedUint8ListPtr, WireSyncRust2DartSse};
use crate::rust2dart::action::Rust2DartAction;
use crate::{nextjson, wire};
use byteorder::WriteBytesExt;
use std::any::Any;
use std::backtrace::Backtrace;
use std::io::Cursor;

#[cfg(target_family = "wasm")]
fn web_bytes(value: wasm_bindgen::JsValue) -> js_sys::Uint8Array {
    use wasm_bindgen::JsCast;
    // Reuse a typed array directly and retain the constructor's ArrayBuffer support.
    value
        .dyn_into()
        .unwrap_or_else(|value| js_sys::Uint8Array::new(&value))
}

/// Codec that does a simple serialization
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SseCodec;

impl BaseCodec for SseCodec {
    type Message = Rust2DartMessageSse;

    fn encode_panic(error: &Box<dyn Any + Send>, backtrace: &Option<Backtrace>) -> Self::Message {
        let msg = error_to_string(error, backtrace);
        Self::encode(Rust2DartAction::Panic, |serializer| {
            serializer
                .write_bytes(msg.as_bytes())
                .expect("invalid SSE panic message");
        })
    }

    fn encode_close_stream() -> Self::Message {
        Self::encode(Rust2DartAction::CloseStream, |_| {})
    }
}

impl SseCodec {
    // Only to be used by generated code, thus hidden in doc
    #[doc(hidden)]
    pub fn encode(
        result_code: Rust2DartAction,
        data_fn: impl FnOnce(&mut SseSerializer),
    ) -> Rust2DartMessageSse {
        let mut serializer = SseSerializer::new();
        (serializer.cursor).write_u8(result_code as _).unwrap();
        data_fn(&mut serializer);
        Rust2DartMessageSse(serializer.cursor.into_inner())
    }
}

pub struct Rust2DartMessageSse(Vec<u8>);

impl Rust2DartMessageTrait for Rust2DartMessageSse {
    type WireSyncRust2DartType = WireSyncRust2DartSse;

    fn simplest() -> Self {
        Self(vec![])
    }

    fn into_dart_abi(self) -> DartAbi {
        self.0.into_dart()
    }

    unsafe fn from_raw_wire_sync(raw: Self::WireSyncRust2DartType) -> Self {
        #[cfg(not(target_family = "wasm"))]
        {
            let WireSyncRust2DartSse { ptr, len } = raw;
            Self(unsafe { crate::for_generated::vec_from_leak_ptr(ptr, len) })
        }

        #[cfg(target_family = "wasm")]
        Self(web_bytes(raw).to_vec())
    }

    fn into_raw_wire_sync(self) -> Self::WireSyncRust2DartType {
        #[cfg(not(target_family = "wasm"))]
        {
            let (ptr, len) = crate::for_generated::into_leak_vec_ptr(self.0);
            WireSyncRust2DartSse { ptr, len }
        }

        #[cfg(target_family = "wasm")]
        return <js_sys::Uint8Array>::from(self.0.as_slice()).into();
    }
}

#[derive(Debug)]
pub struct Dart2RustMessageSse {
    vec: Vec<u8>,
    data_len: i32,
}

impl Dart2RustMessageSse {
    /// # Safety
    ///
    /// On native targets `ptr` and `rust_vec_len` must describe a matching bridge
    /// allocation returned exactly once. Web callers pass a JavaScript Uint8Array.
    #[allow(unused)]
    pub unsafe fn from_wire(
        ptr: PlatformGeneralizedUint8ListPtr,
        rust_vec_len: i32,
        data_len: i32,
    ) -> Self {
        #[cfg(not(target_family = "wasm"))]
        let vec = unsafe { crate::for_generated::vec_from_leak_ptr(ptr, rust_vec_len) };
        #[cfg(target_family = "wasm")]
        let vec = {
            let bytes = web_bytes(ptr);
            let payload_len = data_len.max(0) as u32;
            if payload_len == bytes.length() {
                bytes.to_vec()
            } else {
                bytes.subarray(0, payload_len).to_vec()
            }
        };

        Self { vec, data_len }
    }
}

pub struct SseDeserializer {
    // Only to be used for generated code
    pub cursor: Cursor<Vec<u8>>,
    data_len: i32,
    list_elements_left: usize,
}

impl SseDeserializer {
    pub fn new(message: Dart2RustMessageSse) -> Self {
        let mut data = message.vec;
        let data_len = usize::try_from(message.data_len).expect("negative SSE payload length");
        assert!(data_len <= data.len(), "SSE payload exceeds its buffer");
        data.truncate(data_len);
        Self {
            cursor: Cursor::new(data),
            data_len: message.data_len,
            list_elements_left: data_len + 65_536,
        }
    }

    /// Borrows one SSE byte list or UTF-8 field. Invalid lengths leave the cursor unchanged.
    pub fn read_bytes(&mut self) -> Result<&[u8], &'static str> {
        self.read_field(1)
    }

    /// SSE uses native endian and counts elements, including for unaligned fields.
    /// Only fixed-width numeric types are emitted by the generator.
    pub fn read_primitive_list<T: bytemuck::Pod>(&mut self) -> Result<Vec<T>, &'static str> {
        let bytes = self.read_field(size_of::<T>())?;
        Ok(match bytemuck::try_cast_slice(bytes) {
            Ok(aligned) => aligned.to_vec(),
            Err(_) => bytemuck::pod_collect_to_vec(bytes),
        })
    }

    fn read_field(&mut self, width: usize) -> Result<&[u8], &'static str> {
        if width == 0 {
            return Err("zero-width SSE primitive");
        }
        let pos = usize::try_from(self.cursor.position()).map_err(|_| "invalid SSE cursor")?;
        let (prefix, rest) = self
            .cursor
            .get_ref()
            .get(pos..)
            .and_then(|bytes| bytes.split_first_chunk::<4>())
            .ok_or("missing SSE byte length")?;
        let len = usize::try_from(i32::from_ne_bytes(*prefix))
            .map_err(|_| "negative SSE field length")?
            .checked_mul(width)
            .ok_or("SSE field length overflow")?;
        if len > rest.len() {
            return Err("SSE byte length exceeds remaining payload");
        }
        let start = pos + prefix.len();
        let end = start + len;
        self.cursor.set_position(end as u64);
        Ok(&self.cursor.get_ref()[start..end])
    }

    /// A variable-width element can be empty. Limit speculative allocation and
    /// the number of elements with no corresponding byte in this message.
    pub fn read_list_header<T>(&mut self) -> Result<(usize, Vec<T>), &'static str> {
        use byteorder::{NativeEndian, ReadBytesExt};
        let count = self
            .cursor
            .read_i32::<NativeEndian>()
            .map_err(|_| "missing SSE list length")?;
        let count = usize::try_from(count).map_err(|_| "negative SSE list length")?;
        let remaining = self.cursor.get_ref().len() - self.cursor.position() as usize;
        if count > remaining.saturating_add(65_536) || count > self.list_elements_left {
            return Err("SSE list length exceeds decoding budget");
        }
        // Nested lists must share the allowance for byte-free elements.
        self.list_elements_left -= count;
        let initial = count.min(65_536 / size_of::<T>().max(1));
        Ok((count, Vec::with_capacity(initial)))
    }

    /// Parses JSON directly from the length-prefixed UTF-8 field.
    pub fn read_json<'a, T: nextjson::NsonDeserialize<'a>>(&'a mut self) -> nextjson::Result<T> {
        nextjson::from_slice(self.read_bytes().map_err(nextjson::Error::custom)?)
    }

    /// Decodes a RustBinary byte-list field with the caller's resource limits.
    pub fn read_binary<'a, T: nextjson::NsonDeserialize<'a>>(
        &'a mut self,
        codec: wire::BinaryCodec,
    ) -> wire::Result<T> {
        codec.decode(self.read_bytes().map_err(wire::Error::InvalidFrame)?)
    }

    pub fn end(self) {
        assert_eq!(self.data_len as u64, self.cursor.position());
    }
}

pub struct SseSerializer {
    pub cursor: Cursor<Vec<u8>>,
}

impl Default for SseSerializer {
    fn default() -> Self {
        Self::new()
    }
}

impl SseSerializer {
    pub fn new() -> Self {
        Self {
            cursor: Cursor::new(vec![]),
        }
    }

    /// Appends one native-endian i32 length and the bytes in bulk.
    pub fn write_bytes(&mut self, bytes: &[u8]) -> Result<(), &'static str> {
        self.write_primitive_list(bytes)
    }

    /// Appends a checked element count and the contiguous native-endian payload.
    pub fn write_primitive_list<T: bytemuck::Pod>(
        &mut self,
        values: &[T],
    ) -> Result<(), &'static str> {
        if size_of::<T>() == 0 {
            return Err("zero-width SSE primitive");
        }
        let bytes = bytemuck::cast_slice(values);
        self.append_field(
            bytes.len(),
            size_of::<T>(),
            |err| err,
            |buf, _| {
                buf.extend_from_slice(bytes);
                Ok(())
            },
        )
    }

    /// Streams compact JSON into the SSE string field without a separate String.
    pub fn write_json<T: nextjson::NsonSerialize + ?Sized>(
        &mut self,
        value: &T,
    ) -> nextjson::Result<()> {
        self.append_field(0, 1, nextjson::Error::custom, |buf, limit| {
            wire::JsonCodec::new(limit, nextjson::DecodeConfig::default().max_depth)
                .encode_to(buf, value)?;
            Ok(())
        })
    }

    /// Counts the frame first, then encodes directly into the SSE byte-list field.
    pub fn write_binary<T: nextjson::NsonSerialize + ?Sized>(
        &mut self,
        codec: wire::BinaryCodec,
        value: &T,
    ) -> wire::Result<()> {
        let size = codec.encoded_len(value)?;
        self.append_field(size, 1, wire::Error::InvalidFrame, |buf, _| {
            let start = buf.len();
            buf.resize(start + size, 0);
            let written = codec.encode_into(&mut buf[start..], value)?;
            buf.truncate(start + written);
            Ok(())
        })
    }

    // The cursor stays at the previous field boundary until the payload succeeds.
    fn append_field<E>(
        &mut self,
        reserve: usize,
        element_width: usize,
        invalid: fn(&'static str) -> E,
        encode: impl FnOnce(&mut Vec<u8>, usize) -> Result<(), E>,
    ) -> Result<(), E> {
        let pos = self.cursor.position();
        let buf = self.cursor.get_mut();
        let start = buf.len();
        if pos != start as u64 {
            return Err(invalid("SSE fields must be appended at the end"));
        }
        let limit = (i32::MAX as usize)
            .checked_sub(start + 4)
            .filter(|&remaining| reserve <= remaining)
            .ok_or_else(|| invalid("SSE message exceeds i32 length"))?;
        buf.try_reserve(4 + reserve)
            .map_err(|_| invalid("cannot reserve SSE field"))?;
        buf.extend_from_slice(&[0; 4]);
        if let Err(error) = encode(buf, limit) {
            buf.truncate(start);
            return Err(error);
        }
        let end = buf.len();
        let len = ((end - start - 4) / element_width) as i32;
        buf[start..start + 4].copy_from_slice(&len.to_ne_bytes());
        self.cursor.set_position(end as u64);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Dart2RustMessageSse, Rust2DartMessageSse, SseCodec, SseDeserializer};
    use crate::codec::{BaseCodec, Rust2DartMessageTrait};
    use crate::for_generated::{Rust2DartAction, SseSerializer};
    use crate::wire::BinaryCodec;

    fn reader(vec: Vec<u8>) -> SseDeserializer {
        SseDeserializer::new(Dart2RustMessageSse {
            data_len: vec.len() as i32,
            vec,
        })
    }

    #[test]
    fn primitive_fields_preserve_wire_layout_at_every_alignment() {
        let words = [i64::MIN, -1, 0, i64::MAX];
        let floats = [f32::from_bits(0x7fc0_1234), -0.0, f32::INFINITY];
        for offset in 0..8 {
            let mut writer = SseSerializer::new();
            writer.cursor.get_mut().resize(offset, 0);
            writer.cursor.set_position(offset as u64);
            writer.write_primitive_list(&words).unwrap();
            writer.write_primitive_list(&floats).unwrap();
            writer.write_primitive_list::<u16>(&[]).unwrap();
            writer.write_bytes(&[42]).unwrap();
            let frame = writer.cursor.into_inner();
            assert_eq!(&frame[offset..offset + 4], &4_i32.to_ne_bytes());
            assert_eq!(
                &frame[offset + 4..offset + 36],
                words.map(i64::to_ne_bytes).as_flattened()
            );
            let mut reader = reader(frame);
            reader.cursor.set_position(offset as u64);
            assert_eq!(reader.read_primitive_list::<i64>().unwrap(), words);
            assert_eq!(
                reader.read_primitive_list::<u32>().unwrap(),
                floats.map(f32::to_bits)
            );
            assert!(reader.read_primitive_list::<u16>().unwrap().is_empty());
            assert_eq!(reader.read_bytes().unwrap(), [42]);
            reader.end();
        }
    }

    #[test]
    fn primitive_counts_are_checked_before_copying_or_advancing() {
        for count in [-1_i32, 1, i32::MAX] {
            let mut input = reader([count.to_ne_bytes(), [0; 4]].concat());
            assert!(input.read_primitive_list::<u64>().is_err());
            assert_eq!(input.cursor.position(), 0);
        }
        let mut input = reader(0_i32.to_ne_bytes().to_vec());
        assert!(input.read_primitive_list::<()>().is_err());
        assert!(SseSerializer::new().write_primitive_list(&[()]).is_err());
    }

    #[test]
    fn general_lists_reject_hostile_counts_and_bound_eager_allocation() {
        for count in [-1_i32, i32::MAX] {
            let mut input = reader(count.to_ne_bytes().to_vec());
            assert!(input.read_list_header::<String>().is_err());
        }
        let (len, values) = reader(65_536_i32.to_ne_bytes().to_vec())
            .read_list_header::<[u8; 1024]>()
            .unwrap();
        assert_eq!(len, 65_536);
        assert!(values.capacity() <= 64);
        let mut nested = reader([65_536_i32.to_ne_bytes(), 65_536_i32.to_ne_bytes()].concat());
        assert_eq!(nested.read_list_header::<()>().unwrap().0, 65_536);
        assert!(nested.read_list_header::<()>().is_err());
        let mut large = 100_000_i32.to_ne_bytes().to_vec();
        large.resize(100_004, 0);
        assert_eq!(reader(large).read_list_header::<u8>().unwrap().0, 100_000);
    }

    #[test]
    fn fields_match_sse_layout_and_borrow_the_message() {
        let codec = BinaryCodec::new(128, 16, 8, 16, 128);
        let message = SseCodec::encode(Rust2DartAction::Success, |serializer| {
            serializer.write_bytes(&[]).unwrap();
            serializer.write_json("café").unwrap();
            serializer.write_binary(codec, "sensor").unwrap();
        });
        let mut frame = [0; 32];
        let size = codec.encode_into(&mut frame, "sensor").unwrap();
        let mut expected = vec![Rust2DartAction::Success as u8];
        for bytes in [&[][..], "\"café\"".as_bytes(), &frame[..size]] {
            expected.extend_from_slice(&(bytes.len() as i32).to_ne_bytes());
            expected.extend_from_slice(bytes);
        }
        assert_eq!(message.0, expected);

        let vec = message.0;
        let allocation = vec.as_ptr_range();
        let mut reader = SseDeserializer::new(Dart2RustMessageSse {
            data_len: vec.len() as i32,
            vec,
        });
        reader.cursor.set_position(1);
        assert!(reader.read_bytes().unwrap().is_empty());
        let json: &str = reader.read_json().unwrap();
        assert_eq!(json, "café");
        assert!(allocation.contains(&json.as_ptr()));
        let binary: &str = reader.read_binary(codec).unwrap();
        assert_eq!(binary, "sensor");
        assert!(allocation.contains(&binary.as_ptr()));
        reader.end();
    }

    #[test]
    fn sse_and_dco_preserve_the_same_json_text_for_values() {
        use crate::{IntoIntoDart, nextjson};
        let value: nextjson::Value =
            nextjson::from_str(r#"{"items":[null,"a\nb",true,-17]}"#).unwrap();
        let mut writer = SseSerializer::new();
        writer.write_json(&value).unwrap();
        let dco: String = value.into_into_dart();
        let vec = writer.cursor.into_inner();
        assert_eq!(&vec[..4], &(dco.len() as i32).to_ne_bytes());
        assert_eq!(&vec[4..], dco.as_bytes());
    }

    #[test]
    fn rejects_malformed_fields_before_allocation_or_cursor_advance() {
        for (length, data_len) in [(-1_i32, 6), (i32::MAX, 6), (2, 5), (0, 3)] {
            let mut vec = length.to_ne_bytes().to_vec();
            vec.extend_from_slice(&[1, 2]);
            let mut reader = SseDeserializer::new(Dart2RustMessageSse { vec, data_len });
            assert!(reader.read_bytes().is_err());
            assert_eq!(reader.cursor.position(), 0);
        }
    }

    #[test]
    fn failed_json_write_discards_partial_field_and_keeps_prior_bytes() {
        let mut writer = SseSerializer::new();
        writer.write_bytes(b"first").unwrap();
        let previous = writer.cursor.clone();
        assert!(writer.write_json(&("x".repeat(16_384), f64::NAN)).is_err());
        assert_eq!(writer.cursor, previous);
        writer.write_bytes(b"next").unwrap();
        let vec = writer.cursor.into_inner();
        let mut reader = SseDeserializer::new(Dart2RustMessageSse {
            data_len: vec.len() as i32,
            vec,
        });
        assert_eq!(reader.read_bytes().unwrap(), b"first");
        assert_eq!(reader.read_bytes().unwrap(), b"next");
        reader.end();
    }

    #[test]
    fn panic_keeps_action_and_utf8_byte_length() {
        let error: Box<dyn std::any::Any + Send> = Box::new("é");
        let message = SseCodec::encode_panic(&error, &None);
        assert_eq!(message.0[0], Rust2DartAction::Panic as u8);
        assert_eq!(&message.0[1..5], &2_i32.to_ne_bytes());
        assert_eq!(&message.0[5..], "é".as_bytes());
    }

    /// Represents the smallest SSE payload with no bytes.
    #[test]
    fn test_simplest() {
        assert_eq!(Rust2DartMessageSse::simplest().0, Vec::<u8>::new());
    }

    /// Builds an empty serializer through the default implementation.
    #[test]
    fn test_serializer_default() {
        assert_eq!(
            SseSerializer::default().cursor.into_inner(),
            Vec::<u8>::new()
        );
    }

    /// Prefixes serialized data with the selected Rust-to-Dart action.
    #[test]
    fn test_encode_writes_action_and_payload() {
        let message = SseCodec::encode(Rust2DartAction::Error, |serializer| {
            serializer.cursor.get_mut().extend_from_slice(&[4, 5]);
        });

        assert_eq!(message.0, vec![Rust2DartAction::Error as u8, 4, 5]);
    }

    /// Encodes a stream close without an additional payload.
    #[test]
    fn test_close_stream_writes_only_close_action() {
        assert_eq!(
            SseCodec::encode_close_stream().0,
            vec![Rust2DartAction::CloseStream as u8]
        );
    }

    #[cfg(not(target_family = "wasm"))]
    /// Preserves SSE bytes through the synchronous ownership transfer.
    #[test]
    fn test_wire_sync_round_trip_preserves_bytes() {
        let raw = Rust2DartMessageSse(vec![1, 2, 3]).into_raw_wire_sync();
        let message = unsafe { Rust2DartMessageSse::from_raw_wire_sync(raw) };

        assert_eq!(message.0, vec![1, 2, 3]);
    }

    #[cfg(not(target_family = "wasm"))]
    /// Accepts a Dart-to-Rust payload consumed exactly to its declared length.
    #[test]
    fn test_deserializer_end_accepts_exact_consumption() {
        let (ptr, len) = crate::for_generated::into_leak_vec_ptr(vec![8, 9]);
        let message = unsafe { Dart2RustMessageSse::from_wire(ptr, len, len) };
        let mut deserializer = SseDeserializer::new(message);
        deserializer.cursor.set_position(len as u64);

        deserializer.end();
    }

    #[cfg(not(target_family = "wasm"))]
    /// Rejects a Dart-to-Rust payload that leaves declared bytes unread.
    #[test]
    #[should_panic]
    fn test_deserializer_end_rejects_incomplete_consumption() {
        let (ptr, len) = crate::for_generated::into_leak_vec_ptr(vec![8, 9]);
        let message = unsafe { Dart2RustMessageSse::from_wire(ptr, len, len) };

        SseDeserializer::new(message).end();
    }
}
