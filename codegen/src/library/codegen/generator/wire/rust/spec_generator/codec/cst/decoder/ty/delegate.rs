use crate::codegen::generator::acc::Acc;
use crate::codegen::generator::codec::sse::ty::delegate::rust_decode_primitive_enum;
use crate::codegen::generator::misc::is_js_value;
use crate::codegen::generator::misc::target::{Target, TargetOrCommon};
use crate::codegen::generator::wire::rust::spec_generator::codec::cst::base::*;
use crate::codegen::generator::wire::rust::spec_generator::codec::cst::decoder::ty::WireRustCodecCstGeneratorDecoderTrait;
use crate::codegen::generator::wire::rust::spec_generator::output_code::WireRustOutputCode;
use crate::codegen::ir::mir::ty::delegate::{
    MirTypeDelegate, MirTypeDelegateArray, MirTypeDelegateMap, MirTypeDelegatePrimitiveEnum,
    MirTypeDelegateSet, MirTypeDelegateTime,
};
use crate::library::codegen::ir::mir::ty::MirTypeTrait;

impl WireRustCodecCstGeneratorDecoderTrait for DelegateWireRustCodecCstGenerator<'_> {
    fn generate_decoder_class(&self) -> Option<WireRustOutputCode> {
        None
    }

    fn generate_impl_decode_body(&self) -> Acc<Option<String>> {
        match &self.mir {
            MirTypeDelegate::String => {
                Acc {
                    web: Some("self".into()),
                    io: Some("let vec: Vec<u8> = self.cst_decode(); String::from_utf8(vec).unwrap()".into()),
                    ..Default::default()
                }
            },
            MirTypeDelegate::Char => {
                Acc {
                    web: Some("CstDecode::<String>::cst_decode(self).chars().next().unwrap()".into()),
                    io: Some("CstDecode::<String>::cst_decode(self).chars().next().unwrap()".into()),
                    ..Default::default()
                }
            },
            MirTypeDelegate::PrimitiveEnum (inner) => rust_decode_primitive_enum(inner, self.context.mir_pack, "self").into(),
            MirTypeDelegate::Time(mir) => {
                if mir == &MirTypeDelegateTime::Duration {
                    return Acc {
                        io: Some("calivene::tzcraft::Duration::microseconds(self)".into()),
                        web: None,
                        ..Default::default()
                    };
                }
                let codegen_timestamp = "let calivene::for_generated::Timestamp { s, ns } = calivene::for_generated::decode_timestamp(self);";
                let codegen_conversion = match mir {
                    MirTypeDelegateTime::ChronoUtc => r#"chrono::DateTime::<chrono::Utc>::from_timestamp(s, ns).expect("invalid UTC timestamp")"#.to_owned(),
                    MirTypeDelegateTime::Date => r#"calivene::tzcraft::CivilDateTime::from_timestamp(s, ns).expect("invalid date").date()"#.to_owned(),
                    MirTypeDelegateTime::Ticks | MirTypeDelegateTime::CivilDateTime => {
                        format!(r#"calivene::tzcraft::{mir}::from_timestamp(s, ns).expect("invalid timestamp")"#)
                    }
                    // calivene-coverage:ignore-start
                    MirTypeDelegateTime::Duration => unreachable!(),
                    // calivene-coverage:ignore-end
                };
                Acc {
                    common: Some(format!("{codegen_timestamp}{codegen_conversion}")),
                    ..Default::default()
                }
            },
            // MirTypeDelegate::TimeList(_) => {
            //     Acc::distribute(
            //         Some(
            //             "let vec: Vec<i64> = self.cst_decode(); vec.into_iter().map(CstDecode::cst_decode).collect()".into()
            //         )
            //     )
            // }
            MirTypeDelegate::Uuid => Acc::distribute(
                Some(
                    "let single: Vec<u8> = self.cst_decode(); calivene::for_generated::decode_uuid(single)".into(),
                ),
            ),
            MirTypeDelegate::JsonValue | MirTypeDelegate::SerdeJsonValue => Acc::distribute(
                Some(format!(r#"let s: String = self.cst_decode(); {}::from_str(&s).expect("invalid JSON value")"#, self.mir.json_crate())),
            ),
            // MirTypeDelegate::Uuids => Acc::distribute(
            //     Some(
            //         "let multiple: Vec<u8> = self.cst_decode(); calivene::for_generated::decode_uuids(multiple)".into(),
            //     ),
            // ),
            MirTypeDelegate::Backtrace | MirTypeDelegate::AnyhowException | MirTypeDelegate::DynTrait(_) => Acc::new(|target| match target {
                TargetOrCommon::Common => None,
                TargetOrCommon::Io | TargetOrCommon::Web => Some("unimplemented!()".into()),
            }),
            MirTypeDelegate::Array(array) => {
                self.generate_skip_web_if_jsvalue(generate_decode_array(array))
            },
            MirTypeDelegate::Map(mir) => self.generate_skip_web_if_jsvalue(generate_decode_map(mir)),
            MirTypeDelegate::Set(mir) => self.generate_skip_web_if_jsvalue(generate_decode_set(mir)),
            MirTypeDelegate::StreamSink(_) => Acc {
                web: Some("StreamSink::deserialize(self)".into()),
                io: Some("let raw: String = self.cst_decode(); StreamSink::deserialize(raw)".into()),
                ..Default::default()
            },
            MirTypeDelegate::BigPrimitive(_) => Acc::distribute(
                Some(
                    "CstDecode::<String>::cst_decode(self).parse().unwrap()".into(),
                ),
            ),
            MirTypeDelegate::RustAutoOpaqueExplicit(_) => Acc {
                io: Some("calivene::for_generated::rust_auto_opaque_explicit_decode(self.cst_decode())".into()),
                ..Default::default()
            },
            // Do not care about these unimplemented things
            // calivene-coverage:ignore-start
            MirTypeDelegate::ProxyVariant(_)
            | MirTypeDelegate::ProxyEnum(_) =>
                Acc::distribute(Some(r#"unimplemented!("Not implemented in this codec, please use the other one")"#.to_string())),
            MirTypeDelegate::CastedPrimitive(_)
            | MirTypeDelegate::CustomSerDes(_)
            | MirTypeDelegate::Lifetimeable(_) => Acc::distribute(None),
            // calivene-coverage:ignore-end
        }
    }

    fn generate_impl_decode_jsvalue_body(&self) -> Option<std::borrow::Cow<'_, str>> {
        Some(match &self.mir {
            MirTypeDelegate::String => {
                "self.as_string().expect(\"non-UTF-8 string, or not a string\")".into()
            }
            MirTypeDelegate::Char => {
                "CstDecode::<String>::cst_decode(self).chars().next().unwrap()".into()
            }
            MirTypeDelegate::PrimitiveEnum (MirTypeDelegatePrimitiveEnum { repr, .. }) => format!(
                "(self.unchecked_into_f64() as {}).cst_decode()",
                WireRustCodecCstGenerator::new(repr.clone(), self.context).rust_wire_type(Target::Web)
            )
                .into(),
            // MirTypeDelegate::ZeroCopyBufferVecPrimitive(_) => {
            //     "calivene::ZeroCopyBuffer(self.cst_decode())".into()
            // }
            MirTypeDelegate::Time(mir) => match mir {
                MirTypeDelegateTime::Duration => "calivene::tzcraft::Duration::milliseconds(CstDecode::<i64>::cst_decode(self))".into(),
                _ => "CstDecode::<i64>::cst_decode(self).cst_decode()".into(),
            },
            // MirTypeDelegate::TimeList(_) =>
            //     "self.unchecked_into::<calivene::for_generated::js_sys::BigInt64Array>().to_vec().into_iter().map(CstDecode::cst_decode).collect()".into(),
            MirTypeDelegate::Uuid /*| MirTypeDelegate::Uuids*/ => {
                "self.unchecked_into::<calivene::for_generated::js_sys::Uint8Array>().to_vec().into_boxed_slice().cst_decode()"
                    .into()
            }
            MirTypeDelegate::JsonValue | MirTypeDelegate::SerdeJsonValue => {
                format!(r#"{}::from_str(&CstDecode::<String>::cst_decode(self)).expect("invalid JSON value")"#, self.mir.json_crate()).into()
            }
            MirTypeDelegate::Backtrace | MirTypeDelegate::AnyhowException | MirTypeDelegate::DynTrait(_) => "unimplemented!()".into(),
            MirTypeDelegate::Array(array) => generate_decode_array(array)
                .into(),
            MirTypeDelegate::Map(mir) => generate_decode_map(mir).into(),
            MirTypeDelegate::Set(mir) => generate_decode_set(mir).into(),
            MirTypeDelegate::StreamSink(_) => "StreamSink::deserialize(self.as_string().expect(\"should be a string\"))".into(),
            MirTypeDelegate::BigPrimitive(_) => "CstDecode::<String>::cst_decode(self).parse().unwrap()".into(),
            MirTypeDelegate::RustAutoOpaqueExplicit(_) =>
                "calivene::for_generated::rust_auto_opaque_explicit_decode(self.cst_decode())".into(),
            MirTypeDelegate::ProxyVariant(_) | MirTypeDelegate::ProxyEnum(_) =>
                r#"unimplemented!("Not implemented in this codec, please use the other one")"#.into(),
            MirTypeDelegate::CastedPrimitive(_)
            | MirTypeDelegate::CustomSerDes(_)
            | MirTypeDelegate::Lifetimeable(_) => return None,
            // calivene-coverage:ignore-end
        })
    }

    fn generate_allocate_funcs(&self) -> Acc<WireRustOutputCode> {
        Default::default()
    }

    // the function signature is not covered while the whole body is covered - looks like a bug in coverage tool
    // calivene-coverage:ignore-start
    fn rust_wire_type(&self, target: Target) -> String {
        // calivene-coverage:ignore-end
        match (&self.mir, target) {
            (MirTypeDelegate::String, Target::Web) => "String".into(),
            _ => WireRustCodecCstGenerator::new(self.mir.get_delegate(), self.context)
                .rust_wire_type(target),
        }
    }

    fn rust_wire_is_pointer(&self, target: Target) -> bool {
        WireRustCodecCstGenerator::new(self.mir.get_delegate(), self.context)
            .rust_wire_is_pointer(target)
    }
}

impl DelegateWireRustCodecCstGenerator<'_> {
    fn generate_skip_web_if_jsvalue(&self, acc: String) -> Acc<Option<String>> {
        if is_js_value(&self.mir.get_delegate()) {
            Acc {
                io: Some(acc),
                ..Default::default()
            }
        } else {
            Acc::distribute(Some(acc))
        }
    }
}

fn generate_decode_array(array: &MirTypeDelegateArray) -> String {
    format!(
        "let vec: Vec<{}> = self.cst_decode(); calivene::for_generated::from_vec_to_array(vec)",
        array.inner().rust_api_type()
    )
}

fn generate_decode_map(mir: &MirTypeDelegateMap) -> String {
    format!(
        "let vec: Vec<({}, {})> = self.cst_decode(); vec.into_iter().collect()",
        mir.key.rust_api_type(),
        mir.value.rust_api_type(),
    )
}

fn generate_decode_set(mir: &MirTypeDelegateSet) -> String {
    format!(
        "let vec: Vec<{}> = self.cst_decode(); vec.into_iter().collect()",
        mir.inner.rust_api_type()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codegen::generator::wire::dart::spec_generator::codec::cst::encoder::ty::test_utils;

    /// Emits scalar delegate decoding for UTF-8 strings and JavaScript characters.
    #[test]
    fn delegate_decoder_covers_string_and_character_platform_branches() {
        let pack = test_utils::pack();
        let wire_dart_config = test_utils::wire_dart_config(true);
        let wire_rust_config = test_utils::wire_rust_config(true);
        let api_dart_config = test_utils::api_dart_config();
        let dart_context = test_utils::context(
            &pack,
            &wire_dart_config,
            &wire_rust_config,
            &api_dart_config,
        );
        let context = dart_context.as_wire_rust_context();

        let string = DelegateWireRustCodecCstGenerator::new(MirTypeDelegate::String, context);
        assert_eq!(
            string.generate_impl_decode_body().io.as_deref(),
            Some("let vec: Vec<u8> = self.cst_decode(); String::from_utf8(vec).unwrap()")
        );
        assert_eq!(
            string.generate_impl_decode_body().web.as_deref(),
            Some("self")
        );

        let character = DelegateWireRustCodecCstGenerator::new(MirTypeDelegate::Char, context);
        assert_eq!(
            character.generate_impl_decode_body().io,
            character.generate_impl_decode_body().web
        );
        assert_eq!(
            character.generate_impl_decode_jsvalue_body().as_deref(),
            Some("CstDecode::<String>::cst_decode(self).chars().next().unwrap()")
        );
    }
}
