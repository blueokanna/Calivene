// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `uuid_type.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

#[derive(Debug, Clone)]
pub struct FeatureUuidTwinSync {
    pub one: uuid::Uuid,
    // pub many: Vec<uuid::Uuid>,
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn handle_uuid_twin_sync(id: uuid::Uuid) -> anyhow::Result<uuid::Uuid> {
    Ok(id)
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn handle_uuids_twin_sync(ids: Vec<uuid::Uuid>) -> anyhow::Result<Vec<uuid::Uuid>> {
    Ok(ids)
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn handle_nested_uuids_twin_sync(
    ids: FeatureUuidTwinSync,
) -> anyhow::Result<FeatureUuidTwinSync> {
    Ok(ids)
}
