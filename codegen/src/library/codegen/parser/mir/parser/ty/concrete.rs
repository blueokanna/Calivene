use crate::codegen::generator::codec::structs::CodecMode;
use crate::codegen::ir::mir::func::MirFuncOwnerInfo;
use crate::codegen::ir::mir::ty::MirType;
use crate::codegen::ir::mir::ty::MirType::{Boxed, DartOpaque, Delegate, Dynamic};
use crate::codegen::ir::mir::ty::boxed::MirTypeBoxed;
use crate::codegen::ir::mir::ty::dart_opaque::MirTypeDartOpaque;
use crate::codegen::ir::mir::ty::delegate::{
    MirTypeDelegate, MirTypeDelegateMap, MirTypeDelegateSet, MirTypeDelegateStreamSink,
    MirTypeDelegateTime,
};
use crate::codegen::ir::mir::ty::dynamic::MirTypeDynamic;
use crate::codegen::ir::mir::ty::general_list::mir_list;
use crate::codegen::parser::mir::parser::ty::TypeParserWithContext;
use crate::codegen::parser::mir::parser::ty::path_data::extract_path_data;
use crate::codegen::parser::mir::parser::ty::unencodable::SplayedSegment;
use crate::if_then_some;
use anyhow::{Context, bail};
use syn::{Type, parse_str};

impl TypeParserWithContext<'_, '_, '_> {
    pub(crate) fn parse_type_path_data_concrete(
        &mut self,
        last_segment: &SplayedSegment,
        splayed_segments: &[SplayedSegment],
    ) -> anyhow::Result<Option<MirType>> {
        let (_, prefix) = splayed_segments
            .split_last()
            .context("missing Rust type name")?;
        let is_bridge_dependency = |name: &str| {
            matches!(prefix,
            [(dep, [])] | [("calivene", []), (dep, [])] if *dep == name)
        };

        if let Some(delegate) = external_delegate(prefix, last_segment) {
            return Ok(Some(Delegate(delegate)));
        }

        Ok(Some(match last_segment {
            ("Self", []) => self.parse_type_self()?,

            ("Duration", []) if is_bridge_dependency("tzcraft") => {
                Delegate(MirTypeDelegate::Time(MirTypeDelegateTime::Duration))
            }
            ("Date", []) if is_bridge_dependency("tzcraft") => {
                Delegate(MirTypeDelegate::Time(MirTypeDelegateTime::Date))
            }
            ("CivilDateTime", []) if is_bridge_dependency("tzcraft") => {
                Delegate(MirTypeDelegate::Time(MirTypeDelegateTime::CivilDateTime))
            }
            ("Ticks", []) if is_bridge_dependency("tzcraft") => {
                Delegate(MirTypeDelegate::Time(MirTypeDelegateTime::Ticks))
            }

            ("Uuid", []) if matches!(prefix, [] | [("uuid", [])]) => {
                Delegate(MirTypeDelegate::Uuid)
            }
            ("Value", []) if is_bridge_dependency("nextjson") => {
                Delegate(MirTypeDelegate::JsonValue)
            }
            ("String", []) | ("str", []) => Delegate(MirTypeDelegate::String),
            ("char", []) => Delegate(MirTypeDelegate::Char),
            ("Backtrace", []) => Delegate(MirTypeDelegate::Backtrace),

            ("DartAbi", []) => Dynamic(MirTypeDynamic),
            ("DartDynamic", []) => Dynamic(MirTypeDynamic),

            ("DartOpaque", []) => DartOpaque(MirTypeDartOpaque {}),

            ("ZeroCopyBuffer", _) => bail!(
                "`ZeroCopyBuffer<T>` is no longer needed, since zero-copy is automatically utilized, just directly use `T` instead."
            ),
            // (
            //     "ZeroCopyBuffer",
            //     Some(Generic([PrimitiveList(MirTypePrimitiveList { primitive })])),
            // ) => Delegate(MirTypeDelegate::ZeroCopyBufferVecPrimitive(
            //     primitive.clone(),
            // )),
            ("Box", [inner]) => {
                let inner = self.parse_type(inner)?;
                match inner {
                    MirType::RustAutoOpaqueImplicit(ty_raw) => {
                        self.transform_rust_auto_opaque(&ty_raw, |raw| format!("Box<{raw}>"))?
                    }
                    _ => Boxed(MirTypeBoxed {
                        exist_in_real_api: true,
                        inner: Box::new(inner),
                    }),
                }
            }

            ("Vec", [element]) => mir_list(self.parse_type(element)?, true),

            ("HashMap", [key, value]) => self.parse_mir_hash_map(key, value, None)?,
            ("HashMap", [key, value, hasher]) => {
                self.parse_mir_hash_map(key, value, Some(hasher))?
            }
            ("HashSet", [inner]) => self.parse_mir_hash_set(inner, None)?,
            ("HashSet", [inner, hasher]) => self.parse_mir_hash_set(inner, Some(hasher))?,

            ("StreamSink", [inner]) => {
                Delegate(MirTypeDelegate::StreamSink(MirTypeDelegateStreamSink {
                    inner_ok: Box::new(self.parse_type(inner)?),
                    inner_err: stream_sink_err_type(),
                    codec: self.context.default_stream_sink_codec,
                }))
            }
            ("StreamSink", [inner, codec]) => {
                Delegate(MirTypeDelegate::StreamSink(MirTypeDelegateStreamSink {
                    inner_ok: Box::new(self.parse_type(inner)?),
                    inner_err: stream_sink_err_type(),
                    codec: parse_stream_sink_codec(codec)?,
                }))
            }

            _ => return Ok(None),
        }))
    }

    fn parse_mir_hash_map(
        &mut self,
        key: &Type,
        value: &Type,
        hasher: Option<&Type>,
    ) -> anyhow::Result<MirType> {
        let key = self.parse_type(key)?;
        let value = self.parse_type(value)?;
        let hasher = hasher.map(|hasher| self.parse_type(hasher)).transpose()?;

        Ok(Delegate(MirTypeDelegate::Map(MirTypeDelegateMap {
            key: Box::new(key.clone()),
            value: Box::new(value.clone()),
            hasher: hasher.map(Box::new),
            element_delegate: self.create_mir_record(vec![key, value]),
        })))
    }

    fn parse_mir_hash_set(
        &mut self,
        inner: &Type,
        hasher: Option<&Type>,
    ) -> anyhow::Result<MirType> {
        let hasher = hasher.map(|hasher| self.parse_type(hasher)).transpose()?;
        Ok(Delegate(MirTypeDelegate::Set(MirTypeDelegateSet {
            inner: Box::new(self.parse_type(inner)?),
            hasher: hasher.map(Box::new),
        })))
    }

    fn parse_type_self(&mut self) -> anyhow::Result<MirType> {
        if self.context.forbid_type_self {
            bail!("{ERROR_MESSAGE_FORBID_TYPE_SELF}");
        }

        let enum_or_struct_name = if_then_some!(
            let MirFuncOwnerInfo::Method(info) = self.context.owner.as_ref().context("owner is null")?,
            info.owner_ty_name().context("owner_ty_name is null")?.name.clone()
        ).context("name is null")?;
        self.parse_type(&parse_str::<Type>(&enum_or_struct_name)?)
    }
}

// Never infer a JSON value or time zone solely from an unqualified type name.
fn external_delegate(prefix: &[SplayedSegment], last: &SplayedSegment) -> Option<MirTypeDelegate> {
    match (prefix, last) {
        ([("serde_json", [])], ("Value", [])) => Some(MirTypeDelegate::SerdeJsonValue),
        ([("chrono", [])], ("DateTime", [Type::Path(zone)])) if zone.qself.is_none() => {
            let mut parts = zone.path.segments.iter();
            let utc = parts.next_back()?;
            if utc.ident != "Utc" || !utc.arguments.is_empty() {
                return None;
            }
            if let Some(dep) = parts.next()
                && (dep.ident != "chrono" || !dep.arguments.is_empty() || parts.next().is_some())
            {
                return None;
            }
            Some(MirTypeDelegate::Time(MirTypeDelegateTime::ChronoUtc))
        }
        _ => None,
    }
}

fn parse_stream_sink_codec(codec: &Type) -> anyhow::Result<CodecMode> {
    let Type::Path(path) = codec else {
        bail!("StreamSink codec must be a type path")
    };
    let segments = extract_path_data(&path.path)?;
    let ident = &segments.last().context("missing StreamSink codec")?.ident;
    let ident_stripped = ident
        .strip_suffix("Codec")
        .with_context(|| format!("invalid StreamSink codec `{ident}`"))?;
    (ident_stripped.parse()).with_context(|| format!("raw: {ident_stripped}"))
}

fn stream_sink_err_type() -> Box<MirType> {
    Box::new(MirType::Delegate(MirTypeDelegate::AnyhowException))
}

pub(crate) const ERROR_MESSAGE_FORBID_TYPE_SELF: &str = "ERROR_MESSAGE_FORBID_TYPE_SELF";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codegen::ir::mir::ty::MirTypeTrait;
    use crate::codegen::parser::mir::parser::ty::unencodable::splay_segments;

    fn mapped(name: &str) -> Option<String> {
        let path = syn::parse_str(name).unwrap();
        let segments = extract_path_data(&path).unwrap();
        let parts = splay_segments(&segments);
        let (last, prefix) = parts.split_last()?;
        external_delegate(prefix, last).map(|ty| ty.rust_api_type())
    }

    #[test]
    fn external_types_require_their_namespace_and_supported_zone() {
        for name in ["serde_json::Value", "chrono::DateTime<chrono::Utc>"] {
            assert_eq!(mapped(name).as_deref(), Some(name));
        }
        assert_eq!(
            mapped("chrono::DateTime<Utc>"),
            mapped("chrono::DateTime<chrono::Utc>")
        );
        for name in [
            "Value",
            "other::Value",
            "DateTime<Utc>",
            "chrono::DateTime<chrono::Local>",
            "chrono::DateTime<other::Utc>",
        ] {
            assert_eq!(mapped(name), None);
        }
    }

    #[test]
    fn invalid_stream_codecs_are_diagnostics() {
        for name in ["Invalid", "(u8,u8)", "UnknownCodec"] {
            assert!(parse_stream_sink_codec(&syn::parse_str(name).unwrap()).is_err());
        }
    }
}
