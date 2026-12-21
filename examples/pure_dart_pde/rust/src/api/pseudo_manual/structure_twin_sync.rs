// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `structure.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

pub struct StructWithZeroFieldTwinSync {}

#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn func_struct_with_zero_field_twin_sync(
    arg: StructWithZeroFieldTwinSync,
) -> StructWithZeroFieldTwinSync {
    arg
}

pub struct StructWithOneFieldTwinSync {
    pub a: i32,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn func_struct_with_one_field_twin_sync(
    arg: StructWithOneFieldTwinSync,
) -> StructWithOneFieldTwinSync {
    arg
}

pub struct StructWithTwoFieldTwinSync {
    pub a: i32,
    pub b: i32,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn func_struct_with_two_field_twin_sync(
    arg: StructWithTwoFieldTwinSync,
) -> StructWithTwoFieldTwinSync {
    arg
}

pub struct TupleStructWithOneFieldTwinSync(pub i32);

#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn func_tuple_struct_with_one_field_twin_sync(
    arg: TupleStructWithOneFieldTwinSync,
) -> TupleStructWithOneFieldTwinSync {
    arg
}

pub struct TupleStructWithTwoFieldTwinSync(pub i32, pub i32);

#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn func_tuple_struct_with_two_field_twin_sync(
    arg: TupleStructWithTwoFieldTwinSync,
) -> TupleStructWithTwoFieldTwinSync {
    arg
}

#[cfg_attr(calivene_expand, allow(reason = "calivene:"))]
pub struct StructWithFieldRenameTwinSync {
    #[cfg_attr(calivene_expand, allow(reason = r#"calivene: name = "renamed_field""#))]
    pub class: i32,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn func_for_struct_with_field_rename_twin_sync(
    arg: StructWithFieldRenameTwinSync,
) -> StructWithFieldRenameTwinSync {
    arg
}

pub struct StructWithDartKeywordFieldTwinSync {
    pub class: i32,
    pub interface: i64,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn func_for_struct_with_dart_keyword_field_twin_sync(
    arg: StructWithDartKeywordFieldTwinSync,
) -> StructWithDartKeywordFieldTwinSync {
    arg
}
