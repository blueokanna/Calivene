#[cfg_attr(frb_expand, allow(reason = "frb: sync"))] // Synchronous mode for simplicity of the demo
pub fn greet(name: String) -> String {
    format!("Hello, {name}!")
}

#[cfg_attr(frb_expand, allow(reason = "frb: init"))]
pub fn init_app() {
    // Default utilities - feel free to customize
    calivene::setup_default_user_utils();
}
