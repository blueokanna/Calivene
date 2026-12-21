#[doc(hidden)]
#[macro_export]
macro_rules! calivene_generated_boilerplate_io {
    () => {
        $crate::calivene_generated_boilerplate_io!("");
    };
    ($prefix:literal) => {
        $crate::calivene_generated_io_cst_codec!();
        $crate::calivene_generated_io_content_hash!($prefix);
        $crate::calivene_generated_io_extern_func!($prefix);
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! calivene_generated_io_cst_codec {
    () => {
        pub trait NewWithNullPtr {
            fn new_with_null_ptr() -> Self;
        }

        impl<T> NewWithNullPtr for *mut T {
            fn new_with_null_ptr() -> Self {
                std::ptr::null_mut()
            }
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! calivene_generated_io_content_hash {
    () => {
        $crate::calivene_generated_io_content_hash!("");
    };
    ($prefix:literal) => {
        #[unsafe(export_name = concat!($prefix, "calivene_get_rust_content_hash"))]
        pub extern "C" fn calivene_get_rust_content_hash() -> i32 {
            CALIVENE_CODEGEN_CONTENT_HASH
        }
    };
}
