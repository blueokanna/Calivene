//! Main documentation is in <https://github.com/blueokanna/Calivene>
#![cfg_attr(
    not(any(feature = "runtime", feature = "codegen", feature = "wall-clock")),
    no_std
)]

#[cfg(feature = "codegen")]
#[path = "../../codegen/src/library/mod.rs"]
mod library;
#[cfg(feature = "codegen")]
pub(crate) use library::commands;
#[cfg(feature = "codegen")]
pub use library::misc::{FvmInstallMode, IntegrationBackend, Template, ToolInstallMode};
#[cfg(feature = "codegen")]
pub use library::{build_web, codegen, integration, internal, utils};

pub mod wire;
#[cfg(feature = "wire-codecs")]
pub use nextjson;
pub use tzcraft;

#[cfg(feature = "runtime")]
mod generalized_isolate;
#[cfg(feature = "runtime")]
pub mod handler;
#[cfg(feature = "runtime")]
mod misc;
#[cfg(feature = "runtime")]
mod platform_types;
#[cfg(feature = "runtime")]
mod rust2dart;
#[cfg(feature = "runtime")]
pub(crate) mod third_party;
#[cfg(feature = "runtime")]
pub(crate) mod thread_pool;

#[cfg(feature = "runtime")]
pub(crate) mod codec;
#[cfg(all(feature = "rust-async", feature = "dart-opaque"))]
pub(crate) mod dart_fn;
#[cfg(feature = "dart-opaque")]
pub(crate) mod dart_opaque;
#[cfg(feature = "runtime")]
pub(crate) mod ffi_binding;
#[doc(hidden)]
#[cfg(feature = "runtime")]
pub mod for_generated;
#[cfg(feature = "runtime")]
pub(crate) mod generalized_arc;
#[cfg(feature = "runtime")]
pub(crate) mod internal_generated;
#[cfg(feature = "runtime")]
pub(crate) mod lifetimeable;
#[cfg(feature = "rust-async")]
pub(crate) mod lockable;
#[doc(hidden)] // only to be used as `for_generated::rust_async`
#[cfg(feature = "runtime")]
pub mod rust_async;
#[cfg(feature = "rust-async")]
pub(crate) mod rust_auto_opaque;
#[cfg(feature = "runtime")]
pub(crate) mod rust_opaque;
#[cfg(feature = "runtime")]
pub(crate) mod stream;
#[cfg(feature = "runtime")]
pub(crate) mod web_transfer;

#[cfg(feature = "runtime")]
pub use crate::codec::sse::Dart2RustMessageSse;
#[cfg(feature = "runtime")]
pub use crate::codec::sse::SseCodec;
#[cfg(feature = "runtime")]
pub use crate::codec::{BaseCodec, Rust2DartMessageTrait};
#[cfg(all(feature = "rust-async", feature = "dart-opaque"))]
pub use crate::dart_fn::DartFnFuture;
#[cfg(feature = "dart-opaque")]
pub use crate::dart_opaque::DartOpaque;
#[cfg(feature = "runtime")]
pub use crate::generalized_isolate::{IntoDart, ZeroCopyBuffer};
#[cfg(feature = "runtime")]
pub use crate::handler::handler::Handler;
#[cfg(feature = "runtime")]
pub use crate::handler::implementation::handler::DefaultHandler;
#[cfg(feature = "runtime")]
pub use crate::misc::dart_dynamic::DartDynamic;
#[cfg(feature = "runtime")]
pub use crate::misc::into_into_dart::IntoIntoDart;
#[cfg(feature = "runtime")]
pub use crate::misc::panic_backtrace::{CatchUnwindWithBacktrace, PanicBacktrace};
#[cfg(feature = "user-utils")]
pub use crate::misc::user_utils::setup_backtrace;
#[cfg(feature = "user-utils")]
pub use crate::misc::user_utils::setup_default_user_utils;
#[cfg(all(feature = "user-utils", feature = "log"))]
pub use crate::misc::user_utils::setup_log_to_console;
#[cfg(feature = "runtime")]
pub use crate::platform_types::DartAbi;
#[cfg(all(feature = "rust-async", feature = "thread-pool"))]
pub use crate::rust_async::spawn_blocking_with;
#[cfg(feature = "rust-async")]
pub use crate::rust_async::{BaseAsyncRuntime, JoinHandle, SimpleAsyncRuntime, spawn, spawn_local};
#[cfg(feature = "rust-async")]
pub use crate::rust_auto_opaque::RustAutoOpaqueNom;
#[allow(deprecated)]
#[cfg(feature = "runtime")]
pub use crate::rust_opaque::{DartSafe, RustOpaqueNom};
#[cfg(feature = "runtime")]
pub use crate::rust2dart::sender::Rust2DartSendError;
#[cfg(feature = "thread-pool")]
pub use crate::thread_pool::{BaseThreadPool, SimpleThreadPool};
