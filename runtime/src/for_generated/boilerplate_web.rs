#[doc(hidden)]
#[macro_export]
macro_rules! calivene_generated_boilerplate_web {
    () => {
        $crate::calivene_generated_web_cst_codec!();
        $crate::calivene_generated_web_content_hash!();
        $crate::calivene_generated_web_extern_func!();
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! calivene_generated_web_cst_codec {
    () => {
        impl<T> CstDecode<Option<T>> for calivene::for_generated::wasm_bindgen::JsValue
        where
            JsValue: CstDecode<T>,
        {
            fn cst_decode(self) -> Option<T> {
                (!self.is_null() && !self.is_undefined()).then(|| self.cst_decode())
            }
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! calivene_generated_web_content_hash {
    () => {
        #[wasm_bindgen]
        pub extern "C" fn calivene_get_rust_content_hash() -> i32 {
            CALIVENE_CODEGEN_CONTENT_HASH
        }
    };
}
