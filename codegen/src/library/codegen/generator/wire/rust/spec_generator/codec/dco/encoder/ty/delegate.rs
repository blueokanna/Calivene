use crate::codegen::generator::wire::rust::spec_generator::codec::dco::base::*;
use crate::codegen::generator::wire::rust::spec_generator::codec::dco::encoder::misc::{
    generate_impl_into_dart, generate_impl_into_into_dart,
};
use crate::codegen::generator::wire::rust::spec_generator::codec::dco::encoder::ty::WireRustCodecDcoGeneratorEncoderTrait;
use crate::codegen::generator::wire::rust::spec_generator::codec::dco::encoder::ty::enumeration::{
    generate_enum_access_object_core, parse_wrapper_name_into_dart_name_and_self_path,
};
use crate::codegen::ir::mir::ty::MirTypeTrait;
use crate::codegen::ir::mir::ty::delegate::{
    MirTypeDelegate, MirTypeDelegatePrimitiveEnum, MirTypeDelegateTime,
};
use itertools::Itertools;

impl WireRustCodecDcoGeneratorEncoderTrait for DelegateWireRustCodecDcoGenerator<'_> {
    // the function signature is not covered while the whole body is covered - looks like a bug in coverage tool
    // calivene-coverage:ignore-start
    fn generate_impl_into_dart(&self) -> Option<String> {
        // calivene-coverage:ignore-end
        match &self.mir {
            MirTypeDelegate::PrimitiveEnum(MirTypeDelegatePrimitiveEnum { mir, .. }) => {
                let src = mir.get(self.context.mir_pack);
                let (name, self_path) =
                    parse_wrapper_name_into_dart_name_and_self_path(&src.name, &src.wrapper_name);

                let self_ref =
                    generate_enum_access_object_core(mir, "self".to_owned(), self.context);
                let variants = src
                    .variants()
                    .iter()
                    .enumerate()
                    .map(|(idx, variant)| {
                        format!("{}::{} => {}.into_dart(),", self_path, variant.name, idx)
                    })
                    .collect_vec()
                    .join("\n");

                let body = format!(
                    "match {self_ref} {{
                    {variants}
                    _ => unreachable!(),
                }}"
                );

                Some(
                    generate_impl_into_dart(&name, &body)
                        + &generate_impl_into_into_dart(&src.name.rust_style(), &src.wrapper_name),
                )
            }
            MirTypeDelegate::Time(MirTypeDelegateTime::ChronoUtc) => Some(wrap_external(
                &self.mir.rust_api_type(),
                r#"match calivene::wire::TimeUnit::CST_DCO {
                    calivene::wire::TimeUnit::Microseconds => self.0.timestamp_micros(),
                    calivene::wire::TimeUnit::Milliseconds => self.0.timestamp_millis(),
                }.into_dart()"#,
            )),
            MirTypeDelegate::SerdeJsonValue => Some(wrap_external(
                &self.mir.rust_api_type(),
                r#"serde_json::to_string(&self.0).expect("failed to serialize JSON value").into_dart()"#,
            )),
            MirTypeDelegate::CustomSerDes(inner) => {
                let name = inner.info.cleared_rust_api_type();
                let body = format!(
                    "{}(self.0).into_dart()",
                    inner.info.rust2dart.rust_function.rust_style()
                );
                Some(wrap_external(&name, &body))
            }
            _ => None,
        }
    }
}

// Keep external dependencies in the application crate, where the local wrapper
// also makes the conversion legal under Rust's orphan rules.
fn wrap_external(name: &str, body: &str) -> String {
    let wrapper = format!("CaliveneWrapper<{name}>");
    generate_impl_into_dart(&wrapper, body) + &generate_impl_into_into_dart(name, &Some(wrapper))
}
