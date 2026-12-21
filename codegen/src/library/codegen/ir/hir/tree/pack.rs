use crate::codegen::ir::hir::tree::crates::HirTreeCrate;

#[derive(Debug, Clone, nextjson::NsonSerialize)]
pub struct HirTreePack {
    pub(crate) crates: Vec<HirTreeCrate>,
}
