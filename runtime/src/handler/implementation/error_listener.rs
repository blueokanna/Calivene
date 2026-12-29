use crate::handler::error::Error;
use crate::handler::error_listener::ErrorListener;

/// The default one.
#[derive(Clone, Copy)]
pub struct NoOpErrorListener;

impl ErrorListener for NoOpErrorListener {
    fn on_error(&self, _error: Error) {
        // nothing
    }
}

#[cfg(any(feature = "rust-async", feature = "thread-pool"))]
pub(crate) fn handle_non_sync_panic_error<Rust2DartCodec: crate::BaseCodec>(
    error_listener: impl ErrorListener,
    port: crate::platform_types::MessagePort,
    error: crate::CatchUnwindWithBacktrace,
) {
    use crate::Rust2DartMessageTrait;
    use crate::generalized_isolate::Channel;
    use crate::rust2dart::sender::Rust2DartSender;

    let message = Rust2DartCodec::encode_panic(&error.err, &error.backtrace).into_dart_abi();
    error_listener.on_error(Error::Panic(error.err));
    Rust2DartSender::new(Channel::new(port)).send_or_warn(message);
}

#[cfg(test)]
mod tests {
    use super::NoOpErrorListener;
    use crate::handler::error::Error;
    use crate::handler::error_listener::ErrorListener;

    /// Accepts recoverable and panic errors without escalating either one.
    #[test]
    fn test_no_op_listener_accepts_all_error_kinds() {
        let listener = NoOpErrorListener;

        listener.on_error(Error::CustomError);
        listener.on_error(Error::Panic(Box::new("panic")));
    }

    #[cfg(all(
        not(target_family = "wasm"),
        any(feature = "rust-async", feature = "thread-pool")
    ))]
    #[test]
    fn panic_delivery_without_a_dart_port_does_not_panic_again() {
        use super::handle_non_sync_panic_error;
        use crate::{CatchUnwindWithBacktrace, SseCodec};

        handle_non_sync_panic_error::<SseCodec>(
            NoOpErrorListener,
            0,
            CatchUnwindWithBacktrace::new(Box::new("original panic"), None),
        );
    }
}
