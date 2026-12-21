// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `simple.rs` by calivene_dev
// Please do not modify manually, but modify the origin and re-run calivene_dev generator

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
#[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
pub fn simple_adder_twin_sync_sse(a: i32, b: i32) -> i32 {
    a + b
}
