// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `structure.rs` by calivene_dev
// Please do not modify manually, but modify the origin and re-run calivene_dev generator

pub struct StructWithZeroFieldTwinSse {}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn func_struct_with_zero_field_twin_sse(
    arg: StructWithZeroFieldTwinSse,
) -> StructWithZeroFieldTwinSse {
    arg
}

pub struct StructWithOneFieldTwinSse {
    pub a: i32,
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn func_struct_with_one_field_twin_sse(
    arg: StructWithOneFieldTwinSse,
) -> StructWithOneFieldTwinSse {
    arg
}

pub struct StructWithTwoFieldTwinSse {
    pub a: i32,
    pub b: i32,
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn func_struct_with_two_field_twin_sse(
    arg: StructWithTwoFieldTwinSse,
) -> StructWithTwoFieldTwinSse {
    arg
}

pub struct TupleStructWithOneFieldTwinSse(pub i32);

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn func_tuple_struct_with_one_field_twin_sse(
    arg: TupleStructWithOneFieldTwinSse,
) -> TupleStructWithOneFieldTwinSse {
    arg
}

pub struct TupleStructWithTwoFieldTwinSse(pub i32, pub i32);

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn func_tuple_struct_with_two_field_twin_sse(
    arg: TupleStructWithTwoFieldTwinSse,
) -> TupleStructWithTwoFieldTwinSse {
    arg
}

#[cfg_attr(frb_expand, allow(reason = "frb:"))]
pub struct StructWithFieldRenameTwinSse {
    #[cfg_attr(frb_expand, allow(reason = r#"frb: name = "renamed_field""#))]
    pub class: i32,
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn func_for_struct_with_field_rename_twin_sse(
    arg: StructWithFieldRenameTwinSse,
) -> StructWithFieldRenameTwinSse {
    arg
}

pub struct StructWithDartKeywordFieldTwinSse {
    pub class: i32,
    pub interface: i64,
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn func_for_struct_with_dart_keyword_field_twin_sse(
    arg: StructWithDartKeywordFieldTwinSse,
) -> StructWithDartKeywordFieldTwinSse {
    arg
}
