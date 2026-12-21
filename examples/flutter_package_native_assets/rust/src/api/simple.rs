#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))] // Synchronous mode for simplicity of the demo
pub fn greet(name: String) -> String {
    format!("Hello, {name}!")
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: init"))]
pub fn init_app() {
    // Default utilities - feel free to customize
    calivene::setup_default_user_utils();
}
