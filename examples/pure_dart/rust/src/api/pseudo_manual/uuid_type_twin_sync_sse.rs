// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `uuid_type.rs` by calivene_dev
// Please do not modify manually, but modify the origin and re-run calivene_dev generator

#[derive(Debug, Clone)]
pub struct FeatureUuidTwinSyncSse {
    pub one: uuid::Uuid,
    // pub many: Vec<uuid::Uuid>,
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
#[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
pub fn handle_uuid_twin_sync_sse(id: uuid::Uuid) -> anyhow::Result<uuid::Uuid> {
    Ok(id)
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
#[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
pub fn handle_uuids_twin_sync_sse(ids: Vec<uuid::Uuid>) -> anyhow::Result<Vec<uuid::Uuid>> {
    Ok(ids)
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
#[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
pub fn handle_nested_uuids_twin_sync_sse(
    ids: FeatureUuidTwinSyncSse,
) -> anyhow::Result<FeatureUuidTwinSyncSse> {
    Ok(ids)
}
