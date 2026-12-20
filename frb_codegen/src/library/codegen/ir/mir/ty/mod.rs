pub(crate) mod boxed;
pub(crate) mod dart_fn;
pub(crate) mod dart_opaque;
pub(crate) mod delegate;
pub(crate) mod dynamic;
pub(crate) mod enumeration;
pub(crate) mod general_list;
pub(crate) mod optional;
pub(crate) mod primitive;
pub(crate) mod primitive_list;
pub(crate) mod record;
pub(crate) mod rust_auto_opaque_implicit;
pub(crate) mod rust_opaque;
pub(crate) mod structure;
pub(crate) mod trait_def;

use crate::codegen::ir::mir::pack::{MirEnumPool, MirPack, MirStructPool};
use crate::codegen::ir::mir::ty::delegate::MirTypeDelegate;
use crate::codegen::ir::mir::ty::primitive::MirTypePrimitive;
use crate::utils::namespace::Namespace;
use enum_dispatch::enum_dispatch;
use nextjson::{FormatEncoder, NsonSchema, NsonSerialize, TypeSchema};

crate::mir! {
#[manual_nson]
// Remark: "Ty" instead of "Type", since "type" is a reserved word in Rust.
#[enum_dispatch(MirTypeTrait)]
pub enum MirType {
    // alphabetical order
    Boxed(boxed::MirTypeBoxed),
    DartFn(dart_fn::MirTypeDartFn),
    DartOpaque(dart_opaque::MirTypeDartOpaque),
    Delegate(delegate::MirTypeDelegate),
    Dynamic(dynamic::MirTypeDynamic),
    EnumRef(enumeration::MirTypeEnumRef),
    GeneralList(general_list::MirTypeGeneralList),
    Optional(optional::MirTypeOptional),
    Primitive(primitive::MirTypePrimitive),
    PrimitiveList(primitive_list::MirTypePrimitiveList),
    Record(record::MirTypeRecord),
    RustAutoOpaqueImplicit(rust_auto_opaque_implicit::MirTypeRustAutoOpaqueImplicit),
    RustOpaque(rust_opaque::MirTypeRustOpaque),
    StructRef(structure::MirTypeStructRef),
    TraitDef(trait_def::MirTypeTraitDef),
}
}

impl MirType {
    pub fn visit_types<F: FnMut(&MirType) -> bool>(
        &self,
        f: &mut F,
        mir_context: &impl MirContext,
    ) {
        if f(self) {
            return;
        }
        self.visit_children_types(f, mir_context);
    }

    #[inline]
    pub fn is_struct_or_enum_or_record(&self) -> bool {
        matches!(
            self,
            MirType::StructRef(_) | MirType::EnumRef(_) | MirType::Record(_)
        )
    }

    #[inline]
    pub fn is_primitive(&self) -> bool {
        self.as_primitive().is_some()
    }

    #[inline]
    pub fn is_array(&self) -> bool {
        matches!(self, MirType::Delegate(MirTypeDelegate::Array(_)))
    }
}

#[enum_dispatch]
pub trait MirTypeTrait {
    fn visit_children_types<F: FnMut(&MirType) -> bool>(
        &self,
        f: &mut F,
        mir_context: &impl MirContext,
    );

    /// A string that can be used as an identifier safely, i.e. without any special characters inside
    fn safe_ident(&self) -> String;

    /// Why `rust_api_type` is in `ir` while `dart_api_type` is in `generator::api_dart` -
    /// Because the former is intrinsic information of a parsed Rust type, while the latter is
    /// part of the code to be generated.
    fn rust_api_type(&self) -> String;

    #[inline]
    fn as_primitive(&self) -> Option<&MirTypePrimitive> {
        None
    }

    fn self_namespace(&self) -> Option<Namespace> {
        None
    }

    fn should_ignore(&self, _mir_context: &impl MirContext) -> bool {
        false
    }

    // TODO move
    fn cloned_getter_semantics_reasonable(&self) -> bool {
        false
    }
}

impl From<Box<MirType>> for MirType {
    fn from(val: Box<MirType>) -> Self {
        *val
    }
}

impl NsonSchema for MirType {
    const SCHEMA: TypeSchema = TypeSchema::Opaque;
}

impl NsonSerialize for MirType {
    fn nextencode<E: FormatEncoder>(&self, encoder: &mut E) -> Result<(), E::Error> {
        fn encode<E: FormatEncoder, T: NsonSerialize + MirTypeTrait>(
            encoder: &mut E,
            ty: &str,
            data: &T,
        ) -> Result<(), E::Error> {
            encoder.begin_object_len(3)?;
            encoder.key("type")?;
            encoder.write_str(ty)?;
            encoder.key("safe_ident")?;
            encoder.write_str(&data.safe_ident())?;
            encoder.key("data")?;
            data.nextencode(encoder)?;
            encoder.end_object()
        }
        match self {
            MirType::Boxed(inner) => encode(encoder, "Boxed", inner),
            MirType::DartFn(inner) => encode(encoder, "DartFn", inner),
            MirType::DartOpaque(inner) => encode(encoder, "DartOpaque", inner),
            MirType::Delegate(inner) => encode(encoder, "Delegate", inner),
            MirType::Dynamic(inner) => encode(encoder, "Dynamic", inner),
            MirType::EnumRef(inner) => encode(encoder, "EnumRef", inner),
            MirType::GeneralList(inner) => encode(encoder, "GeneralList", inner),
            MirType::Optional(inner) => encode(encoder, "Optional", inner),
            MirType::Primitive(inner) => encode(encoder, "Primitive", inner),
            MirType::PrimitiveList(inner) => encode(encoder, "PrimitiveList", inner),
            MirType::Record(inner) => encode(encoder, "Record", inner),
            MirType::RustAutoOpaqueImplicit(inner) => encode(encoder, "RustAutoOpaque", inner),
            MirType::RustOpaque(inner) => encode(encoder, "RustOpaque", inner),
            MirType::StructRef(inner) => encode(encoder, "StructRef", inner),
            MirType::TraitDef(inner) => encode(encoder, "TraitDef", inner),
        }
    }
}

pub(crate) trait MirContext {
    fn struct_pool(&self) -> &MirStructPool;

    fn enum_pool(&self) -> &MirEnumPool;
}

impl MirContext for MirPack {
    fn struct_pool(&self) -> &MirStructPool {
        &self.struct_pool
    }

    fn enum_pool(&self) -> &MirEnumPool {
        &self.enum_pool
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nextjson::json;

    struct EmptyMirContext {
        structs: MirStructPool,
        enums: MirEnumPool,
    }

    impl EmptyMirContext {
        fn new() -> Self {
            Self {
                structs: MirStructPool::new(),
                enums: MirEnumPool::new(),
            }
        }
    }

    impl MirContext for EmptyMirContext {
        fn struct_pool(&self) -> &MirStructPool {
            &self.structs
        }

        fn enum_pool(&self) -> &MirEnumPool {
            &self.enums
        }
    }

    /// Checks primitive identifiers and Rust API type contracts.
    #[test]
    fn primitive_type_contracts_are_stable() {
        let ty = MirType::Primitive(MirTypePrimitive::I32);

        assert_eq!(ty.safe_ident(), "i_32");
        assert_eq!(ty.rust_api_type(), "i32");
        assert!(ty.is_primitive());
        assert!(!ty.is_array());
        assert!(ty.cloned_getter_semantics_reasonable());
    }

    /// Checks preorder traversal and stopping at a matching node.
    #[test]
    fn nested_type_visitor_is_preorder_and_stops_at_requested_nodes() {
        let ty = MirType::Optional(optional::MirTypeOptional::new(MirType::GeneralList(
            general_list::MirTypeGeneralList {
                inner: Box::new(MirType::Primitive(MirTypePrimitive::Bool)),
            },
        )));
        let context = EmptyMirContext::new();
        let mut visited = Vec::new();

        ty.visit_types(
            &mut |current| {
                visited.push(current.safe_ident());
                false
            },
            &context,
        );

        assert_eq!(visited, ["opt_list_bool", "list_bool", "bool"]);

        let mut stopped = Vec::new();
        ty.visit_types(
            &mut |current| {
                stopped.push(current.safe_ident());
                matches!(current, MirType::GeneralList(_) | MirType::Optional(_))
            },
            &context,
        );
        assert_eq!(stopped, ["opt_list_bool"]);

        let list_ty = MirType::GeneralList(general_list::MirTypeGeneralList {
            inner: Box::new(MirType::Primitive(MirTypePrimitive::Bool)),
        });
        let mut stopped_at_list = Vec::new();
        list_ty.visit_types(
            &mut |current| {
                stopped_at_list.push(current.safe_ident());
                matches!(current, MirType::GeneralList(_) | MirType::Optional(_))
            },
            &context,
        );
        assert_eq!(stopped_at_list, ["list_bool"]);
    }

    /// Checks the tagged MirType serialization schema for a boxed primitive.
    #[test]
    fn serialized_type_has_variant_identity_safe_ident_and_data() {
        let ty = MirType::Boxed(boxed::MirTypeBoxed {
            exist_in_real_api: true,
            inner: Box::new(MirType::Primitive(MirTypePrimitive::U64)),
        });

        assert_eq!(
            nextjson::to_value(&ty).unwrap(),
            json!({
                "type": "Boxed",
                "safe_ident": "box_u_64",
                "data": {
                    "exist_in_real_api": true,
                    "inner": {
                        "type": "Primitive",
                        "safe_ident": "u_64",
                        "data": "U64"
                    }
                }
            })
        );
    }

    /// Checks primitive-list specialization and the bool general-list exception.
    #[test]
    fn list_factory_preserves_bool_as_general_list_and_specializes_other_primitives() {
        let bool_list = general_list::mir_list(MirType::Primitive(MirTypePrimitive::Bool), true);
        let integer_list = general_list::mir_list(MirType::Primitive(MirTypePrimitive::I16), true);

        assert!(matches!(bool_list, MirType::GeneralList(_)));
        assert!(matches!(integer_list, MirType::PrimitiveList(_)));
    }
}
