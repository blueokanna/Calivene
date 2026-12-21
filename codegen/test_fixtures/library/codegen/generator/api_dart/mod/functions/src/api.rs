#[cfg_attr(calivene_expand, allow(reason = "calivene:"))]
pub fn fn_with_default_arg(#[cfg_attr(calivene_expand, allow(reason = "calivene: default = 1"))] foo: i32) {
    drop(foo);
}
