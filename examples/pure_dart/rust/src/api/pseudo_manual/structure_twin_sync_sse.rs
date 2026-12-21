// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `structure.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

pub struct StructWithZeroFieldTwinSyncSse {}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn func_struct_with_zero_field_twin_sync_sse(
    arg: StructWithZeroFieldTwinSyncSse,
) -> StructWithZeroFieldTwinSyncSse {
    arg
}

pub struct StructWithOneFieldTwinSyncSse {
    pub a: i32,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn func_struct_with_one_field_twin_sync_sse(
    arg: StructWithOneFieldTwinSyncSse,
) -> StructWithOneFieldTwinSyncSse {
    arg
}

pub struct StructWithTwoFieldTwinSyncSse {
    pub a: i32,
    pub b: i32,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn func_struct_with_two_field_twin_sync_sse(
    arg: StructWithTwoFieldTwinSyncSse,
) -> StructWithTwoFieldTwinSyncSse {
    arg
}

pub struct TupleStructWithOneFieldTwinSyncSse(pub i32);

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn func_tuple_struct_with_one_field_twin_sync_sse(
    arg: TupleStructWithOneFieldTwinSyncSse,
) -> TupleStructWithOneFieldTwinSyncSse {
    arg
}

pub struct TupleStructWithTwoFieldTwinSyncSse(pub i32, pub i32);

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn func_tuple_struct_with_two_field_twin_sync_sse(
    arg: TupleStructWithTwoFieldTwinSyncSse,
) -> TupleStructWithTwoFieldTwinSyncSse {
    arg
}

#[cfg_attr(calivene_expand, allow(reason = "calivene:"))]
pub struct StructWithFieldRenameTwinSyncSse {
    #[cfg_attr(calivene_expand, allow(reason = r#"calivene: name = "renamed_field""#))]
    pub class: i32,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn func_for_struct_with_field_rename_twin_sync_sse(
    arg: StructWithFieldRenameTwinSyncSse,
) -> StructWithFieldRenameTwinSyncSse {
    arg
}

pub struct StructWithDartKeywordFieldTwinSyncSse {
    pub class: i32,
    pub interface: i64,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn func_for_struct_with_dart_keyword_field_twin_sync_sse(
    arg: StructWithDartKeywordFieldTwinSyncSse,
) -> StructWithDartKeywordFieldTwinSyncSse {
    arg
}
