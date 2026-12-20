use crate::codegen::ir::hir::misc::item_fn::GeneralizedItemFn;
use crate::utils::syn_utils::ty_to_string;
use itertools::Itertools;
use nextjson::{FormatEncoder, NsonSerialize};
use quote::ToTokens;

pub(crate) fn serialize_syn<T: ToTokens, S: FormatEncoder>(
    value: &T,
    s: &mut S,
) -> Result<(), S::Error> {
    quote::quote!(#value).to_string().nextencode(s)
}

pub(crate) fn serialize_vec_syn<T: ToTokens, S: FormatEncoder>(
    values: &[T],
    s: &mut S,
) -> Result<(), S::Error> {
    s.begin_array_len(values.len())?;
    for value in values {
        s.separator()?;
        serialize_syn(value, s)?;
    }
    s.end_array()
}

pub(crate) fn serialize_generalized_item_fn<S: FormatEncoder>(
    x: &GeneralizedItemFn,
    s: &mut S,
) -> Result<(), S::Error> {
    // Keep the diagnostic format independent of syn's token Debug representation.
    let visibility = match x.vis_raw() {
        Some(syn::Visibility::Public(_)) => "Some(Visibility::Public(Pub))",
        Some(syn::Visibility::Inherited) => "Some(Visibility::Inherited)",
        Some(restricted) => &format!("Some(Visibility::Restricted({}))", ty_to_string(restricted)),
        None => "None",
    };
    s.write_str(&format!(
        "GeneralizedItemFn(name={}, vis={visibility}, attrs=[{}])",
        x.sig().ident,
        x.attrs().iter().map(ty_to_string).format(", "),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Checks Syn value/vector encoding and function metadata fields.
    #[test]
    fn serializes_syn_values_and_function_metadata() {
        let item: syn::ItemStruct = syn::parse_str("pub struct Example<T>(T);").unwrap();
        assert_eq!(
            nextjson::to_string(&SynValue(&item)).unwrap(),
            "\"pub struct Example < T > (T) ;\""
        );

        let values = vec![
            syn::parse_str::<syn::Type>("u8").unwrap(),
            syn::parse_str::<syn::Type>("String").unwrap(),
        ];
        assert_eq!(
            nextjson::to_string(&SynValues(&values)).unwrap(),
            "[\"u8\",\"String\"]"
        );

        let function = GeneralizedItemFn::ItemFn(
            syn::parse_str("#[inline] pub fn example(value: u8) {}").unwrap(),
        );
        let serialized = nextjson::to_string(&SerializableFunction(&function)).unwrap();
        assert!(serialized.contains("GeneralizedItemFn(name=example"));
        assert!(serialized.contains("vis=Some(Visibility::Public(Pub))"));
        assert!(serialized.contains("attrs=["));
        assert!(serialized.contains("inline"));
    }

    struct SynValue<'a>(&'a syn::ItemStruct);

    impl nextjson::NsonSchema for SynValue<'_> {
        const SCHEMA: nextjson::TypeSchema = nextjson::TypeSchema::Opaque;
    }

    impl nextjson::NsonSerialize for SynValue<'_> {
        fn nextencode<S: FormatEncoder>(&self, serializer: &mut S) -> Result<(), S::Error> {
            serialize_syn(self.0, serializer)
        }
    }

    struct SynValues<'a>(&'a [syn::Type]);

    impl nextjson::NsonSchema for SynValues<'_> {
        const SCHEMA: nextjson::TypeSchema = nextjson::TypeSchema::Opaque;
    }

    impl nextjson::NsonSerialize for SynValues<'_> {
        fn nextencode<S: FormatEncoder>(&self, serializer: &mut S) -> Result<(), S::Error> {
            serialize_vec_syn(self.0, serializer)
        }
    }

    struct SerializableFunction<'a>(&'a GeneralizedItemFn);

    impl nextjson::NsonSchema for SerializableFunction<'_> {
        const SCHEMA: nextjson::TypeSchema = nextjson::TypeSchema::Opaque;
    }

    impl nextjson::NsonSerialize for SerializableFunction<'_> {
        fn nextencode<S: FormatEncoder>(&self, serializer: &mut S) -> Result<(), S::Error> {
            serialize_generalized_item_fn(self.0, serializer)
        }
    }
}
