use crate::codegen::ir::mir::comment::MirComment;
use syn::*;

pub(crate) fn convert_ident_str(ty: &Type) -> Option<String> {
    if let Type::Path(TypePath {
        qself: None, path, ..
    }) = ty
        && path.leading_colon.is_none()
        && path.segments.len() == 1
    {
        return Some(path.segments[0].ident.to_string());
    }

    // Unhandled case, return None
    None
}

pub(crate) fn parse_comments(attrs: &[Attribute]) -> Vec<MirComment> {
    attrs
        .iter()
        .filter_map(|attr| match &attr.meta {
            Meta::NameValue(MetaNameValue {
                path,
                value:
                    Expr::Lit(ExprLit {
                        lit: Lit::Str(lit), ..
                    }),
                ..
            }) if path.is_ident("doc") => Some(parse_comment(&lit.value())),
            _ => None,
        })
        .collect()
}

fn parse_comment(input: &str) -> MirComment {
    let input = input.trim_matches('\n');
    let mut comment = String::with_capacity(input.len() + 3);
    for line in input.split('\n') {
        if !comment.is_empty() {
            comment.push('\n');
        }
        comment.push_str("///");
        comment.push_str(line);
    }
    MirComment(comment)
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    /// A module name must never resolve as a local type alias.
    #[test]
    fn convert_ident_str_only_accepts_local_aliases() {
        assert_eq!(convert_ident_str(&parse_quote!(crate::model::Value)), None);
        assert_eq!(convert_ident_str(&parse_quote!(::Value)), None);
        assert_eq!(
            convert_ident_str(&parse_quote!(Alias<u8>)),
            Some("Alias".into())
        );
        assert_eq!(
            convert_ident_str(&parse_quote!(Value)),
            Some("Value".into())
        );
    }

    /// Rejects non-path types that cannot name an alias target.
    #[test]
    fn convert_ident_str_rejects_non_path_types() {
        assert_eq!(convert_ident_str(&parse_quote!((u8, u16))), None);
    }

    /// Converts single-line and multiline Rust documentation to Dart comments.
    #[test]
    fn parse_comments_preserves_documentation_shape() {
        let attrs: Vec<Attribute> = vec![
            parse_quote!(#[doc = " One line "]),
            parse_quote!(#[doc = "first\nsecond"]),
        ];

        assert_eq!(
            parse_comments(&attrs)
                .into_iter()
                .map(|comment| comment.0)
                .collect::<Vec<_>>(),
            vec!["/// One line ", "///first\n///second"],
        );
    }

    /// Ignores attributes that are not string-valued documentation.
    #[test]
    fn parse_comments_ignores_non_documentation_attributes() {
        let attrs: Vec<Attribute> =
            vec![parse_quote!(#[derive(Clone)]), parse_quote!(#[doc(hidden)])];

        assert!(parse_comments(&attrs).is_empty());
    }
}
