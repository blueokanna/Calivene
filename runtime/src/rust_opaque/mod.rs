pub(crate) mod dart2rust;
pub(crate) mod rust2dart;
pub(crate) mod utils;

use crate::for_generated::{BaseArc, StdArc};
use std::marker::PhantomData;

/// Shared implementation of the generated `RustOpaque` handle.
#[repr(transparent)]
#[derive(Debug)]
pub struct RustOpaqueBase<T: ?Sized + 'static, A: BaseArc<T>> {
    arc: A,
    _phantom: PhantomData<T>,
}

/// Please refer to `RustOpaque` for doc.
///
/// For readers migrating from old versions: The new `RustOpaque` is at `crate::calivene_generated::RustOpaque`.
pub type RustOpaqueNom<T> = RustOpaqueBase<T, StdArc<T>>;

#[doc(hidden)]
#[macro_export]
macro_rules! calivene_generated_rust_opaque_def {
    (default_rust_opaque = $default_rust_opaque:ident) => {
        use $crate::RustOpaqueNom;
        use $crate::for_generated::StdArc;

        /// Please refer to `RustOpaque` for doc.
        pub type RustOpaqueMoi<T> = $crate::for_generated::RustOpaqueBase<T, MoiArc<T>>;

        /// Passes arbitrary Rust values through opaque handles.
        /// See [Calivene’s RustOpaque guide](https://github.com/blueokanna/Calivene/blob/main/website/docs/guides/types/arbitrary/rust-opaque.md).
        pub type RustOpaque<T> = $default_rust_opaque<T>;
    };
}

// Upstream PR #1574 made DartSafe unnecessary.
#[deprecated(note = "It is empty trait and can be directly deleted")]
pub trait DartSafe {}

#[allow(deprecated)]
impl<T> DartSafe for T {}
