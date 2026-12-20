// FRB_INTERNAL_GENERATOR: {"forbiddenDuplicatorModes": ["sync", "rustAsync", "sse", "sync sse", "rustAsync sse"]}

use calivene::frb;

#[frb(semi_serialize)]
#[frb(sync)]
pub fn benchmark_void_semi_serialize() {}
