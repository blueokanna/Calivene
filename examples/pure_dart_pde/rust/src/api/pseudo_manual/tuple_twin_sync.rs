// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `tuple.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn test_tuple_twin_sync(value: Option<(String, i32)>) -> (String, i32) {
    if let Some((name, value)) = value {
        (format!("Hello {name}"), value + 1)
    } else {
        ("John".to_string(), 0)
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn test_tuple_2_twin_sync(value: Vec<(String, i32)>) {
    drop(value)
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn return_optional_f_32_tuple_twin_sync() -> Option<(f32, f32)> {
    Some((1.25, 2.5))
}
