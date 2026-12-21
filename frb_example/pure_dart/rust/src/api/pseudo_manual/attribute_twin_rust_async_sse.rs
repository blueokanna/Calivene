// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `attribute.rs` by frb_internal
// Please do not modify manually, but modify the origin and re-run frb_internal generator

use log::info;

#[cfg_attr(frb_expand, allow(reason = "frb:"))]
#[derive(Debug, Clone)]
pub struct CustomizedTwinRustAsyncSse {
    pub final_field: String,
    #[cfg_attr(frb_expand, allow(reason = "frb: non_final"))]
    pub non_final_field: Option<String>,
}

#[cfg_attr(frb_expand, allow(reason = "frb: ignore"))]
#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub async fn func_should_not_exist_in_dart_twin_rust_async_sse() {}

pub struct StructWithOnlyIgnoredMethodTwinRustAsyncSse {}

impl StructWithOnlyIgnoredMethodTwinRustAsyncSse {
    #[cfg_attr(frb_expand, allow(reason = "frb: ignore"))]
    #[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
    pub async fn method_should_not_exist_in_dart_twin_rust_async_sse(&self) {}
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub async fn handle_customized_struct_twin_rust_async_sse(val: CustomizedTwinRustAsyncSse) {
    info!("{:#?}", val);
}

/// Example for @freezed and @meta.immutable
#[cfg_attr(
    frb_expand,
    allow(
        reason = r#"frb: dart_metadata=("freezed", "immutable" import "package:meta/meta.dart" as meta)"#
    )
)]
pub struct UserIdTwinRustAsyncSse {
    #[cfg_attr(frb_expand, allow(reason = "frb: default = 0"))]
    pub value: u32,
}

#[cfg_attr(frb_expand, allow(reason = "frb:"))]
#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub async fn next_user_id_twin_rust_async_sse(
    #[cfg_attr(
        frb_expand,
        allow(reason = r#"frb: default = "const UserIdTwinRustAsyncSse()""#)
    )]
    user_id: UserIdTwinRustAsyncSse,
) -> UserIdTwinRustAsyncSse {
    UserIdTwinRustAsyncSse {
        value: user_id.value + 1,
    }
}

// Note: Some attributes are put on `KitchenSinkTwinRustAsyncSse` currently
// (but we can add more tests in this file later)

#[cfg_attr(frb_expand, allow(reason = "frb: ignore"))]
pub struct IgnoredStructTwinRustAsyncSse {
    pub value: u32,
}

impl IgnoredStructTwinRustAsyncSse {
    #[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
    pub async fn method_should_not_exist_in_dart_twin_rust_async_sse(&self) {}
}
