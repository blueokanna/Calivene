use crate::codegen::generator::codec::structs::CodecMode;
use crate::codegen::ir::hir::flat::function::HirFlatFunction;
use crate::codegen::ir::mir::custom_ser_des::{MirCustomSerDes, MirCustomSerDesHalf};
use crate::codegen::ir::mir::ty::MirType;
use crate::codegen::ir::mir::ty::MirTypeTrait;
use crate::codegen::ir::mir::ty::rust_opaque::RustOpaqueCodecMode;
use crate::codegen::parser::mir::ParseMode;
use crate::codegen::parser::mir::parser::attribute::{CaliveneAttributeSerDes, CaliveneAttributes};
use crate::codegen::parser::mir::parser::ty::{TypeParser, TypeParserParsingContext};
use crate::utils::namespace::{Namespace, NamespacedName};
use anyhow::{Context, bail, ensure};
use itertools::Itertools;
use syn::{FnArg, ReturnType};

pub(crate) struct PartialContext {
    pub rust_output_path_namespace: Namespace,
    pub default_stream_sink_codec: CodecMode,
    pub default_rust_opaque_codec: RustOpaqueCodecMode,
    pub enable_lifetime: bool,
    pub type_64bit_int: bool,
    pub parse_mode: ParseMode,
}

pub(crate) fn parse(
    src_fns: &[HirFlatFunction],
    type_parser: &mut TypeParser,
    partial_context: &PartialContext,
) -> anyhow::Result<Vec<MirCustomSerDes>> {
    let mut conversions = Vec::new();
    for func in src_fns {
        if let Some(info) = parse_function(func, type_parser, partial_context)? {
            conversions.push(info);
        }
    }
    conversions
        .into_iter()
        .into_group_map_by(|info| info.rust_api_type.rust_api_type())
        .into_iter()
        .sorted_unstable_by(|a, b| a.0.cmp(&b.0))
        .map(|(ty, pair)| {
            merge_pair(pair).with_context(|| format!("invalid custom conversion for `{ty}`"))
        })
        .collect()
}

fn parse_function(
    func: &HirFlatFunction,
    type_parser: &mut TypeParser,
    partial_context: &PartialContext,
) -> anyhow::Result<Option<Info>> {
    let attrs = CaliveneAttributes::parse(func.item_fn.attrs())?;

    if let Some(info) = attrs.dart2rust() {
        ensure!(
            attrs.rust2dart().is_none(),
            "`{}` declares both conversion directions",
            func.item_fn.name()
        );
        return Ok(Some(parse_function_inner(
            func,
            info,
            Direction::Dart2Rust,
            type_parser,
            partial_context,
        )?));
    }
    if let Some(info) = attrs.rust2dart() {
        return Ok(Some(parse_function_inner(
            func,
            info,
            Direction::Rust2Dart,
            type_parser,
            partial_context,
        )?));
    }

    Ok(None)
}

fn conversion_types(sig: &syn::Signature) -> anyhow::Result<(&syn::Type, &syn::Type)> {
    let mut args = sig.inputs.iter();
    let (Some(FnArg::Typed(input)), None, ReturnType::Type(_, output)) =
        (args.next(), args.next(), &sig.output)
    else {
        bail!(
            "custom conversion `{}` requires one typed parameter and an explicit return type",
            sig.ident
        );
    };
    Ok((&input.ty, output))
}

fn parse_function_inner(
    func: &HirFlatFunction,
    attr_ser_des: CaliveneAttributeSerDes,
    direction: Direction,
    type_parser: &mut TypeParser,
    partial_context: &PartialContext,
) -> anyhow::Result<Info> {
    let (input_ty, output_ty) = conversion_types(func.item_fn.sig())?;

    let context = TypeParserParsingContext {
        initiated_namespace: func.namespace.clone(),
        func_attributes: CaliveneAttributes::parse(&[])?,
        struct_or_enum_attributes: None,
        owner: None,
        rust_output_path_namespace: partial_context.rust_output_path_namespace.clone(),
        default_stream_sink_codec: partial_context.default_stream_sink_codec,
        default_rust_opaque_codec: partial_context.default_rust_opaque_codec,
        enable_lifetime: partial_context.enable_lifetime,
        type_64bit_int: partial_context.type_64bit_int,
        forbid_type_self: false,
        parse_mode: partial_context.parse_mode,
    };

    let input_ty = Box::new(type_parser.parse_type(input_ty, &context)?);
    let output_ty = Box::new(type_parser.parse_type(output_ty, &context)?);

    let (rust_api_type, inner_type) = match direction {
        Direction::Rust2Dart => (input_ty, output_ty),
        Direction::Dart2Rust => (output_ty, input_ty),
    };

    Ok(Info {
        inner_type,
        rust_api_type,
        dart_api_type: attr_ser_des.dart_type,
        direction,
        half: MirCustomSerDesHalf {
            dart_code: attr_ser_des.dart_code,
            rust_function: NamespacedName::new(func.namespace.clone(), func.item_fn.name()),
        },
    })
}

fn merge_pair(pair: Vec<Info>) -> anyhow::Result<MirCustomSerDes> {
    let [a, b]: [Info; 2] = (pair.try_into()).map_err(|_| {
        anyhow::anyhow!("expected one serializer and one deserializer per Rust type")
    })?;
    ensure!(
        a.direction != b.direction,
        "duplicate conversion direction for a custom serializer"
    );
    ensure!(
        a.rust_api_type == b.rust_api_type
            && a.inner_type == b.inner_type
            && a.dart_api_type == b.dart_api_type,
        "custom serializer and deserializer must agree on the wire type and Dart type"
    );
    let (dart2rust, rust2dart) = if a.direction == Direction::Dart2Rust {
        (a, b)
    } else {
        (b, a)
    };

    Ok(MirCustomSerDes {
        inner_type: dart2rust.inner_type,
        rust_api_type: dart2rust.rust_api_type,
        dart_api_type: dart2rust.dart_api_type,
        dart2rust: dart2rust.half,
        rust2dart: rust2dart.half,
    })
}

struct Info {
    inner_type: Box<MirType>,
    rust_api_type: Box<MirType>,
    dart_api_type: String,
    direction: Direction,
    half: MirCustomSerDesHalf,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Direction {
    Rust2Dart,
    Dart2Rust,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codegen::ir::mir::ty::primitive::MirTypePrimitive;

    #[test]
    fn conversion_signature_requires_one_typed_parameter_and_output() {
        for sig in [
            "fn convert() -> u8",
            "fn convert(&self) -> u8",
            "fn convert(a: u8)",
            "fn convert(a: u8, b: u8) -> u8",
        ] {
            let sig = syn::parse_str(sig).unwrap();
            assert!(
                conversion_types(&sig)
                    .unwrap_err()
                    .to_string()
                    .contains("`convert`")
            );
        }
        conversion_types(&syn::parse_quote!(fn convert(a: u8) -> u16)).unwrap();
    }

    #[test]
    fn conversions_require_one_matching_pair_in_either_order() {
        let make = |direction| Info {
            inner_type: Box::new(MirType::Primitive(MirTypePrimitive::U8)),
            rust_api_type: Box::new(MirType::Primitive(MirTypePrimitive::U16)),
            dart_api_type: "int".into(),
            direction,
            half: MirCustomSerDesHalf {
                dart_code: String::new(),
                rust_function: NamespacedName::new(Namespace::default(), "convert".into()),
            },
        };
        let encode = || make(Direction::Rust2Dart);
        let decode = || make(Direction::Dart2Rust);
        assert!(merge_pair(vec![encode(), decode()]).is_ok());
        assert!(merge_pair(vec![decode(), encode()]).is_ok());
        assert!(merge_pair(vec![encode()]).is_err());
        assert!(merge_pair(vec![encode(), encode()]).is_err());
        assert!(
            merge_pair(vec![
                encode(),
                Info {
                    dart_api_type: "String".into(),
                    ..decode()
                }
            ])
            .is_err()
        );
        assert!(
            merge_pair(vec![
                encode(),
                Info {
                    inner_type: Box::new(MirType::Primitive(MirTypePrimitive::I8)),
                    ..decode()
                }
            ])
            .is_err()
        );
    }
}
