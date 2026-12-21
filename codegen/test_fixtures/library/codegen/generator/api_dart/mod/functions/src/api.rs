#[cfg_attr(frb_expand, allow(reason = "frb:"))]
pub fn fn_with_default_arg(#[cfg_attr(frb_expand, allow(reason = "frb: default = 1"))] foo: i32) {
    drop(foo);
}
