use super::{DartOpaque, GeneralizedDartHandle};
use crate::platform_types::{MessagePort, message_port_to_handle};
#[cfg(target_family = "wasm")]
use wasm_bindgen::prelude::*;

/// # Safety
///
/// This should never be called manually.
#[cfg(target_family = "wasm")]
pub unsafe fn cst_decode_dart_opaque(raw: wasm_bindgen::JsValue) -> DartOpaque {
    #[cfg(target_pointer_width = "64")]
    {
        compile_error!("64-bit pointers are not supported.");
    }

    unsafe { DartOpaque::from_raw((raw.as_f64().unwrap() as usize) as _) }
}

/// # Safety
///
/// This should never be called manually.
#[cfg(not(target_family = "wasm"))]
pub unsafe fn cst_decode_dart_opaque(raw: usize) -> DartOpaque {
    unsafe { DartOpaque::from_raw(raw as _) }
}

/// # Safety
///
/// This should never be called manually.
pub unsafe fn sse_decode_dart_opaque(raw: usize) -> DartOpaque {
    unsafe { DartOpaque::from_raw(raw as _) }
}

/// # Safety
///
/// This should never be called manually.
#[cfg(target_family = "wasm")]
#[wasm_bindgen]
pub unsafe fn calivene_dart_opaque_dart2rust_encode(
    handle: GeneralizedDartHandle,
    dart_handler_port: MessagePort,
) -> usize {
    calivene_dart_opaque_dart2rust_encode_inner(handle, dart_handler_port) as _
}

/// # Safety
///
/// This should never be called manually.
#[cfg(not(target_family = "wasm"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn calivene_dart_opaque_dart2rust_encode(
    handle: GeneralizedDartHandle,
    dart_handler_port: MessagePort,
) -> *const std::ffi::c_void {
    calivene_dart_opaque_dart2rust_encode_inner(handle, dart_handler_port)
}

fn calivene_dart_opaque_dart2rust_encode_inner(
    handle: GeneralizedDartHandle,
    dart_handler_port: MessagePort,
) -> *const std::ffi::c_void {
    DartOpaque::new(handle, message_port_to_handle(&dart_handler_port)).into_raw()
}
