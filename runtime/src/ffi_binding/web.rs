#[cfg(feature = "wasm-start")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn wasm_start_callback() {
    console_error_panic_hook::set_once();
}
