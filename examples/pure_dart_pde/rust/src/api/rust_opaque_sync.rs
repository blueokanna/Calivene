// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

// CALIVENE_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sync", "rustAsync", "sync sse", "rustAsync sse", "sync moi", "rustAsync moi", "sync sse moi", "rustAsync sse moi"], "enableAll": true}

use super::rust_opaque::NonCloneDataTwinNormal;
pub use crate::auxiliary::sample_types::{HideDataRaw, NonCloneDataRaw};
#[allow(unused_imports)]
use crate::calivene_generated::RustOpaque;
use anyhow::Result;

#[allow(dead_code)]
pub struct HideDataAnotherTwinNormal(HideDataRaw);

/// Structure for testing the SyncReturn<RustOpaque> code generator.
/// CaliveneOpaqueSyncReturn must be only return type.
/// CaliveneOpaqueSyncReturn must should be without wrapper like Option<> Vec<> etc.
pub struct CaliveneOpaqueSyncReturnTwinNormal;

#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn sync_option_rust_opaque_twin_normal() -> Result<Option<RustOpaque<HideDataAnotherTwinNormal>>>
{
    Ok(Some(RustOpaque::new(HideDataAnotherTwinNormal(
        HideDataRaw::new(),
    ))))
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn sync_create_opaque_twin_normal() -> RustOpaque<HideDataAnotherTwinNormal> {
    RustOpaque::new(HideDataAnotherTwinNormal(HideDataRaw::new()))
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn sync_create_non_clone_twin_normal() -> RustOpaque<NonCloneDataTwinNormal> {
    RustOpaque::new(NonCloneDataTwinNormal(NonCloneDataRaw::new()))
}

// OpaqueSyncStruct does not implement Send trait.
//
// pub fn run_opaque_twin_normal(opaque: Opaque<OpaqueSyncStruct>) -> String {
//     data.0.hide_data()
// }

/// Structure for testing the sync-mode RustOpaque code generator.
/// CaliveneOpaqueSyncReturn must be only return type.
/// CaliveneOpaqueSyncReturn must be without wrapper like Option<> Vec<> etc.
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn calivene_sync_generator_test_twin_normal() -> RustOpaque<CaliveneOpaqueSyncReturnTwinNormal>
{
    RustOpaque::new(CaliveneOpaqueSyncReturnTwinNormal)
}
