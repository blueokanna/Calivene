use anyhow::Result;
use syn::visit_mut::VisitMut;

pub(crate) fn parse_bridge_source(source: &str) -> Result<syn::File> {
    let mut file = syn::parse_file(source)?;
    let mut errors = BridgeAnnotationErrors::default();
    errors.visit_file_mut(&mut file);
    if let Some(error) = errors.0 {
        return Err(error.into());
    }
    Ok(file)
}

#[derive(Default)]
struct BridgeAnnotationErrors(Option<syn::Error>);

impl VisitMut for BridgeAnnotationErrors {
    fn visit_item_impl_mut(&mut self, item: &mut syn::ItemImpl) {
        // Rust copies lint attributes from types into some derived implementations.
        if !item
            .attrs
            .iter()
            .any(|attribute| attribute.path().is_ident("automatically_derived"))
        {
            syn::visit_mut::visit_item_impl_mut(self, item);
        }
    }

    fn visit_attribute_mut(&mut self, attribute: &mut syn::Attribute) {
        match bridge_metadata(attribute) {
            Ok(Some(args)) => {
                let span = syn::spanned::Spanned::span(attribute);
                attribute.meta = if args.is_empty() {
                    syn::parse_quote_spanned!(span=> calivene)
                } else {
                    syn::parse_quote_spanned!(span=> calivene(#args))
                };
            }
            Ok(None) => {}
            Err(error) => match &mut self.0 {
                Some(previous) => previous.combine(error),
                None => self.0 = Some(error),
            },
        }
    }
}

fn bridge_metadata(attribute: &syn::Attribute) -> syn::Result<Option<proc_macro2::TokenStream>> {
    let syn::Meta::List(list) = &attribute.meta else {
        return Ok(None);
    };
    let metadata = if list.path.is_ident("cfg_attr") {
        // Synthesized Rust still has the cfg wrapper that cargo expand removes.
        list.parse_args_with(|input: syn::parse::ParseStream<'_>| {
            let cfg: syn::Ident = input.parse()?;
            input.parse::<syn::Token![,]>()?;
            let metadata: syn::MetaList = input.parse()?;
            if cfg != "calivene_expand" {
                return Ok(None);
            }
            Ok(Some(metadata))
        })
        .ok()
        .flatten()
    } else {
        None
    };
    let list = metadata.as_ref().unwrap_or(list);
    if !list.path.is_ident("allow") {
        return Ok(None);
    }
    let Ok(syn::Meta::NameValue(reason)) = list.parse_args::<syn::Meta>() else {
        return Ok(None);
    };
    if !reason.path.is_ident("reason") {
        return Ok(None);
    }
    let syn::Expr::Lit(syn::ExprLit {
        lit: syn::Lit::Str(reason),
        ..
    }) = reason.value
    else {
        return Ok(None);
    };
    let text = reason.value();
    let Some(args) = text.strip_prefix("calivene:") else {
        return Ok(None);
    };
    args.parse().map(Some).map_err(|error| {
        syn::Error::new(reason.span(), format!("invalid Calivene metadata: {error}"))
    })
}

#[cfg(test)]
mod tests {
    use super::parse_bridge_source;
    use quote::ToTokens;
    use syn::{FnArg, Item};

    #[test]
    fn restores_only_bridge_metadata_on_items_and_parameters() -> anyhow::Result<()> {
        let parsed = parse_bridge_source(
            r##"
                #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
                #[allow(dead_code, reason = "calivene: ignored ordinary lint reason")]
                #[allow(reason = "calivene:")]
                fn f(#[allow(reason = r#"calivene: default = "hi""#)] arg: &str) {}
            "##,
        )?;
        let Item::Fn(function) = &parsed.items[0] else {
            panic!("expected a function");
        };
        assert_eq!(
            function.attrs[0].meta.to_token_stream().to_string(),
            "calivene (sync)"
        );
        assert!(function.attrs[1].path().is_ident("allow"));
        assert!(
            matches!(&function.attrs[2].meta, syn::Meta::Path(path) if path.is_ident("calivene"))
        );
        let Some(FnArg::Typed(parameter)) = function.sig.inputs.first() else {
            panic!("expected a function parameter");
        };
        assert_eq!(
            parameter.attrs[0].meta.to_token_stream().to_string(),
            r#"calivene (default = "hi")"#,
        );
        Ok(())
    }

    #[test]
    fn does_not_promote_inherited_metadata_on_derived_impls() -> anyhow::Result<()> {
        let parsed = parse_bridge_source(
            r#"
                #[allow(reason = "calivene:")]
                struct Model;
                #[automatically_derived]
                #[allow(reason = "calivene:")]
                impl Clone for Model { fn clone(&self) -> Self { Model } }
            "#,
        )?;
        let Item::Struct(model) = &parsed.items[0] else {
            panic!("expected a struct");
        };
        let Item::Impl(derived) = &parsed.items[1] else {
            panic!("expected a derived impl");
        };
        assert!(model.attrs[0].path().is_ident("calivene"));
        assert!(derived.attrs[1].path().is_ident("allow"));
        Ok(())
    }

    #[test]
    fn reports_invalid_bridge_metadata() {
        let result = parse_bridge_source(r#"#[allow(reason = "calivene: (")] fn f() {}"#);
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("invalid Calivene metadata")
        );
    }
}
