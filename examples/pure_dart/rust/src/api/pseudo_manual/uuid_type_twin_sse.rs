// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `uuid_type.rs` by calivene_dev
// Please do not modify manually, but modify the origin and re-run calivene_dev generator

#[derive(Debug, Clone)]
pub struct FeatureUuidTwinSse {
    pub one: uuid::Uuid,
    // pub many: Vec<uuid::Uuid>,
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn handle_uuid_twin_sse(id: uuid::Uuid) -> anyhow::Result<uuid::Uuid> {
    Ok(id)
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn handle_uuids_twin_sse(ids: Vec<uuid::Uuid>) -> anyhow::Result<Vec<uuid::Uuid>> {
    Ok(ids)
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
pub fn handle_nested_uuids_twin_sse(ids: FeatureUuidTwinSse) -> anyhow::Result<FeatureUuidTwinSse> {
    Ok(ids)
}
