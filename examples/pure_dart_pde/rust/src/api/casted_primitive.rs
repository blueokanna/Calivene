// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

// CALIVENE_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sync", "rustAsync", "sse", "sync sse", "rustAsync sse"]}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: type_64bit_int"))]
pub fn casted_primitive_i64_twin_normal(arg: i64) -> i64 {
    arg
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: type_64bit_int"))]
pub fn casted_primitive_u64_twin_normal(arg: u64) -> u64 {
    arg
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: type_64bit_int"))]
pub fn casted_primitive_isize_twin_normal(arg: isize) -> isize {
    arg
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: type_64bit_int"))]
pub fn casted_primitive_usize_twin_normal(arg: usize) -> usize {
    arg
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: type_64bit_int"))]
pub fn casted_primitive_multi_arg_twin_normal(a: i32, b: i64, c: usize, d: i128) {
    let _ = (a, b, c, d);
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: type_64bit_int"))]
pub struct StructWithCastedPrimitiveTwinNormal {
    pub field_i64: i64,
    pub field_u64: u64,
    pub field_i32: i32,
    pub field_vec_u8: Vec<u8>,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn function_for_struct_with_casted_primitive_twin_normal(
    arg: StructWithCastedPrimitiveTwinNormal,
) -> StructWithCastedPrimitiveTwinNormal {
    arg
}
