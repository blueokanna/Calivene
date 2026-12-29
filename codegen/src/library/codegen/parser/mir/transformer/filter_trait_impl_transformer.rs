use crate::codegen::ir::mir::pack::MirAnalysis;
use crate::library::codegen::ir::mir::ty::MirTypeTrait;
use std::collections::HashSet;

pub(crate) fn transform(analysis: &mut MirAnalysis) {
    let impls = &mut analysis.pack.trait_impls;
    if impls.is_empty() {
        return;
    }
    let distinct_type_safe_idents = analysis
        .cache
        .distinct_types
        .iter()
        .map(|ty| ty.safe_ident())
        .collect::<HashSet<_>>();

    impls.retain(|item| distinct_type_safe_idents.contains(&item.impl_ty.safe_ident()));
}
