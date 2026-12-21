// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `dart_opaque.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

#![allow(unused)]

use calivene::DartOpaque;
use lazy_static::lazy_static;
use std::collections::HashMap;
use std::sync::Mutex;

// TODO about sync
// #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))] pub async fn sync_accept_dart_opaque_twin_rust_async_sse(opaque: DartOpaque) -> SyncReturn<String> {
//     drop(opaque);
//     SyncReturn("test".to_owned())
// }

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn async_accept_dart_opaque_twin_rust_async_sse(opaque: DartOpaque) -> String {
    drop(opaque);
    "async test".to_owned()
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn loop_back_twin_rust_async_sse(opaque: DartOpaque) -> DartOpaque {
    opaque
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn loop_back_option_twin_rust_async_sse(opaque: DartOpaque) -> Option<DartOpaque> {
    Some(opaque)
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn loop_back_array_twin_rust_async_sse(opaque: DartOpaque) -> [DartOpaque; 1] {
    [opaque]
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn loop_back_vec_twin_rust_async_sse(opaque: DartOpaque) -> Vec<DartOpaque> {
    vec![opaque]
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn loop_back_option_get_twin_rust_async_sse(opaque: Option<DartOpaque>) {}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn loop_back_array_get_twin_rust_async_sse(opaque: [DartOpaque; 1]) {}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn loop_back_vec_get_twin_rust_async_sse(opaque: Vec<DartOpaque>) {}

/// [DartWrapObject] cannot be obtained
/// on a thread other than the thread it was created on.
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn panic_unwrap_dart_opaque_twin_rust_async_sse(opaque: DartOpaque) {
    let _handle = opaque.into_inner().unwrap();
}

pub enum EnumDartOpaqueTwinRustAsyncSse {
    Primitive(i32),
    Opaque(DartOpaque),
}

pub struct DartOpaqueNestedTwinRustAsyncSse {
    pub first: DartOpaque,
    pub second: DartOpaque,
}

// TODO about sync
// #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))] pub async fn sync_loopback_twin_rust_async_sse(opaque: DartOpaque) -> SyncReturn<DartOpaque> {
//     SyncReturn(opaque)
// }
//
// #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))] pub async fn sync_option_loopback_twin_rust_async_sse(opaque: Option<DartOpaque>) -> SyncReturn<Option<DartOpaque>> {
//     SyncReturn(opaque)
// }
//
// #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))] pub async fn sync_option_dart_opaque_twin_rust_async_sse(opaque: DartOpaque) -> Result<SyncReturn<Option<DartOpaque>>> {
//     Ok(SyncReturn(Some(opaque)))
// }

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn create_nested_dart_opaque_twin_rust_async_sse(
    opaque1: DartOpaque,
    opaque2: DartOpaque,
) -> DartOpaqueNestedTwinRustAsyncSse {
    DartOpaqueNestedTwinRustAsyncSse {
        first: opaque1,
        second: opaque2,
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn get_nested_dart_opaque_twin_rust_async_sse(opaque: DartOpaqueNestedTwinRustAsyncSse) {}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn create_enum_dart_opaque_twin_rust_async_sse(
    opaque: DartOpaque,
) -> EnumDartOpaqueTwinRustAsyncSse {
    EnumDartOpaqueTwinRustAsyncSse::Opaque(opaque)
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn get_enum_dart_opaque_twin_rust_async_sse(opaque: EnumDartOpaqueTwinRustAsyncSse) {}

lazy_static! {
    static ref DART_OPAQUE: Mutex<HashMap<i32, DartOpaque>> = Default::default();
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn set_static_dart_opaque_twin_rust_async_sse(id: i32, opaque: DartOpaque) {
    DART_OPAQUE.lock().unwrap().insert(id, opaque);
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn drop_static_dart_opaque_twin_rust_async_sse(id: i32) {
    drop(DART_OPAQUE.lock().unwrap().remove(&id));
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn clone_dart_opaque_twin_rust_async_sse(opaque: DartOpaque) -> Vec<DartOpaque> {
    vec![opaque; 10]
}
