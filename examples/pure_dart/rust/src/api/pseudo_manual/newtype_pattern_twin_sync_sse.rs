// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `newtype_pattern.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

use log::info;

#[derive(Debug)]
pub struct NewTypeIntTwinSyncSse(pub i64);

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn handle_newtype_twin_sync_sse(arg: NewTypeIntTwinSyncSse) -> NewTypeIntTwinSyncSse {
    info!("handle_newtype({:?})", arg);
    NewTypeIntTwinSyncSse(arg.0 * 2)
}

// TODO use auto generated sync code instead
// #[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))] #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))] pub fn handle_newtype_sync_twin_sync_sse(arg: NewTypeInt) -> SyncReturn<NewTypeInt> {
//     info!("handle_newtype_sync({:?})", &arg);
//     SyncReturn(NewTypeInt(arg.0 * 2))
// }
