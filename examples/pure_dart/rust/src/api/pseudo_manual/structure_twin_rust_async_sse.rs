// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `structure.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

pub struct StructWithZeroFieldTwinRustAsyncSse {}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn func_struct_with_zero_field_twin_rust_async_sse(
    arg: StructWithZeroFieldTwinRustAsyncSse,
) -> StructWithZeroFieldTwinRustAsyncSse {
    arg
}

pub struct StructWithOneFieldTwinRustAsyncSse {
    pub a: i32,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn func_struct_with_one_field_twin_rust_async_sse(
    arg: StructWithOneFieldTwinRustAsyncSse,
) -> StructWithOneFieldTwinRustAsyncSse {
    arg
}

pub struct StructWithTwoFieldTwinRustAsyncSse {
    pub a: i32,
    pub b: i32,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn func_struct_with_two_field_twin_rust_async_sse(
    arg: StructWithTwoFieldTwinRustAsyncSse,
) -> StructWithTwoFieldTwinRustAsyncSse {
    arg
}

pub struct TupleStructWithOneFieldTwinRustAsyncSse(pub i32);

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn func_tuple_struct_with_one_field_twin_rust_async_sse(
    arg: TupleStructWithOneFieldTwinRustAsyncSse,
) -> TupleStructWithOneFieldTwinRustAsyncSse {
    arg
}

pub struct TupleStructWithTwoFieldTwinRustAsyncSse(pub i32, pub i32);

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn func_tuple_struct_with_two_field_twin_rust_async_sse(
    arg: TupleStructWithTwoFieldTwinRustAsyncSse,
) -> TupleStructWithTwoFieldTwinRustAsyncSse {
    arg
}

#[cfg_attr(calivene_expand, allow(reason = "calivene:"))]
pub struct StructWithFieldRenameTwinRustAsyncSse {
    #[cfg_attr(calivene_expand, allow(reason = r#"calivene: name = "renamed_field""#))]
    pub class: i32,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn func_for_struct_with_field_rename_twin_rust_async_sse(
    arg: StructWithFieldRenameTwinRustAsyncSse,
) -> StructWithFieldRenameTwinRustAsyncSse {
    arg
}

pub struct StructWithDartKeywordFieldTwinRustAsyncSse {
    pub class: i32,
    pub interface: i64,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn func_for_struct_with_dart_keyword_field_twin_rust_async_sse(
    arg: StructWithDartKeywordFieldTwinRustAsyncSse,
) -> StructWithDartKeywordFieldTwinRustAsyncSse {
    arg
}
