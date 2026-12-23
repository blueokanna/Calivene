use crate::codec::BaseCodec;
use crate::codec::Rust2DartMessageTrait;
use crate::for_generated::DartAbi;
use crate::generalized_isolate::IntoDart;
use crate::generalized_isolate::{Channel, channel_to_handle};
use crate::platform_types::{deserialize_sendable_message_port_handle, handle_to_message_port};
use crate::rust2dart::sender::Rust2DartSendError;
use crate::stream::closer::StreamSinkCloser;
use std::marker::PhantomData;
use std::sync::Arc;

/// A sink to send asynchronous data back to Dart.
/// Represented as a Dart
/// [`Stream`](https://api.dart.dev/stable/dart-async/Stream-class.html).
#[derive(Clone)]
pub struct StreamSinkBase<T, Rust2DartCodec: BaseCodec> {
    closer: Arc<StreamSinkCloser<Rust2DartCodec>>,
    _phantom_data: (PhantomData<T>, PhantomData<Rust2DartCodec>),
}

impl<T, Rust2DartCodec: BaseCodec> StreamSinkBase<T, Rust2DartCodec> {
    pub fn deserialize(raw: String) -> Self {
        #[cfg(target_family = "wasm")]
        let ordered = super::web::supports_ordering(&raw);
        let handle = deserialize_sendable_message_port_handle(raw);
        let sendable_channel_handle =
            channel_to_handle(&Channel::new(handle_to_message_port(&handle)));
        Self {
            closer: Arc::new(StreamSinkCloser::new(
                sendable_channel_handle,
                #[cfg(target_family = "wasm")]
                ordered,
            )),
            _phantom_data: Default::default(),
        }
    }

    /// Sends an encoded event and reports a transport error if delivery fails.
    pub fn add_raw(&self, value: Rust2DartCodec::Message) -> Result<(), Rust2DartSendError> {
        self.closer.send(value.into_dart_abi())
    }
}

// calivene-coverage:ignore-start
impl<T, Rust2DartCodec: BaseCodec> IntoDart for StreamSinkBase<T, Rust2DartCodec> {
    fn into_dart(self) -> DartAbi {
        unreachable!()
    }
}
// calivene-coverage:ignore-end
