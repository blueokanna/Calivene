// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `async_misc.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

// CALIVENE_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sync", "rustAsync", "sync sse", "rustAsync sse"]}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn func_async_void_twin_sse() {}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn func_async_simple_add_twin_sse(a: i32, b: i32) -> i32 {
    a + b
}
