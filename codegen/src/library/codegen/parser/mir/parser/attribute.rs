use crate::codegen::generator::codec::structs::{CodecMode, CodecModePack};
use crate::codegen::ir::mir::annotation::MirDartAnnotation;
use crate::codegen::ir::mir::default::MirDefaultValue;
use crate::codegen::ir::mir::func::MirFuncAccessorMode;
use crate::codegen::ir::mir::import::MirDartImport;
use crate::codegen::ir::mir::ty::rust_opaque::RustOpaqueCodecMode;
use crate::if_then_some;
use anyhow::Context;
use itertools::Itertools;
use nextjson::{FormatEncoder, NsonSerialize};
use syn::parse::{Lookahead1, Parse, ParseStream, Peek};
use syn::punctuated::Punctuated;
use syn::*;

const METADATA_IDENT: &str = "calivene";

#[derive(PartialEq, Eq, Debug, Clone)]
pub(crate) struct CaliveneAttributes(Vec<CaliveneAttribute>);

impl CaliveneAttributes {
    pub(crate) fn parse(attrs: &[Attribute]) -> anyhow::Result<Self> {
        let mut parsed = Vec::new();
        for attr in attrs {
            let doc_metadata = parse_doc_metadata(attr)?;
            let attr = doc_metadata.as_ref().unwrap_or(attr);
            if attr
                .path()
                .segments
                .last()
                .is_none_or(|segment| segment.ident != METADATA_IDENT)
            {
                continue;
            }
            if matches!(attr.meta, Meta::Path(_)) {
                parsed.push(CaliveneAttribute::Noop);
            } else {
                let CaliveneAttributesInner(args) = attr
                    .parse_args()
                    .with_context(|| format!("attr={:?}", quote::quote!(#attr).to_string()))?;
                parsed.extend(args);
            }
        }
        Ok(Self(parsed))
    }

    pub(crate) fn default_value(&self) -> Option<MirDefaultValue> {
        let candidates = self
            .0
            .iter()
            .filter_map(
                |item| if_then_some!(let CaliveneAttribute::Default(default) = item, default.clone()),
            )
            .collect_vec();
        if candidates.len() > 1 {
            // We do not care about details of this warning message
            // calivene-coverage:ignore-start
            log::warn!("Only one `default = ..` attribute is expected; taking the last one");
            // calivene-coverage:ignore-end
        }
        candidates.last().map(|item| item.to_mir_default_value())
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn non_final(&self) -> bool {
        self.any_eq(&CaliveneAttribute::NonFinal)
    }

    pub(crate) fn dart_async(&self) -> Option<bool> {
        if self.any_eq(&CaliveneAttribute::Sync) {
            Some(false)
        } else if self.any_eq(&CaliveneAttribute::DartAsync) {
            Some(true)
        } else {
            None
        }
    }

    pub(crate) fn stream_dart_await(&self) -> bool {
        self.any_eq(&CaliveneAttribute::StreamDartAwait)
    }

    pub(crate) fn accessor(&self) -> Option<MirFuncAccessorMode> {
        if self.any_eq(&CaliveneAttribute::Getter) {
            Some(MirFuncAccessorMode::Getter)
        } else if self.any_eq(&CaliveneAttribute::Setter) {
            Some(MirFuncAccessorMode::Setter)
        } else {
            None
        }
    }

    pub(crate) fn init(&self) -> bool {
        self.any_eq(&CaliveneAttribute::Init)
    }

    pub(crate) fn init_dart_code(&self) -> Option<String> {
        let ans = self
            .0
            .iter()
            .filter_map(
                |item| if_then_some!(let CaliveneAttribute::InitDartCode(inner) = item, inner.0.clone()),
            )
            .join("\n\n");

        (!ans.is_empty()).then_some(ans)
    }

    pub(crate) fn ignore(&self) -> bool {
        self.any_eq(&CaliveneAttribute::Ignore)
    }

    pub(crate) fn ignore_all(&self) -> bool {
        self.any_eq(&CaliveneAttribute::IgnoreAll)
    }

    pub(crate) fn unignore(&self) -> bool {
        self.any_eq(&CaliveneAttribute::Unignore)
    }

    pub(crate) fn opaque(&self) -> Option<bool> {
        if self.any_eq(&CaliveneAttribute::Opaque) {
            Some(true)
        } else if self.any_eq(&CaliveneAttribute::NonOpaque) {
            Some(false)
        } else if self.ui_state() {
            // When `#[calivene(ui_state)]`, auto infer `#[calivene(opaque)]`
            Some(true)
        } else {
            None
        }
    }

    pub(crate) fn generate_hash(&self) -> bool {
        !self.any_eq(&CaliveneAttribute::NonHash)
    }

    pub(crate) fn generate_eq(&self) -> bool {
        !self.any_eq(&CaliveneAttribute::NonEq)
    }

    pub(crate) fn generate_to_string(&self) -> bool {
        !self.any_eq(&CaliveneAttribute::NonToString)
    }

    pub(crate) fn dart_collection_deep_equality(&self) -> bool {
        self.any_eq(&CaliveneAttribute::DartCollectionDeepEquality)
    }

    pub(crate) fn positional(&self) -> bool {
        self.any_eq(&CaliveneAttribute::Positional)
    }

    pub(crate) fn proxy(&self) -> bool {
        self.any_eq(&CaliveneAttribute::Proxy)
    }

    pub(crate) fn json_serializable(&self) -> bool {
        self.any_eq(&CaliveneAttribute::JsonSerializable)
    }

    pub(crate) fn external(&self) -> bool {
        self.any_eq(&CaliveneAttribute::External)
    }

    pub(crate) fn type_64bit_int(&self) -> bool {
        self.any_eq(&CaliveneAttribute::Type64bitInt)
    }

    // pub(crate) fn generate_implementor_enum(&self) -> bool {
    //     self.any_eq(&CaliveneAttribute::GenerateImplEnum)
    // }

    pub(crate) fn rust_opaque_codec(&self) -> Option<RustOpaqueCodecMode> {
        if self.any_eq(&CaliveneAttribute::RustOpaqueCodecMoi) {
            Some(RustOpaqueCodecMode::Moi)
        } else {
            None
        }
    }

    pub(crate) fn codec_mode_pack(&self) -> Option<CodecModePack> {
        if self.any_eq(&CaliveneAttribute::Serialize) {
            Some(CodecModePack {
                dart2rust: CodecMode::Sse,
                rust2dart: CodecMode::Sse,
            })
        } else if self.any_eq(&CaliveneAttribute::SemiSerialize) {
            Some(CodecModePack {
                dart2rust: CodecMode::Cst,
                rust2dart: CodecMode::Sse,
            })
        } else {
            None
        }
    }

    fn any_eq(&self, target: &CaliveneAttribute) -> bool {
        self.0.iter().any(|item| item == target)
    }

    pub(crate) fn mirror(&self) -> Vec<Path> {
        self.0
            .iter()
            .filter_map(
                |item| if_then_some!(let CaliveneAttribute::Mirror(mirror) = item, mirror.0.clone()),
            )
            .flatten()
            .collect()
    }

    pub(crate) fn dart_metadata(&self) -> Vec<MirDartAnnotation> {
        self.0
            .iter()
            .filter_map(
                |item| if_then_some!(let CaliveneAttribute::DartMetadata(metadata) = item, metadata.value.0.clone()),
            )
            .flatten()
            .collect()
    }

    pub(crate) fn dart_code(&self) -> String {
        self.0
            .iter()
            .filter_map(
                |item| if_then_some!(let CaliveneAttribute::DartCode(inner) = item, inner.0.clone()),
            )
            .join("\n\n")
    }

    pub(crate) fn name(&self) -> Option<String> {
        self.0
            .iter()
            .filter_map(
                |item| if_then_some!(let CaliveneAttribute::Name(inner) = item, inner.0.clone()),
            )
            .next()
    }

    pub(crate) fn dart2rust(&self) -> Option<CaliveneAttributeSerDes> {
        (self.0.iter())
            .filter_map(
                |item| if_then_some!(let CaliveneAttribute::Dart2Rust(inner) = item, inner.clone()),
            )
            .next()
    }

    pub(crate) fn rust2dart(&self) -> Option<CaliveneAttributeSerDes> {
        (self.0.iter())
            .filter_map(
                |item| if_then_some!(let CaliveneAttribute::Rust2Dart(inner) = item, inner.clone()),
            )
            .next()
    }

    pub(crate) fn ui_state(&self) -> bool {
        self.any_eq(&CaliveneAttribute::UiState)
    }

    pub(crate) fn ui_mutation(&self) -> bool {
        self.any_eq(&CaliveneAttribute::UiMutation)
    }
}

fn parse_doc_metadata(attr: &Attribute) -> anyhow::Result<Option<Attribute>> {
    let Some(doc_comment) = extract_doc_comment(attr) else {
        return Ok(None);
    };
    doc_comment
        .trim()
        .strip_prefix("calivene:")
        .map(|inner| parse_syn_attribute(&format!("#[calivene({inner})]")))
        .transpose()
}

fn extract_doc_comment(attr: &Attribute) -> Option<String> {
    if let Meta::NameValue(MetaNameValue {
        path: Path { segments, .. },
        value: Expr::Lit(ExprLit {
            lit: Lit::Str(lit_str),
            ..
        }),
        ..
    }) = &attr.meta
        && segments.len() == 1
        && segments.first().unwrap().ident == "doc"
    {
        return Some(lit_str.value());
    }
    None
}

fn parse_syn_attribute(raw: &str) -> anyhow::Result<Attribute> {
    let code = format!("{raw} fn f() {{}}");
    let fn_ast: ItemFn = parse_str(&code)?;
    Ok(fn_ast.attrs[0].to_owned())
}

mod calivene_keyword {
    syn::custom_keyword!(dart_collection_deep_equality);
    syn::custom_keyword!(mirror);
    syn::custom_keyword!(non_final);
    syn::custom_keyword!(sync);
    syn::custom_keyword!(dart_async);
    syn::custom_keyword!(stream_dart_await);
    syn::custom_keyword!(getter);
    syn::custom_keyword!(setter);
    syn::custom_keyword!(init);
    syn::custom_keyword!(ignore);
    syn::custom_keyword!(ignore_all);
    syn::custom_keyword!(init_dart_code);
    syn::custom_keyword!(unignore);
    syn::custom_keyword!(opaque);
    syn::custom_keyword!(non_opaque);
    syn::custom_keyword!(non_hash);
    syn::custom_keyword!(non_eq);
    syn::custom_keyword!(non_to_string);
    syn::custom_keyword!(positional);
    syn::custom_keyword!(proxy);
    syn::custom_keyword!(json_serializable);
    syn::custom_keyword!(external);
    syn::custom_keyword!(type_64bit_int);
    syn::custom_keyword!(generate_implementor_enum);
    syn::custom_keyword!(rust_opaque_codec_moi);
    syn::custom_keyword!(serialize);
    syn::custom_keyword!(semi_serialize);
    syn::custom_keyword!(dart_metadata);
    syn::custom_keyword!(import);
    syn::custom_keyword!(default);
    syn::custom_keyword!(dart_code);
    syn::custom_keyword!(name);
    syn::custom_keyword!(rust2dart);
    syn::custom_keyword!(dart2rust);
    syn::custom_keyword!(dart_type);
    syn::custom_keyword!(ui_state);
    syn::custom_keyword!(ui_mutation);
}

struct CaliveneAttributesInner(Vec<CaliveneAttribute>);

impl Parse for CaliveneAttributesInner {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut items = Punctuated::<CaliveneAttribute, Token![,]>::parse_terminated(input)?
            .into_iter()
            .collect_vec();
        if items.is_empty() {
            items = vec![CaliveneAttribute::Noop];
        }
        Ok(Self(items))
    }
}

// Alphabetical order
#[derive(Eq, PartialEq, Debug, Clone)]
enum CaliveneAttribute {
    DartCollectionDeepEquality,
    Dart2Rust(CaliveneAttributeSerDes),
    DartCode(CaliveneAttributeDartCode),
    Default(CaliveneAttributeDefaultValue),
    External,
    Getter,
    Ignore,
    IgnoreAll,
    InitDartCode(CaliveneAttributeInitDartCode),
    Unignore,
    Init,
    Mirror(CaliveneAttributeMirror),
    Name(CaliveneAttributeName),
    NonEq,
    NonFinal,
    NonHash,
    NonOpaque,
    NonToString,
    Opaque,
    Positional,
    Proxy,
    JsonSerializable,
    Rust2Dart(CaliveneAttributeSerDes),
    Setter,
    Serialize,
    StreamDartAwait,
    Sync,
    DartAsync,
    Type64bitInt,

    // === Mainly undocumented since may subject to change ===

    // Maybe we can unify this with `DartCode`
    DartMetadata(NamedOption<calivene_keyword::dart_metadata, CaliveneAttributeDartMetadata>),
    Noop,
    RustOpaqueCodecMoi,
    // NOTE: Undocumented, since this name may be suboptimal and is subject to change
    SemiSerialize,
    UiState,
    UiMutation,
}

impl Parse for CaliveneAttribute {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        use CaliveneAttribute::*;
        use calivene_keyword::*;

        let lookahead = input.lookahead1();

        let keyword_output = parse_keyword::<non_final, _>(input, &lookahead, non_final, NonFinal)
            .or_else(|| parse_keyword::<sync, _>(input, &lookahead, sync, Sync))
            .or_else(|| parse_keyword::<dart_async, _>(input, &lookahead, dart_async, DartAsync))
            .or_else(|| {
                parse_keyword::<stream_dart_await, _>(
                    input,
                    &lookahead,
                    stream_dart_await,
                    StreamDartAwait,
                )
            })
            .or_else(|| parse_keyword::<getter, _>(input, &lookahead, getter, Getter))
            .or_else(|| parse_keyword::<setter, _>(input, &lookahead, setter, Setter))
            .or_else(|| parse_keyword::<init, _>(input, &lookahead, init, Init))
            .or_else(|| parse_keyword::<ignore, _>(input, &lookahead, ignore, Ignore))
            .or_else(|| parse_keyword::<ignore_all, _>(input, &lookahead, ignore_all, IgnoreAll))
            .or_else(|| parse_keyword::<unignore, _>(input, &lookahead, unignore, Unignore))
            .or_else(|| parse_keyword::<opaque, _>(input, &lookahead, opaque, Opaque))
            .or_else(|| parse_keyword::<non_opaque, _>(input, &lookahead, non_opaque, NonOpaque))
            .or_else(|| parse_keyword::<non_hash, _>(input, &lookahead, non_hash, NonHash))
            .or_else(|| parse_keyword::<non_eq, _>(input, &lookahead, non_eq, NonEq))
            .or_else(|| {
                parse_keyword::<non_to_string, _>(input, &lookahead, non_to_string, NonToString)
            })
            .or_else(|| parse_keyword::<positional, _>(input, &lookahead, positional, Positional))
            .or_else(|| parse_keyword::<proxy, _>(input, &lookahead, proxy, Proxy))
            .or_else(|| {
                parse_keyword::<json_serializable, _>(
                    input,
                    &lookahead,
                    json_serializable,
                    JsonSerializable,
                )
            })
            .or_else(|| parse_keyword::<external, _>(input, &lookahead, external, External))
            .or_else(|| {
                parse_keyword::<type_64bit_int, _>(input, &lookahead, type_64bit_int, Type64bitInt)
            })
            .or_else(|| {
                parse_keyword::<dart_collection_deep_equality, _>(
                    input,
                    &lookahead,
                    dart_collection_deep_equality,
                    DartCollectionDeepEquality,
                )
            })
            // .or_else(|| {
            //     parse_keyword::<generate_implementor_enum, _>(
            //         input,
            //         &lookahead,
            //         generate_implementor_enum,
            //         GenerateImplEnum,
            //     )
            // })
            .or_else(|| {
                parse_keyword::<rust_opaque_codec_moi, _>(
                    input,
                    &lookahead,
                    rust_opaque_codec_moi,
                    RustOpaqueCodecMoi,
                )
            })
            .or_else(|| parse_keyword::<serialize, _>(input, &lookahead, serialize, Serialize))
            .or_else(|| {
                parse_keyword::<semi_serialize, _>(input, &lookahead, semi_serialize, SemiSerialize)
            })
            .or_else(|| parse_keyword::<ui_state, _>(input, &lookahead, ui_state, UiState))
            .or_else(|| {
                parse_keyword::<ui_mutation, _>(input, &lookahead, ui_mutation, UiMutation)
            });
        if let Some(keyword_output) = keyword_output {
            return keyword_output;
        }

        Ok(if lookahead.peek(calivene_keyword::mirror) {
            input.parse::<calivene_keyword::mirror>()?;
            input.parse().map(Mirror)?
        } else if lookahead.peek(calivene_keyword::dart_metadata) {
            input.parse().map(DartMetadata)?
        } else if lookahead.peek(default) {
            input.parse::<default>()?;
            input.parse::<Token![=]>()?;
            input.parse().map(Default)?
        } else if lookahead.peek(init_dart_code) {
            input.parse::<init_dart_code>()?;
            input.parse::<Token![=]>()?;
            input.parse().map(InitDartCode)?
        } else if lookahead.peek(dart_code) {
            input.parse::<dart_code>()?;
            input.parse::<Token![=]>()?;
            input.parse().map(DartCode)?
        } else if lookahead.peek(name) {
            input.parse::<name>()?;
            input.parse::<Token![=]>()?;
            input.parse().map(Name)?
        } else if lookahead.peek(calivene_keyword::dart2rust) {
            input.parse::<calivene_keyword::dart2rust>()?;
            input.parse().map(Dart2Rust)?
        } else if lookahead.peek(calivene_keyword::rust2dart) {
            input.parse::<calivene_keyword::rust2dart>()?;
            input.parse().map(Rust2Dart)?
        } else {
            return Err(lookahead.error());
        })
    }
}

fn parse_keyword<T: Parse, S: Peek>(
    input: ParseStream,
    lookahead: &Lookahead1,
    token: S,
    attribute: CaliveneAttribute,
) -> Option<Result<CaliveneAttribute>> {
    lookahead
        .peek(token)
        .then(|| input.parse::<T>().map(|_| attribute))
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NamedOption<K, V> {
    name: K,
    value: V,
}

impl<K: Parse + std::fmt::Debug, V: Parse> Parse for NamedOption<K, V> {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let name: K = input.parse()?;
        let _: Token![=] = input.parse()?;
        let value = input.parse()?;
        Ok(Self { name, value })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CaliveneAttributeMirror(Vec<Path>);

impl Parse for CaliveneAttributeMirror {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let content;
        parenthesized!(content in input);
        let paths = Punctuated::<Path, Token![,]>::parse_terminated(&content)?
            .into_iter()
            .collect();
        Ok(Self(paths))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CaliveneAttributeDartMetadata(Vec<MirDartAnnotation>);

impl Parse for CaliveneAttributeDartMetadata {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let content;
        parenthesized!(content in input);
        let annotations = Punctuated::<MirDartAnnotation, Token![,]>::parse_terminated(&content)?
            .into_iter()
            .collect();
        Ok(Self(annotations))
    }
}

// TODO unused, rm?
// #[derive(Clone, Debug)]
// struct DartImports(Vec<MirDartImport>);
//
// impl Parse for DartImports {
//     fn parse(input: ParseStream<'_>) -> Result<Self> {
//         let content;
//         parenthesized!(content in input);
//         let imports = Punctuated::<MirDartImport, Token![,]>::parse_terminated(&content)?
//             .into_iter()
//             .collect();
//         Ok(Self(imports))
//     }
// }

impl Parse for MirDartImport {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let uri: LitStr = input.parse()?;
        let alias: Option<String> = if input.peek(token::As) {
            let _ = input.parse::<token::As>()?;
            let alias: Ident = input.parse()?;
            Some(alias.to_string())
        } else {
            None
        };
        Ok(Self {
            uri: uri.value(),
            alias,
        })
    }
}

impl Parse for MirDartAnnotation {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let annotation: LitStr = input.parse()?;
        let library = if input.peek(calivene_keyword::import) {
            let _ = input.parse::<calivene_keyword::import>()?;
            let library: MirDartImport = input.parse()?;
            Some(library)
        } else {
            None
        };
        Ok(Self {
            content: annotation.value(),
            library,
        })
    }
}

#[derive(Clone, NsonSerialize, Eq, PartialEq, Debug)]
enum CaliveneAttributeDefaultValue {
    #[njson(serialize_with = "serialize_litstr")]
    Str(syn::LitStr),
    #[njson(serialize_with = "serialize_litbool")]
    Bool(syn::LitBool),
    #[njson(serialize_with = "serialize_litint")]
    Int(syn::LitInt),
    #[njson(serialize_with = "serialize_litfloat")]
    Float(syn::LitFloat),
    #[njson(serialize_with = "serialize_punctuated")]
    Vec(Punctuated<CaliveneAttributeDefaultValue, Token![,]>),
}

impl Parse for CaliveneAttributeDefaultValue {
    fn parse(input: ParseStream) -> Result<Self> {
        let lh = input.lookahead1();
        if lh.peek(token::Bracket) {
            let inner;
            bracketed!(inner in input);
            Punctuated::parse_terminated(&inner).map(Self::Vec)
        } else if lh.peek(syn::LitStr) {
            input.parse().map(Self::Str)
        } else if lh.peek(syn::LitBool) {
            input.parse().map(Self::Bool)
        } else if lh.peek(syn::LitFloat) {
            input.parse().map(Self::Float)
        } else if lh.peek(syn::LitInt) {
            input.parse().map(Self::Int)
        } else {
            // This will stop the whole generator and tell the users, so we do not care about testing it
            // calivene-coverage:ignore-start
            Err(lh.error())
            // calivene-coverage:ignore-end
        }
    }
}

impl CaliveneAttributeDefaultValue {
    fn to_mir_default_value(&self) -> MirDefaultValue {
        match self {
            Self::Str(lit) => MirDefaultValue::String {
                content: lit.value(),
            },

            // other types
            Self::Bool(lit) => MirDefaultValue::Others {
                dart_literal: (if lit.value { "true" } else { "false" }).to_owned(),
            },
            Self::Int(lit) => MirDefaultValue::Others {
                dart_literal: lit.base10_digits().into(),
            },
            Self::Float(lit) => MirDefaultValue::Others {
                dart_literal: lit.base10_digits().into(),
            },
            Self::Vec(lit) => MirDefaultValue::Others {
                dart_literal: format!(
                    "const [{}]",
                    lit.iter()
                        .map(|item| item.to_mir_default_value().to_dart_literal().to_string())
                        .collect_vec()
                        .join(",")
                ),
            },
        }
    }
}

fn serialize_litstr<S: FormatEncoder>(
    lit: &syn::LitStr,
    s: &mut S,
) -> std::result::Result<(), S::Error> {
    lit.value().nextencode(s)
}

fn serialize_litbool<S: FormatEncoder>(
    lit: &syn::LitBool,
    s: &mut S,
) -> std::result::Result<(), S::Error> {
    lit.value().nextencode(s)
}

fn serialize_litint<S: FormatEncoder>(
    lit: &syn::LitInt,
    s: &mut S,
) -> std::result::Result<(), S::Error> {
    match lit.base10_parse::<i64>() {
        Ok(value) => value.nextencode(s),
        Err(_) => s.write_str(lit.base10_digits()),
    }
}

fn serialize_litfloat<S: FormatEncoder>(
    lit: &syn::LitFloat,
    s: &mut S,
) -> std::result::Result<(), S::Error> {
    match lit.base10_parse::<f64>() {
        Ok(value) if value.is_finite() => value.nextencode(s),
        _ => s.write_str(lit.base10_digits()),
    }
}

fn serialize_punctuated<S: FormatEncoder>(
    lit: &Punctuated<CaliveneAttributeDefaultValue, Token![,]>,
    s: &mut S,
) -> std::result::Result<(), S::Error> {
    s.begin_array_len(lit.len())?;
    for item in lit {
        s.separator()?;
        item.nextencode(s)?;
    }
    s.end_array()
}

#[derive(Clone, NsonSerialize, Eq, PartialEq, Debug)]
struct CaliveneAttributeDartCode(String);

impl Parse for CaliveneAttributeDartCode {
    fn parse(input: ParseStream) -> Result<Self> {
        input.parse::<syn::LitStr>().map(|x| Self(x.value()))
    }
}

#[derive(Clone, NsonSerialize, Eq, PartialEq, Debug)]
struct CaliveneAttributeInitDartCode(String);

impl Parse for CaliveneAttributeInitDartCode {
    fn parse(input: ParseStream) -> Result<Self> {
        input.parse::<syn::LitStr>().map(|x| Self(x.value()))
    }
}

#[derive(Clone, NsonSerialize, Eq, PartialEq, Debug)]
struct CaliveneAttributeName(String);

impl Parse for CaliveneAttributeName {
    fn parse(input: ParseStream) -> Result<Self> {
        input.parse::<syn::LitStr>().map(|x| Self(x.value()))
    }
}

#[derive(Clone, NsonSerialize, Eq, PartialEq, Debug)]
pub(crate) struct CaliveneAttributeSerDes {
    pub dart_type: String,
    pub dart_code: String,
}

impl Parse for CaliveneAttributeSerDes {
    fn parse(input: ParseStream) -> Result<Self> {
        let content;
        parenthesized!(content in input);

        content.parse::<calivene_keyword::dart_type>()?;
        content.parse::<Token![=]>()?;
        let dart_type = content.parse::<syn::LitStr>()?.value();

        content.parse::<Token![,]>()?;

        content.parse::<calivene_keyword::dart_code>()?;
        content.parse::<Token![=]>()?;
        let dart_code = content.parse::<syn::LitStr>()?.value();

        Ok(Self {
            dart_type,
            dart_code,
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::codegen::ir::mir::default::MirDefaultValue;
    use crate::codegen::parser::mir::parser::attribute::{
        CaliveneAttribute, CaliveneAttributeDartCode, CaliveneAttributeDefaultValue,
        CaliveneAttributeInitDartCode, CaliveneAttributeMirror, CaliveneAttributeName,
        CaliveneAttributeSerDes, CaliveneAttributes, NamedOption,
    };
    use crate::if_then_some;
    use quote::quote;
    use syn::ItemFn;

    #[test]
    fn test_error() -> anyhow::Result<()> {
        let result = parse("#[calivene(what_is_this)]");
        assert!(result.err().is_some());
        Ok(())
    }

    #[test]
    fn test_double_colon() -> anyhow::Result<()> {
        let parsed = parse("#[calivene::calivene(sync)]")?;
        assert_eq!(parsed.0, vec![CaliveneAttribute::Sync]);
        Ok(())
    }

    #[test]
    fn test_multiple_via_comma() -> anyhow::Result<()> {
        let parsed = parse("#[calivene(sync, non_final)]")?;
        assert_eq!(
            parsed.0,
            vec![CaliveneAttribute::Sync, CaliveneAttribute::NonFinal]
        );
        Ok(())
    }

    #[test]
    fn test_multiple_via_hash() -> anyhow::Result<()> {
        let parsed = parse("#[calivene(sync)]\n#[calivene(non_final)]")?;
        assert_eq!(
            parsed.0,
            vec![CaliveneAttribute::Sync, CaliveneAttribute::NonFinal]
        );
        Ok(())
    }

    #[test]
    fn test_empty() -> anyhow::Result<()> {
        let parsed = parse("#[calivene]")?;
        assert_eq!(parsed.0, vec![CaliveneAttribute::Noop]);
        Ok(())
    }

    #[test]
    fn test_empty_bracket() -> anyhow::Result<()> {
        let parsed = parse("#[calivene()]")?;
        assert_eq!(parsed.0, vec![CaliveneAttribute::Noop]);
        Ok(())
    }

    #[test]
    fn test_comments() -> anyhow::Result<()> {
        let actual = parse("/// calivene:ignore\n")?;
        assert_eq!(actual, CaliveneAttributes(vec![CaliveneAttribute::Ignore]));
        Ok(())
    }

    #[test]
    fn test_unrelated_comments() -> anyhow::Result<()> {
        let actual = parse("/// whatever_comment\n")?;
        assert_eq!(actual, CaliveneAttributes(vec![]));
        Ok(())
    }

    #[test]
    fn test_mirror() -> anyhow::Result<()> {
        let parsed = parse("#[calivene(mirror(Apple, Orange))]")?;
        let paths = if_then_some!(let CaliveneAttribute::Mirror(CaliveneAttributeMirror(paths)) = &parsed.0[0], paths);
        let path = &paths.unwrap()[0];
        assert_eq!(quote!(#path).to_string(), "Apple");
        Ok(())
    }

    fn simple_keyword_tester(keyword_name: &str, attribute: CaliveneAttribute) {
        let parsed = parse(&format!("#[calivene({keyword_name})]")).unwrap();
        assert_eq!(parsed, CaliveneAttributes(vec![attribute]));
    }

    #[test]
    fn test_non_final() {
        simple_keyword_tester("non_final", CaliveneAttribute::NonFinal);
    }

    #[test]
    fn test_sync() {
        simple_keyword_tester("sync", CaliveneAttribute::Sync);
    }

    #[test]
    fn test_dart_async() {
        simple_keyword_tester("dart_async", CaliveneAttribute::DartAsync);
    }

    #[test]
    fn test_stream_dart_await() {
        simple_keyword_tester("stream_dart_await", CaliveneAttribute::StreamDartAwait);
    }

    #[test]
    fn test_getter() {
        simple_keyword_tester("getter", CaliveneAttribute::Getter);
    }

    #[test]
    fn test_setter() {
        simple_keyword_tester("setter", CaliveneAttribute::Setter);
    }

    #[test]
    fn test_init() {
        simple_keyword_tester("init", CaliveneAttribute::Init);
    }

    #[test]
    fn test_dart_collection_deep_equality() {
        simple_keyword_tester(
            "dart_collection_deep_equality",
            CaliveneAttribute::DartCollectionDeepEquality,
        );
    }

    #[test]
    fn test_ignore() {
        simple_keyword_tester("ignore", CaliveneAttribute::Ignore);
    }

    #[test]
    fn test_ignore_all() {
        simple_keyword_tester("ignore_all", CaliveneAttribute::IgnoreAll);
    }

    #[test]
    fn test_unignore() {
        simple_keyword_tester("unignore", CaliveneAttribute::Unignore);
    }

    #[test]
    fn test_opaque() {
        simple_keyword_tester("opaque", CaliveneAttribute::Opaque);
    }

    #[test]
    fn test_non_opaque() {
        simple_keyword_tester("non_opaque", CaliveneAttribute::NonOpaque);
    }

    #[test]
    fn test_non_hash() {
        simple_keyword_tester("non_hash", CaliveneAttribute::NonHash);
    }

    #[test]
    fn test_non_eq() {
        simple_keyword_tester("non_eq", CaliveneAttribute::NonEq);
    }

    #[test]
    fn test_non_to_string() {
        simple_keyword_tester("non_to_string", CaliveneAttribute::NonToString);
    }

    #[test]
    fn test_positional() {
        simple_keyword_tester("positional", CaliveneAttribute::Positional);
    }

    #[test]
    fn test_proxy() {
        simple_keyword_tester("proxy", CaliveneAttribute::Proxy);
    }

    #[test]
    fn test_json_serializable() {
        simple_keyword_tester("json_serializable", CaliveneAttribute::JsonSerializable);
    }

    #[test]
    fn test_external() {
        simple_keyword_tester("external", CaliveneAttribute::External);
    }

    #[test]
    fn test_type_64bit_int() {
        simple_keyword_tester("type_64bit_int", CaliveneAttribute::Type64bitInt);
    }

    // #[test]
    // fn test_generate_implementor_enum() {
    //     simple_keyword_tester("generate_implementor_enum", CaliveneAttribute::GenerateImplEnum);
    // }

    #[test]
    fn test_rust_opaque_codec_moi() {
        simple_keyword_tester(
            "rust_opaque_codec_moi",
            CaliveneAttribute::RustOpaqueCodecMoi,
        );
    }

    #[test]
    fn test_dart_code() -> anyhow::Result<()> {
        let parsed = parse(r###"#[calivene(dart_code="a\nb\nc")]"###)?;
        assert_eq!(
            parsed,
            CaliveneAttributes(vec![CaliveneAttribute::DartCode(
                CaliveneAttributeDartCode("a\nb\nc".to_owned())
            )])
        );
        Ok(())
    }

    #[test]
    fn test_init_dart_code() -> anyhow::Result<()> {
        let parsed = parse(r###"#[calivene(init_dart_code="a\nb\nc")]"###)?;
        assert_eq!(
            parsed,
            CaliveneAttributes(vec![CaliveneAttribute::InitDartCode(
                CaliveneAttributeInitDartCode("a\nb\nc".to_owned())
            )])
        );
        assert_eq!(parsed.init_dart_code(), Some("a\nb\nc".to_owned()));
        Ok(())
    }

    #[test]
    fn test_multiple_init_dart_code() -> anyhow::Result<()> {
        let parsed = parse("#[calivene(init_dart_code=\"a\")]\n#[calivene(init_dart_code=\"b\")]")?;
        assert_eq!(parsed.init_dart_code(), Some("a\n\nb".to_owned()));
        Ok(())
    }

    #[test]
    fn test_name() -> anyhow::Result<()> {
        let parsed = parse(r###"#[calivene(name="operator <")]"###)?;
        assert_eq!(
            parsed,
            CaliveneAttributes(vec![CaliveneAttribute::Name(CaliveneAttributeName(
                "operator <".to_owned()
            ))])
        );
        Ok(())
    }

    #[test]
    fn test_rust2dart() -> anyhow::Result<()> {
        let parsed =
            parse(r###"#[calivene(rust2dart(dart_type = "my_type", dart_code = "my_code"))]"###)?;
        assert_eq!(
            parsed,
            CaliveneAttributes(vec![CaliveneAttribute::Rust2Dart(
                CaliveneAttributeSerDes {
                    dart_type: "my_type".to_owned(),
                    dart_code: "my_code".to_owned(),
                }
            )])
        );
        Ok(())
    }

    #[test]
    fn test_dart2rust() -> anyhow::Result<()> {
        let parsed =
            parse(r###"#[calivene(dart2rust(dart_type = "my_type", dart_code = "my_code"))]"###)?;
        assert_eq!(
            parsed,
            CaliveneAttributes(vec![CaliveneAttribute::Dart2Rust(
                CaliveneAttributeSerDes {
                    dart_type: "my_type".to_owned(),
                    dart_code: "my_code".to_owned(),
                }
            )])
        );
        Ok(())
    }

    #[test]
    fn test_metadata() -> anyhow::Result<()> {
        let parsed = parse(
            r#"#[calivene(dart_metadata=("freezed", "immutable" import "package:meta/meta.dart" as meta))]"#,
        )?;
        let value = if_then_some!(let CaliveneAttribute::DartMetadata(NamedOption { value, .. }) = &parsed.0[0], value).unwrap();
        assert_eq!(value.0[0].content, "freezed");
        assert_eq!(value.0[1].content, "immutable");
        Ok(())
    }

    #[test]
    fn test_default() -> anyhow::Result<()> {
        let parsed = parse(r#"#[calivene(default = "Weekdays.Sunday")]"#)?;
        let value =
            if_then_some!(let CaliveneAttribute::Default(value) = &parsed.0[0], value).unwrap();
        assert!(matches!(value, CaliveneAttributeDefaultValue::Str(_)));
        Ok(())
    }

    #[test]
    fn test_ui_state() {
        simple_keyword_tester("ui_state", CaliveneAttribute::UiState);
    }

    #[test]
    fn test_ui_mutation() {
        simple_keyword_tester("ui_mutation", CaliveneAttribute::UiMutation);
    }

    // Mirror(CaliveneAttributeMirror),
    // NonFinal,
    // Sync,
    // Metadata(NamedOption<calivene_keyword::dart_metadata, CaliveneAttributeDartMetadata>),
    // Default(CaliveneAttributeDefaultValue),

    fn parse(raw: &str) -> anyhow::Result<CaliveneAttributes> {
        let code = raw.to_owned() + " fn f() {}";
        let fn_ast: ItemFn = syn::parse_str(&code)?;
        CaliveneAttributes::parse(&fn_ast.attrs)
    }

    #[test]
    fn default_value_dumps_preserve_out_of_range_literals() {
        for raw in ["18446744073709551615", "1e400"] {
            let value: CaliveneAttributeDefaultValue = syn::parse_str(raw).unwrap();
            let encoded = nextjson::to_string(&value).unwrap();
            assert!(encoded.contains(&format!("\"{raw}\"")));
        }
    }

    #[test]
    fn test_calivene_attribute_default_value() -> anyhow::Result<()> {
        for (text, expect_mir_default_value) in [
            (
                "\"Hello\"",
                MirDefaultValue::String {
                    content: "Hello".to_string(),
                },
            ),
            (
                "true",
                MirDefaultValue::Others {
                    dart_literal: "true".to_string(),
                },
            ),
            (
                "100",
                MirDefaultValue::Others {
                    dart_literal: "100".to_string(),
                },
            ),
            (
                "1.5",
                MirDefaultValue::Others {
                    dart_literal: "1.5".to_string(),
                },
            ),
            (
                "[100,200]",
                MirDefaultValue::Others {
                    dart_literal: "const [100,200]".to_string(),
                },
            ),
        ] {
            let value: CaliveneAttributeDefaultValue = syn::parse_str(text)?;
            assert_eq!(value.to_mir_default_value(), expect_mir_default_value);
            assert!(
                !nextjson::to_string(&value)
                    .map_err(crate::utils::nson::json_error)?
                    .is_empty()
            );
        }
        Ok(())
    }
}
