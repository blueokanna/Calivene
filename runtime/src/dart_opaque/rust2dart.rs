use super::{DartOpaque, GeneralizedDartHandle};
use crate::generalized_isolate::IntoDart;
use crate::platform_types::DartAbi;
#[cfg(target_family = "wasm")]
use wasm_bindgen::prelude::*;

impl From<DartOpaque> for DartAbi {
    fn from(data: DartOpaque) -> Self {
        data.encode().into_dart()
    }
}

impl DartOpaque {
    pub fn encode(self) -> usize {
        self.into_raw() as usize
    }
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen]
pub unsafe fn calivene_dart_opaque_rust2dart_decode(ptr: usize) -> GeneralizedDartHandle {
    unsafe { calivene_dart_opaque_rust2dart_decode_inner(ptr) }
}

#[cfg(not(target_family = "wasm"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn calivene_dart_opaque_rust2dart_decode(
    ptr: usize,
) -> GeneralizedDartHandle {
    unsafe { calivene_dart_opaque_rust2dart_decode_inner(ptr) }
}

unsafe fn calivene_dart_opaque_rust2dart_decode_inner(ptr: usize) -> GeneralizedDartHandle {
    let opaque = unsafe { DartOpaque::from_raw(ptr as _) };
    opaque.create_dart_handle()
}
