// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `nextjson_type.rs` by frb_internal
// Please do not modify manually, but modify the origin and re-run frb_internal generator

use calivene::nextjson;

#[derive(Debug, Clone)]
pub struct FeatureNextJsonTwinSyncSse {
    pub data: nextjson::Value,
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
#[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
pub fn handle_next_json_value_twin_sync_sse(
    val: nextjson::Value,
) -> anyhow::Result<nextjson::Value> {
    Ok(val)
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
#[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
pub fn handle_option_next_json_value_twin_sync_sse(
    val: Option<nextjson::Value>,
) -> anyhow::Result<Option<nextjson::Value>> {
    Ok(val)
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
#[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
pub fn handle_vec_next_json_value_twin_sync_sse(
    val: Vec<nextjson::Value>,
) -> anyhow::Result<Vec<nextjson::Value>> {
    Ok(val)
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
#[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
pub fn handle_map_next_json_value_twin_sync_sse(
    val: std::collections::HashMap<String, nextjson::Value>,
) -> anyhow::Result<std::collections::HashMap<String, nextjson::Value>> {
    Ok(val)
}

#[cfg_attr(frb_expand, allow(reason = "frb: serialize"))]
#[cfg_attr(frb_expand, allow(reason = "frb: sync"))]
pub fn handle_nested_next_json_value_twin_sync_sse(
    wrapper: FeatureNextJsonTwinSyncSse,
) -> anyhow::Result<FeatureNextJsonTwinSyncSse> {
    Ok(wrapper)
}
