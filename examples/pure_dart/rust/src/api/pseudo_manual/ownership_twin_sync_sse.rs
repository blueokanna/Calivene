// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `ownership.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn borrow_string_twin_sync_sse(arg: &String) -> String {
    arg.to_owned()
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn borrow_str_twin_sync_sse(arg: &str) -> String {
    arg.to_owned()
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn borrow_i32_twin_sync_sse(arg: &i32) -> i32 {
    *arg
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn borrow_slice_u8_twin_sync_sse(arg: &[u8]) -> Vec<u8> {
    arg.to_owned()
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn borrow_slice_string_twin_sync_sse(arg: &[String]) -> Vec<String> {
    arg.to_owned()
}

#[derive(Clone)]
pub struct SimpleStructForBorrowTwinSyncSse {
    pub one: String,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn borrow_struct_twin_sync_sse(
    arg: &SimpleStructForBorrowTwinSyncSse,
) -> SimpleStructForBorrowTwinSyncSse {
    arg.clone()
}
