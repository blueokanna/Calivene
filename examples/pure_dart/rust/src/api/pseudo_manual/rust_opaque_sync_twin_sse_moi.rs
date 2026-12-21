// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `rust_opaque_sync.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

// CALIVENE_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sync", "rustAsync", "sync sse", "rustAsync sse", "sync moi", "rustAsync moi", "sync sse moi", "rustAsync sse moi"], "enableAll": true}

use super::rust_opaque_twin_sse_moi::NonCloneDataTwinSseMoi;
pub use crate::auxiliary::sample_types::{HideDataRaw, NonCloneDataRaw};
#[allow(unused_imports)]
use crate::calivene_generated::RustOpaque;
use anyhow::Result;

#[allow(dead_code)]
pub struct HideDataAnotherTwinSseMoi(HideDataRaw);

/// Structure for testing the SyncReturn<RustOpaque> code generator.
/// CaliveneOpaqueSyncReturn must be only return type.
/// CaliveneOpaqueSyncReturn must should be without wrapper like Option<> Vec<> etc.
pub struct CaliveneOpaqueSyncReturnTwinSseMoi;

#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn sync_option_rust_opaque_twin_sse_moi(
) -> Result<Option<crate::calivene_generated::RustOpaqueMoi<HideDataAnotherTwinSseMoi>>> {
    Ok(Some(crate::calivene_generated::RustOpaqueMoi::new(
        HideDataAnotherTwinSseMoi(HideDataRaw::new()),
    )))
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn sync_create_opaque_twin_sse_moi(
) -> crate::calivene_generated::RustOpaqueMoi<HideDataAnotherTwinSseMoi> {
    crate::calivene_generated::RustOpaqueMoi::new(HideDataAnotherTwinSseMoi(HideDataRaw::new()))
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn sync_create_non_clone_twin_sse_moi(
) -> crate::calivene_generated::RustOpaqueMoi<NonCloneDataTwinSseMoi> {
    crate::calivene_generated::RustOpaqueMoi::new(NonCloneDataTwinSseMoi(NonCloneDataRaw::new()))
}

// OpaqueSyncStruct does not implement Send trait.
//
// #[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))] #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))] pub fn run_opaque_twin_sse_moi(opaque: Opaque<OpaqueSyncStruct>) -> String {
//     data.0.hide_data()
// }

/// Structure for testing the sync-mode RustOpaque code generator.
/// CaliveneOpaqueSyncReturn must be only return type.
/// CaliveneOpaqueSyncReturn must be without wrapper like Option<> Vec<> etc.
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: rust_opaque_codec_moi"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
pub fn calivene_sync_generator_test_twin_sse_moi(
) -> crate::calivene_generated::RustOpaqueMoi<CaliveneOpaqueSyncReturnTwinSseMoi> {
    crate::calivene_generated::RustOpaqueMoi::new(CaliveneOpaqueSyncReturnTwinSseMoi)
}
