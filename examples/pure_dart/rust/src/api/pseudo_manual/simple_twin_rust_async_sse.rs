// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `simple.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn simple_adder_twin_rust_async_sse(a: i32, b: i32) -> i32 {
    a + b
}
