// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `attribute.rs` by calivene_dev
// Please do not modify manually, but modify the origin and re-run calivene_dev generator

use log::info;

#[cfg_attr(frb_expand, allow(reason = "frb:"))]
#[derive(Debug, Clone)]
pub struct CustomizedTwinSyncSse {
    pub final_field: String,
    #[cfg_attr(frb_expand, allow(reason = "frb: non_final"))]
    pub non_final_field: Option<String>,
}

#[cfg_attr(frb_expand, allow(reason = "frb: ignore"))]
#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
#[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
pub fn func_should_not_exist_in_dart_twin_sync_sse() {}

pub struct StructWithOnlyIgnoredMethodTwinSyncSse {}

impl StructWithOnlyIgnoredMethodTwinSyncSse {
    #[cfg_attr(frb_expand, allow(reason = "frb: ignore"))]
    #[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
    #[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
    pub fn method_should_not_exist_in_dart_twin_sync_sse(&self) {}
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
#[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
pub fn handle_customized_struct_twin_sync_sse(val: CustomizedTwinSyncSse) {
    info!("{:#?}", val);
}

/// Example for @freezed and @meta.immutable
#[cfg_attr(
    frb_expand,
    allow(
        reason = r#"frb: dart_metadata=("freezed", "immutable" import "package:meta/meta.dart" as meta)"#
    )
)]
pub struct UserIdTwinSyncSse {
    #[cfg_attr(frb_expand, allow(reason = "frb: default = 0"))]
    pub value: u32,
}

#[cfg_attr(frb_expand, allow(reason = "frb:"))]
#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
#[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
pub fn next_user_id_twin_sync_sse(
    #[cfg_attr(
        frb_expand,
        allow(reason = r#"frb: default = "const UserIdTwinSyncSse()""#)
    )]
    user_id: UserIdTwinSyncSse,
) -> UserIdTwinSyncSse {
    UserIdTwinSyncSse {
        value: user_id.value + 1,
    }
}

// Note: Some attributes are put on `KitchenSinkTwinSyncSse` currently
// (but we can add more tests in this file later)

#[cfg_attr(frb_expand, allow(reason = "frb: ignore"))]
pub struct IgnoredStructTwinSyncSse {
    pub value: u32,
}

impl IgnoredStructTwinSyncSse {
    #[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
    #[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
    pub fn method_should_not_exist_in_dart_twin_sync_sse(&self) {}
}
