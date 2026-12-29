//! Portable time conversions and bounded codecs for bridge payloads.
//!
//! Time conversions work with `core` alone. Enable `wire-codecs` to use
//! binary and JSON payloads on `no_std` targets with an allocator. Decoded
//! values can borrow their input. Owned fields, escaped JSON strings and
//! encoder scratch space may allocate.
#![forbid(unsafe_code)]

#[cfg(feature = "wire-codecs")]
mod payload;
mod time;

#[cfg(feature = "wire-codecs")]
pub use payload::{BinaryCodec, Error, JsonCodec, Probe, Result};
pub use time::TimeUnit;
#[cfg(feature = "wall-clock")]
pub use time::utc_now;
