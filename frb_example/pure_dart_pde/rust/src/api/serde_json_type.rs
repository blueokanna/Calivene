// AUTO-GENERATED FROM frb_example/pure_dart, DO NOT EDIT

use flutter_rust_bridge::nextjson;

#[derive(Debug, Clone)]
pub struct FeatureSerdeJsonTwinNormal {
    pub data: nextjson::Value,
}

pub fn handle_serde_json_value_twin_normal(
    val: nextjson::Value,
) -> anyhow::Result<nextjson::Value> {
    Ok(val)
}

pub fn handle_option_serde_json_value_twin_normal(
    val: Option<nextjson::Value>,
) -> anyhow::Result<Option<nextjson::Value>> {
    Ok(val)
}

pub fn handle_vec_serde_json_value_twin_normal(
    val: Vec<nextjson::Value>,
) -> anyhow::Result<Vec<nextjson::Value>> {
    Ok(val)
}

pub fn handle_map_serde_json_value_twin_normal(
    val: std::collections::HashMap<String, nextjson::Value>,
) -> anyhow::Result<std::collections::HashMap<String, nextjson::Value>> {
    Ok(val)
}

pub fn handle_nested_serde_json_value_twin_normal(
    wrapper: FeatureSerdeJsonTwinNormal,
) -> anyhow::Result<FeatureSerdeJsonTwinNormal> {
    Ok(wrapper)
}
