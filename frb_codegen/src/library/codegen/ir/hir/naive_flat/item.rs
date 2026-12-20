use crate::codegen::ir::hir::misc::generation_source::HirGenerationSource;
use crate::codegen::ir::hir::misc::serializers::serialize_syn;
use crate::utils::namespace::Namespace;
use nextjson::NsonSerialize;

#[derive(Debug, Clone, nextjson::NsonSerialize)]
pub(crate) struct HirNaiveFlatItem {
    pub meta: HirNaiveFlatItemMeta,
    #[njson(serialize_with = "serialize_syn")]
    pub item: syn::Item,
}

#[derive(Clone, Debug, NsonSerialize)]
pub(crate) struct HirNaiveFlatItemMeta {
    pub namespace: Namespace,
    pub sources: Vec<HirGenerationSource>,
    pub is_module_public: bool,
}
