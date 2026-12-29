use crate::codegen::generator::codec::structs::{CodecMode, CodecModePack};
use crate::codegen::ir::mir::extra_type::MirExtraType;
use crate::codegen::ir::mir::func::{MirFunc, MirFuncImplMode};
use crate::codegen::ir::mir::trait_impl::MirTraitImpl;
use crate::codegen::ir::mir::ty::MirType;
use crate::codegen::ir::mir::ty::enumeration::{MirEnum, MirEnumIdent};
use crate::codegen::ir::mir::ty::structure::{MirStruct, MirStructIdent};
use crate::codegen::ir::misc::skip::IrSkip;
use crate::library::codegen::ir::mir::ty::MirTypeTrait;
use crate::utils::basic_code::general_code::GeneralDartCode;
use crate::utils::namespace::NamespacedName;
use itertools::Itertools;
use std::collections::HashMap;

pub type MirStructPool = HashMap<MirStructIdent, MirStruct>;
pub type MirEnumPool = HashMap<MirEnumIdent, MirEnum>;

#[derive(Debug, Clone, nextjson::NsonSerialize)]
pub struct MirPack {
    pub funcs_all: Vec<MirFunc>, // Do not direct use, but use things like `funcs_with_impl`
    pub extra_types_all: Vec<MirExtraType>,
    #[njson(serialize_with = "crate::utils::nson::map::serialize")]
    pub struct_pool: MirStructPool,
    #[njson(serialize_with = "crate::utils::nson::map::serialize")]
    pub enum_pool: MirEnumPool,
    #[njson(serialize_with = "crate::utils::nson::map::serialize")]
    pub dart_code_of_type: HashMap<String, GeneralDartCode>,
    pub existing_handler: Option<NamespacedName>,
    pub skips: Vec<IrSkip>,
    pub trait_impls: Vec<MirTraitImpl>,
    pub extra_rust_output_code: String,
    pub extra_dart_output_code: GeneralDartCode,
}

impl MirPack {
    pub(crate) fn funcs_with_impl(&self) -> impl Iterator<Item = &MirFunc> + Clone {
        self.funcs_all
            .iter()
            .filter(|f| f.impl_mode == MirFuncImplMode::Normal)
    }

    #[allow(clippy::type_complexity)]
    pub fn distinct_types(
        &self,
        filter: Option<Box<dyn Fn(&CodecModePack) -> bool>>,
    ) -> Vec<MirType> {
        let mut gatherer = DistinctTypeGatherer::new();
        self.visit_types(&mut |ty| gatherer.add(ty), &filter);
        gatherer.gather()
    }

    /// [f] returns [true] if it wants to stop going to the *children* of this subtree
    #[allow(clippy::type_complexity)]
    fn visit_types<F: FnMut(&MirType) -> bool>(
        &self,
        f: &mut F,
        filter: &Option<Box<dyn Fn(&CodecModePack) -> bool>>,
    ) {
        for func in &self.funcs_all {
            if filter
                .as_ref()
                .is_some_and(|accept| !accept(&func.codec_mode_pack))
            {
                continue;
            }
            func.visit_types(f, self)
        }

        for extra_ty in &self.extra_types_all {
            if filter
                .as_ref()
                .is_some_and(|accept| !accept(&extra_ty.codec_mode_pack))
            {
                continue;
            }
            extra_ty.ty.visit_types(f, self);
        }
    }
}

/// One analysis per parse. Only diagnostics and trait filtering may change
/// after indexing. Neither changes a function or an extra type root.
pub(crate) struct MirAnalysis {
    pub(crate) pack: MirPack,
    pub(crate) cache: MirPackComputedCache,
}

pub(crate) struct MirPackComputedCache {
    pub(crate) distinct_types: Vec<MirType>,
    pub(crate) cst_types: Vec<MirType>,
}

impl MirPackComputedCache {
    pub fn compute(mir_pack: &MirPack) -> Self {
        Self {
            distinct_types: mir_pack.distinct_types(None),
            cst_types: mir_pack.distinct_types(Some(Box::new(|modes| {
                modes.all().contains(&CodecMode::Cst)
            }))),
        }
    }
}

pub(crate) struct DistinctTypeGatherer {
    seen: HashMap<String, MirType>,
}

impl DistinctTypeGatherer {
    pub fn new() -> Self {
        Self {
            seen: HashMap::default(),
        }
    }

    pub(crate) fn add(&mut self, ty: &MirType) -> bool {
        use std::collections::hash_map::Entry;
        match self.seen.entry(ty.safe_ident()) {
            Entry::Occupied(mut entry) => {
                // An error use takes precedence over any ordinary use of the same type.
                if compute_ty_priority(ty) > compute_ty_priority(entry.get()) {
                    entry.insert(ty.clone());
                }
                true
            }
            Entry::Vacant(entry) => {
                entry.insert(ty.clone());
                false
            }
        }
    }

    pub(crate) fn gather(self) -> Vec<MirType> {
        self.seen
            .into_iter()
            .sorted_unstable_by(|a, b| a.0.cmp(&b.0))
            .map(|(_, ty)| ty)
            .collect()
    }
}

/// When the same type is seen multiple times, the usage with the higher priority wins.
fn compute_ty_priority(ty: &MirType) -> u8 {
    match ty {
        MirType::StructRef(inner) if inner.is_exception => 1,
        MirType::EnumRef(inner) if inner.is_exception => 1,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codegen::ir::mir::func::{
        MirFuncArgMode, MirFuncMode, MirFuncOutput, MirFuncOwnerInfo,
    };
    use crate::codegen::ir::mir::ident::MirIdent;
    use crate::codegen::ir::mir::ty::primitive::MirTypePrimitive;
    use crate::codegen::ir::mir::ty::structure::MirTypeStructRef;
    use crate::utils::namespace::Namespace;

    fn codec_mode_pack(dart2rust: CodecMode, rust2dart: CodecMode) -> CodecModePack {
        CodecModePack {
            dart2rust,
            rust2dart,
        }
    }

    fn func(name: &str, impl_mode: MirFuncImplMode, codec_mode_pack: CodecModePack) -> MirFunc {
        MirFunc {
            namespace: Namespace::default(),
            name: MirIdent::new(name.into(), None),
            id: None,
            inputs: vec![],
            output: MirFuncOutput {
                normal: MirType::Primitive(MirTypePrimitive::I32),
                error: None,
            },
            owner: MirFuncOwnerInfo::Function,
            mode: MirFuncMode::Sync,
            stream_dart_await: false,
            rust_async: false,
            initializer: false,
            init_dart_code: None,
            arg_mode: MirFuncArgMode::Positional,
            accessor: None,
            comments: vec![],
            codec_mode_pack,
            rust_call_code: None,
            rust_aop_after: None,
            impl_mode,
            src_lineno_pseudo: 0,
        }
    }

    fn pack() -> MirPack {
        MirPack {
            funcs_all: vec![
                func(
                    "implemented",
                    MirFuncImplMode::Normal,
                    codec_mode_pack(CodecMode::Cst, CodecMode::Dco),
                ),
                func(
                    "declaration_only",
                    MirFuncImplMode::NoImpl,
                    codec_mode_pack(CodecMode::Sse, CodecMode::Pde),
                ),
            ],
            extra_types_all: vec![MirExtraType {
                ty: MirType::Primitive(MirTypePrimitive::U8),
                codec_mode_pack: codec_mode_pack(CodecMode::Sse, CodecMode::Pde),
            }],
            struct_pool: HashMap::new(),
            enum_pool: HashMap::new(),
            dart_code_of_type: HashMap::new(),
            existing_handler: None,
            skips: vec![],
            trait_impls: vec![],
            extra_rust_output_code: String::new(),
            extra_dart_output_code: GeneralDartCode::default(),
        }
    }

    fn idents(types: Vec<MirType>) -> Vec<String> {
        types.into_iter().map(|ty| ty.safe_ident()).collect()
    }

    /// Excludes declaration-only functions while preserving implemented function order.
    #[test]
    fn filters_functions_to_only_normal_implementations() {
        let pack = pack();
        let functions = pack.funcs_with_impl().collect::<Vec<_>>();

        assert_eq!(functions.len(), 1);
        assert_eq!(functions[0].name.rust_style(false), "implemented");
    }

    #[test]
    fn collects_distinct_types_for_functions_and_extras_in_either_direction() {
        let mut pack = pack();
        let cache = MirPackComputedCache::compute(&pack);
        assert_eq!(idents(cache.distinct_types), ["i_32", "u_8", "unit"]);
        assert_eq!(idents(cache.cst_types), ["i_32", "unit"]);

        pack.extra_types_all[0].codec_mode_pack.rust2dart = CodecMode::Cst;
        let cache = MirPackComputedCache::compute(&pack);
        assert_eq!(idents(cache.cst_types), ["i_32", "u_8", "unit"]);
    }

    fn struct_ref(is_exception: bool) -> MirType {
        MirType::StructRef(MirTypeStructRef {
            ident: MirStructIdent(NamespacedName::new(
                Namespace::new_raw("crate::api".to_owned()),
                "MyError".to_owned(),
            )),
            is_exception,
        })
    }

    fn gathered_is_exception(types: &[MirType]) -> bool {
        let mut gatherer = DistinctTypeGatherer::new();
        for ty in types {
            gatherer.add(ty);
        }
        let ans = gatherer.gather();
        assert_eq!(ans.len(), 1);
        compute_ty_priority(&ans[0]) > 0
    }

    /// Treats a type as an exception if any usage is an error, regardless of the visiting order.
    #[test]
    fn distinct_type_gatherer_keeps_exception_flag_regardless_of_order() {
        assert!(gathered_is_exception(&[
            struct_ref(false),
            struct_ref(true)
        ]));
        assert!(gathered_is_exception(&[
            struct_ref(true),
            struct_ref(false)
        ]));
        assert!(!gathered_is_exception(&[
            struct_ref(false),
            struct_ref(false)
        ]));
        assert!(gathered_is_exception(&[struct_ref(true), struct_ref(true)]));
    }
}
