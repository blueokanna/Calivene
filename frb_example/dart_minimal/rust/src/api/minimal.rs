#[cfg_attr(frb_expand, allow(reason = "frb: init"))]
pub fn init_app() {
    calivene::setup_default_user_utils();
}

pub fn minimal_adder(a: i32, b: i32) -> i32 {
    a + b
}
