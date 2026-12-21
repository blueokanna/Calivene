pub use std::any::Any;
pub use std::error::Error;

#[cfg_attr(calivene_expand, allow(reason = "calivene: init"))]
pub fn init_app() {
    // Default utilities - feel free to customize
    calivene::setup_default_user_utils();
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
pub struct DummyStruct;

pub fn f(a: DummyStruct) {
    let _ = a;
}
