pub use std::any::Any;
pub use std::error::Error;

#[cfg_attr(frb_expand, allow(reason = "frb: init"))]
pub fn init_app() {
    // Default utilities - feel free to customize
    calivene::setup_default_user_utils();
}

#[cfg_attr(frb_expand, allow(reason = "frb: opaque"))]
pub struct DummyStruct;

pub fn f(a: DummyStruct) {
    let _ = a;
}
