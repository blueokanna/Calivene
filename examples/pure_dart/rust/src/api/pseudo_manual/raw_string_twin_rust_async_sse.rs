// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `raw_string.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

pub struct RawStringItemStructTwinRustAsyncSse {
    pub r#type: String,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn test_raw_string_item_struct_twin_rust_async_sse() -> RawStringItemStructTwinRustAsyncSse
{
    RawStringItemStructTwinRustAsyncSse {
        r#type: "test".to_owned(),
    }
}

pub enum RawStringItemEnumTwinRustAsyncSse {
    Regular { regular: String },
    Raw { r#type: String },
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn test_raw_string_item_enum_twin_rust_async_sse() -> RawStringItemEnumTwinRustAsyncSse {
    RawStringItemEnumTwinRustAsyncSse::Raw {
        r#type: "test".to_owned(),
    }
}

pub struct MoreThanJustOneRawStringStructTwinRustAsyncSse {
    pub regular: String,
    pub r#type: String,
    pub r#async: bool,
    pub another: String,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub async fn test_more_than_just_one_raw_string_struct_twin_rust_async_sse(
) -> MoreThanJustOneRawStringStructTwinRustAsyncSse {
    MoreThanJustOneRawStringStructTwinRustAsyncSse {
        regular: "regular".to_owned(),
        r#type: "type".to_owned(),
        r#async: true,
        another: "another".to_owned(),
    }
}
