use crate::codegen::ir::mir::ty::rust_opaque::NameComponent;
use crate::if_then_some;
use anyhow::Result;
use syn::{
    AngleBracketedGenericArguments, GenericArgument, Path, PathArguments, PathSegment, Type,
};

pub(crate) fn extract_path_data(path: &Path) -> Result<Vec<NameComponent>> {
    path.segments.iter().map(parse_path_segment).collect()
}

fn parse_path_segment(segment: &PathSegment) -> Result<NameComponent> {
    let ident = segment.ident.to_string();
    let args = match &segment.arguments {
        PathArguments::None => vec![],
        PathArguments::AngleBracketed(args) => parse_angle_bracketed_generic_arguments(args),
        PathArguments::Parenthesized(_) => {
            anyhow::bail!("parenthesized arguments on `{ident}` are unsupported in this type path")
        }
    };
    Ok(NameComponent { ident, args })
}

fn parse_angle_bracketed_generic_arguments(args: &AngleBracketedGenericArguments) -> Vec<Type> {
    args.args
        .iter()
        .filter_map(|arg| if_then_some!(let GenericArgument::Type(ty) = arg, ty.to_owned()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    /// Extracts each path segment and only its type generic arguments.
    #[test]
    fn extract_path_data_preserves_segments_and_filters_generic_arguments() {
        let path: Path = parse_quote!(crate::module::Container<'a, Item, 3>);

        let data = extract_path_data(&path).unwrap();

        assert_eq!(data.len(), 3);
        assert_eq!(data[0].ident, "crate");
        assert_eq!(data[1].ident, "module");
        assert_eq!(data[2].ident, "Container");
        assert_eq!(data[2].args, vec![parse_quote!(Item)]);
    }

    /// Returns an empty argument list for a plain path segment.
    #[test]
    fn extract_path_data_accepts_plain_segments() {
        let path: Path = parse_quote!(Plain);

        assert!(extract_path_data(&path).unwrap()[0].args.is_empty());
    }

    #[test]
    fn reports_parenthesized_path_arguments() {
        let bound: syn::TraitBound = parse_quote!(Fn(u8) -> bool);
        assert!(
            extract_path_data(&bound.path)
                .unwrap_err()
                .to_string()
                .contains("`Fn`")
        );
    }
}
