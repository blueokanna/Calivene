// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `serde_json_type.rs` by frb_internal
// Please do not modify manually, but modify the origin and re-run frb_internal generator

use flutter_rust_bridge::nextjson;

#[derive(Debug, Clone)]
pub struct FeatureSerdeJsonTwinRustAsyncSse {
    pub data: nextjson::Value,
}

#[flutter_rust_bridge::frb(serialize)]
pub async fn handle_serde_json_value_twin_rust_async_sse(
    val: nextjson::Value,
) -> anyhow::Result<nextjson::Value> {
    Ok(val)
}

#[flutter_rust_bridge::frb(serialize)]
pub async fn handle_option_serde_json_value_twin_rust_async_sse(
    val: Option<nextjson::Value>,
) -> anyhow::Result<Option<nextjson::Value>> {
    Ok(val)
}

#[flutter_rust_bridge::frb(serialize)]
pub async fn handle_vec_serde_json_value_twin_rust_async_sse(
    val: Vec<nextjson::Value>,
) -> anyhow::Result<Vec<nextjson::Value>> {
    Ok(val)
}

#[flutter_rust_bridge::frb(serialize)]
pub async fn handle_map_serde_json_value_twin_rust_async_sse(
    val: std::collections::HashMap<String, nextjson::Value>,
) -> anyhow::Result<std::collections::HashMap<String, nextjson::Value>> {
    Ok(val)
}

#[flutter_rust_bridge::frb(serialize)]
pub async fn handle_nested_serde_json_value_twin_rust_async_sse(
    wrapper: FeatureSerdeJsonTwinRustAsyncSse,
) -> anyhow::Result<FeatureSerdeJsonTwinRustAsyncSse> {
    Ok(wrapper)
}
