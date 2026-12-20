use anyhow::Result;
use uuid::Uuid;

pub fn func_1(duration: flutter_rust_bridge::tzcraft::Duration, uuid: Uuid) {}

pub fn func_anyhow_result() -> Result<i32, String> {
    panic!()
}
