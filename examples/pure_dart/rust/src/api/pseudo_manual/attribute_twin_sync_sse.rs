// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `attribute.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

use log::info;

#[cfg_attr(calivene_expand, allow(reason = "calivene:"))]
#[derive(Debug, Clone)]
pub struct CustomizedTwinSyncSse {
    pub final_field: String,
    #[cfg_attr(calivene_expand, allow(reason = "calivene: non_final"))]
    pub non_final_field: Option<String>,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn func_should_not_exist_in_dart_twin_sync_sse() {}

pub struct StructWithOnlyIgnoredMethodTwinSyncSse {}

impl StructWithOnlyIgnoredMethodTwinSyncSse {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn method_should_not_exist_in_dart_twin_sync_sse(&self) {}
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn handle_customized_struct_twin_sync_sse(val: CustomizedTwinSyncSse) {
    info!("{:#?}", val);
}

/// Example for @freezed and @meta.immutable
#[cfg_attr(
    calivene_expand,
    allow(
        reason = r#"calivene: dart_metadata=("freezed", "immutable" import "package:meta/meta.dart" as meta)"#
    )
)]
pub struct UserIdTwinSyncSse {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: default = 0"))]
    pub value: u32,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene:"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn next_user_id_twin_sync_sse(
    #[cfg_attr(
        calivene_expand,
        allow(reason = r#"calivene: default = "const UserIdTwinSyncSse()""#)
    )]
    user_id: UserIdTwinSyncSse,
) -> UserIdTwinSyncSse {
    UserIdTwinSyncSse {
        value: user_id.value + 1,
    }
}

// Note: Some attributes are put on `KitchenSinkTwinSyncSse` currently
// (but we can add more tests in this file later)

#[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
pub struct IgnoredStructTwinSyncSse {
    pub value: u32,
}

impl IgnoredStructTwinSyncSse {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn method_should_not_exist_in_dart_twin_sync_sse(&self) {}
}
