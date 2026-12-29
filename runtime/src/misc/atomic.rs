#[cfg(test)]
pub(crate) use atomics::AtomicBool;
pub(crate) use atomics::{AtomicU64, Ordering};
#[cfg(feature = "portable-atomic")]
use portable_atomic as atomics;
#[cfg(not(feature = "portable-atomic"))]
use std::sync::atomic as atomics;

#[cfg(test)]
mod tests {
    use super::{AtomicBool, AtomicU64, Ordering};

    /// Stores and loads every atomic alias used by the runtime.
    #[test]
    fn test_atomic_aliases_store_and_load_values() {
        let boolean = AtomicBool::new(false);
        let unsigned = AtomicU64::new(0);

        boolean.store(true, Ordering::SeqCst);
        unsigned.store(1, Ordering::SeqCst);

        assert!(boolean.load(Ordering::SeqCst));
        assert_eq!(unsigned.load(Ordering::SeqCst), 1);
    }
}
