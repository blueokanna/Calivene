use crate::codegen::ir::hir::naive_flat::item::HirNaiveFlatItem;

#[derive(Debug, Clone, nextjson::NsonSerialize)]
pub(crate) struct HirNaiveFlatPack {
    pub items: Vec<HirNaiveFlatItem>,
}
