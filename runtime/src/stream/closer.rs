use crate::codec::BaseCodec;
use crate::codec::Rust2DartMessageTrait;
use crate::generalized_isolate::{
    SendableChannelHandle, handle_to_channel, release_channel_handle,
};
use crate::misc::logs::log_warn_or_println;
use crate::platform_types::DartAbi;
use crate::rust2dart::sender::{Rust2DartSendError, Rust2DartSender};
#[cfg(target_family = "wasm")]
use crate::stream::web::OrderedStreamSender;
use std::marker::PhantomData;

// *NOT* cloneable, since it invokes stream-close when dropped
pub(crate) struct StreamSinkCloser<Rust2DartCodec: BaseCodec> {
    sendable_channel_handle: SendableChannelHandle,
    #[cfg(target_family = "wasm")]
    ordered_sender: Option<OrderedStreamSender>,
    _phantom_data: PhantomData<Rust2DartCodec>,
}

impl<Rust2DartCodec: BaseCodec> StreamSinkCloser<Rust2DartCodec> {
    pub fn new(
        sendable_channel_handle: SendableChannelHandle,
        #[cfg(target_family = "wasm")] ordered: bool,
    ) -> Self {
        Self {
            sendable_channel_handle,
            #[cfg(target_family = "wasm")]
            ordered_sender: ordered.then(OrderedStreamSender::new),
            _phantom_data: PhantomData,
        }
    }

    pub fn send(&self, payload: DartAbi) -> Result<(), Rust2DartSendError> {
        let sender = Rust2DartSender::new(handle_to_channel(&self.sendable_channel_handle));
        #[cfg(target_family = "wasm")]
        if let Some(ordered_sender) = &self.ordered_sender {
            return ordered_sender.send(&sender, payload);
        }
        sender.send(payload)
    }
}

impl<Rust2DartCodec: BaseCodec> Drop for StreamSinkCloser<Rust2DartCodec> {
    fn drop(&mut self) {
        if let Err(error) = self.send(Rust2DartCodec::encode_close_stream().into_dart_abi()) {
            log_warn_or_println(&format!("{error:?}"));
        }
        release_channel_handle(&self.sendable_channel_handle);
    }
}
