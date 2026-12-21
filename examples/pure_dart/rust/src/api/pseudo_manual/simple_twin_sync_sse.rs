// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `simple.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn simple_adder_twin_sync_sse(a: i32, b: i32) -> i32 {
    a + b
}
