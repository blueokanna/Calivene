use crate::codegen::ir::mir::ty::MirType;
use crate::codegen::ir::mir::ty::delegate::MirTypeDelegateProxyVariant;
use crate::utils::namespace::Namespace;

#[derive(Debug, Clone, nextjson::NsonSerialize, PartialEq, Eq, Hash)]
pub(crate) struct IrEarlyGeneratorProxiedType {
    pub original_ty: MirType,
    pub proxy_enum_namespace: Namespace,
    pub variants: Vec<MirTypeDelegateProxyVariant>,
}
