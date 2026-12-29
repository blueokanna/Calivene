use super::DartFnFuture;
use crate::DartOpaque;
use crate::codec::sse::Dart2RustMessageSse;
use crate::dart_opaque::action::DartHandlerPortAction;
use crate::generalized_isolate::{Channel, IntoDart};
use crate::misc::logs::log_warn_or_println;
use crate::platform_types::{DartAbi, handle_to_message_port};
use crate::rust2dart::sender::Rust2DartSender;
use futures::channel::oneshot;
use futures::channel::oneshot::{Receiver, Sender};
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::panic;
use std::sync::{Arc, Mutex, Weak};

#[derive(Default)]
struct Calls {
    next_id: i32,
    senders: HashMap<i32, Sender<Dart2RustMessageSse>>,
}

struct PendingCall {
    id: i32,
    calls: Weak<Mutex<Calls>>,
    receiver: Receiver<Dart2RustMessageSse>,
}

impl PendingCall {
    async fn receive(mut self) -> Dart2RustMessageSse {
        let response = (&mut self.receiver).await;
        // Delivery removes the sender before waking this task.
        self.calls = Weak::new();
        response.expect("Dart callback handler closed before delivery")
    }
}

impl Drop for PendingCall {
    fn drop(&mut self) {
        let Some(calls) = self.calls.upgrade() else {
            return;
        };
        // Cancellation can race with delivery and subsequent ID reuse.
        let sender = {
            let mut calls = calls.lock().unwrap_or_else(|error| error.into_inner());
            match calls.senders.entry(self.id) {
                Entry::Occupied(entry) if entry.get().is_connected_to(&self.receiver) => {
                    Some(entry.remove())
                }
                _ => None,
            }
        };
        // Dropping a sender may synchronously wake arbitrary code.
        drop(sender);
    }
}

pub(crate) struct DartFnHandler {
    calls: Arc<Mutex<Calls>>,
}

impl DartFnHandler {
    pub(crate) fn new() -> Self {
        Self {
            calls: Arc::default(),
        }
    }

    pub(crate) fn invoke(
        &self,
        dart_fn: DartOpaque,
        args: Vec<DartAbi>,
    ) -> DartFnFuture<Dart2RustMessageSse> {
        let port = handle_to_message_port(dart_fn.dart_handler_port());
        let sender = Rust2DartSender::new(Channel::new(port));
        self.dispatch(|id| {
            let mut message = Vec::with_capacity(3 + args.len());
            let raw = dart_fn.into_raw();
            message.extend([
                DartHandlerPortAction::DartFnInvoke.into_dart(),
                (raw as usize).into_dart(),
                id.into_dart(),
            ]);
            message.extend(args);
            if sender.send(message).is_err() {
                // SAFETY: A rejected post never transferred this reference to Dart.
                drop(unsafe { DartOpaque::from_raw(raw) });
                return false;
            }
            true
        })
    }

    fn dispatch(&self, post: impl FnOnce(i32) -> bool) -> DartFnFuture<Dart2RustMessageSse> {
        let (sender, receiver) = oneshot::channel();
        let id = {
            let mut calls = self.calls.lock().unwrap();
            let start = calls.next_id;
            loop {
                let id = calls.next_id.wrapping_add(1);
                calls.next_id = id;
                if let Entry::Vacant(entry) = calls.senders.entry(id) {
                    entry.insert(sender);
                    break id;
                }
                assert_ne!(id, start, "Dart callback IDs exhausted");
            }
        };
        let pending = PendingCall {
            id,
            calls: Arc::downgrade(&self.calls),
            receiver,
        };
        // The enclosing bridge executor reports transport failures as panics.
        assert!(post(id), "could not post Dart callback {id}");
        Box::pin(pending.receive())
    }

    pub(crate) fn handle_output(&self, call_id: i32, message: Dart2RustMessageSse) {
        // Contain both delivery and diagnostic failures at the FFI boundary.
        let _ = panic::catch_unwind(move || {
            let catch_unwind_result = panic::catch_unwind(move || {
                let sender = self.calls.lock().unwrap().senders.remove(&call_id);
                if let Some(sender) = sender {
                    // A dropped receiver means the Rust caller cancelled the request.
                    let _ = sender.send(message);
                }
            });
            if let Err(err) = catch_unwind_result {
                // We do not care about details of this warning
                // calivene-coverage:ignore-start
                log_warn_or_println(&format!("Error when dart_fn_handle_output: {err:?}"));
                // calivene-coverage:ignore-end
            }
        });
    }
}

#[cfg(all(test, not(target_family = "wasm")))]
mod tests {
    use super::*;
    use crate::for_generated::{SseDeserializer, into_leak_vec_ptr};
    use futures::FutureExt;

    fn response(byte: u8) -> Dart2RustMessageSse {
        let (ptr, len) = into_leak_vec_ptr(vec![byte]);
        // SAFETY: Transfer this unique allocation once with its original length.
        unsafe { Dart2RustMessageSse::from_wire(ptr, len, len) }
    }

    #[test]
    fn cancellation_removes_unpolled_and_waiting_calls() {
        let handler = DartFnHandler::new();
        drop(handler.dispatch(|_| true));
        let mut future = handler.dispatch(|_| true);
        assert!(future.as_mut().now_or_never().is_none());
        drop(future);
        assert!(handler.calls.lock().unwrap().senders.is_empty());
        handler.handle_output(2, response(0));
        assert!(handler.calls.lock().unwrap().senders.is_empty());
    }

    #[test]
    fn rejected_and_panicking_posts_release_the_registration() {
        let handler = DartFnHandler::new();
        assert!(panic::catch_unwind(|| handler.dispatch(|_| false)).is_err());
        assert!(panic::catch_unwind(|| handler.dispatch(|_| panic!())).is_err());
        assert!(handler.calls.lock().unwrap().senders.is_empty());
    }

    #[test]
    fn delivery_accepts_only_the_first_reply_and_can_reenter() {
        let handler = DartFnHandler::new();
        let future = handler.dispatch(|id| {
            handler.handle_output(id, response(7));
            handler.handle_output(id, response(8));
            true
        });
        let message = future.now_or_never().unwrap();
        assert_eq!(SseDeserializer::new(message).cursor.into_inner(), [7]);
        assert!(handler.calls.lock().unwrap().senders.is_empty());
    }

    #[test]
    fn wrapping_ids_skip_live_calls_and_old_receivers_cannot_cancel_reuse() {
        let handler = DartFnHandler::new();
        handler.calls.lock().unwrap().next_id = i32::MAX;
        let first = handler.dispatch(|id| id == i32::MIN);
        handler.calls.lock().unwrap().next_id = i32::MAX;
        let second = handler.dispatch(|id| id == i32::MIN + 1);
        handler.handle_output(i32::MIN, response(1));
        handler.calls.lock().unwrap().next_id = i32::MAX;
        let third = handler.dispatch(|id| id == i32::MIN);
        drop(first);
        assert_eq!(handler.calls.lock().unwrap().senders.len(), 2);
        drop((second, third));
        assert!(handler.calls.lock().unwrap().senders.is_empty());
    }
}
