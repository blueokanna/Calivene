// NOTE: Multi-file is supported (e.g. put in submodules of crate::app, or configure calivene input mod)

#[cfg_attr(calivene_expand, allow(reason = "calivene: ui_state"))]
pub struct RustState {
    pub count: i32,
    pub(crate) base_state: crate::calivene_generated::BaseRustState,
}

impl RustState {
    pub fn set_base_state(&mut self, base_state: crate::calivene_generated::BaseRustState) {
        self.base_state = base_state;
    }
}

impl RustState {
    pub fn new() -> Self {
        Self {
            count: 100,
            base_state: Default::default(),
        }
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: ui_mutation"))]
    pub fn increment(&mut self) {
        self.count += 1;
    }
}
