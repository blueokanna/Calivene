// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `attribute.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

use log::info;

#[cfg_attr(calivene_expand, allow(reason = "calivene:"))]
#[derive(Debug, Clone)]
pub struct CustomizedTwinSse {
    pub final_field: String,
    #[cfg_attr(calivene_expand, allow(reason = "calivene: non_final"))]
    pub non_final_field: Option<String>,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn func_should_not_exist_in_dart_twin_sse() {}

pub struct StructWithOnlyIgnoredMethodTwinSse {}

impl StructWithOnlyIgnoredMethodTwinSse {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn method_should_not_exist_in_dart_twin_sse(&self) {}
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn handle_customized_struct_twin_sse(val: CustomizedTwinSse) {
    info!("{:#?}", val);
}

/// Example for @freezed and @meta.immutable
#[cfg_attr(
    calivene_expand,
    allow(
        reason = r#"calivene: dart_metadata=("freezed", "immutable" import "package:meta/meta.dart" as meta)"#
    )
)]
pub struct UserIdTwinSse {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: default = 0"))]
    pub value: u32,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene:"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn next_user_id_twin_sse(
    #[cfg_attr(
        calivene_expand,
        allow(reason = r#"calivene: default = "const UserIdTwinSse()""#)
    )]
    user_id: UserIdTwinSse,
) -> UserIdTwinSse {
    UserIdTwinSse {
        value: user_id.value + 1,
    }
}

// Note: Some attributes are put on `KitchenSinkTwinSse` currently
// (but we can add more tests in this file later)

#[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
pub struct IgnoredStructTwinSse {
    pub value: u32,
}

impl IgnoredStructTwinSse {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    pub fn method_should_not_exist_in_dart_twin_sse(&self) {}
}
