use super::{BaseCodec, Rust2DartMessageTrait};
use crate::platform_types::DartAbi;
use std::any::Any;
use std::backtrace::Backtrace;

// calivene-coverage:ignore-start
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CstCodec;
// calivene-coverage:ignore-end

impl BaseCodec for CstCodec {
    type Message = Rust2DartMessageCst;

    // calivene-coverage:ignore-start
    fn encode_panic(_error: &Box<dyn Any + Send>, _backtrace: &Option<Backtrace>) -> Self::Message {
        unreachable!()
    }

    fn encode_close_stream() -> Self::Message {
        unreachable!()
    }
    // calivene-coverage:ignore-end
}

pub struct Rust2DartMessageCst;

impl Rust2DartMessageTrait for Rust2DartMessageCst {
    type WireSyncRust2DartType = ();

    // calivene-coverage:ignore-start
    fn simplest() -> Self {
        unreachable!()
    }

    fn into_dart_abi(self) -> DartAbi {
        unreachable!()
    }

    unsafe fn from_raw_wire_sync(_raw: Self::WireSyncRust2DartType) -> Self {
        unreachable!()
    }

    fn into_raw_wire_sync(self) -> Self::WireSyncRust2DartType {
        unreachable!()
    }
    // calivene-coverage:ignore-end
}
